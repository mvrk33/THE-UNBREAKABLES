//! Settings and the break diary: two small readable files in
//! %LOCALAPPDATA%\Unbreakables. Nothing is sent anywhere.

use crate::engine::{default_rules, Kind, Rule};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::io::Write;
use std::{env, fs, io};
use windows::Win32::System::SystemInformation::GetLocalTime;

const KEEP_DAYS: i64 = 90;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Settings {
    /// The first tour was finished with Start. No breaks are offered before that.
    pub toured: bool,
    pub rules: [Rule; 4],
    pub chime: bool,
    pub movement: bool,
    /// Characters walk in; otherwise they are simply there.
    pub desktop: bool,
    /// Which characters come: one of story::CHOICES.
    pub cast: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { toured: false, rules: default_rules(), chime: true, movement: true, desktop: true, cast: "animals".into() }
    }
}

impl Settings {
    /// Hand-edited files may hold anything.
    pub fn tidy(mut self) -> Self {
        for r in &mut self.rules {
            r.every = r.every.clamp(1, 600);
            r.heavy = r.heavy.min(600);
            r.secs = r.secs.min(3600);
        }
        let d = default_rules();
        for k in [Kind::Eyes, Kind::Walk, Kind::Stretch] {
            if self.rules[k as usize].secs < 5 {
                self.rules[k as usize].secs = d[k as usize].secs;
            }
        }
        if !crate::story::CHOICES.iter().any(|s| s.0 == self.cast) {
            self.cast = "animals".into();
        }
        self
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Entry {
    pub time: String,
    pub kind: Kind,
    /// "done", "ended early" or "away from the desk"
    pub how: String,
}

#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Diary {
    pub days: BTreeMap<String, Vec<Entry>>,
}

pub struct Store {
    pub dir: PathBuf,
    pub settings: Settings,
    pub diary: Diary,
    /// Another program would not let us read these at the start. They are not written
    /// until they have been read, so that nothing in them is lost.
    unread: [bool; 2],
    /// Something about the files that the user should know.
    pub news: Option<String>,
    /// The diary file is there, as far as we know.
    kept: bool,
}

pub fn folder() -> PathBuf {
    env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(env::temp_dir).join("Unbreakables")
}

/// Local date and time, as ("2026-12-24", "13:05").
pub fn stamp() -> (String, String) {
    let t = unsafe { GetLocalTime() };
    (format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay), format!("{:02}:{:02}", t.wHour, t.wMinute))
}

/// The date so many days before "2026-12-24". None if that is not a date.
fn days_before(date: &str, n: i64) -> Option<String> {
    let mut p = date.splitn(3, '-').map(|v| v.parse::<i64>().ok());
    let (y, m, d) = (p.next()??, p.next()??, p.next()??);
    // Days are counted in years that begin in March, so that a leap day comes last.
    let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    let day = 365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + d - 1 - n;
    let mut y = (10_000 * day + 14_780) / 3_652_425;
    let mut left = day - (365 * y + y / 4 - y / 100 + y / 400);
    if left < 0 {
        y -= 1;
        left = day - (365 * y + y / 4 - y / 100 + y / 400);
    }
    let m = (100 * left + 52) / 3060;
    let (year, month) = (y + (m + 2) / 12, (m + 2) % 12 + 1);
    Some(format!("{year:04}-{month:02}-{:02}", left - (m * 306 + 5) / 10 + 1))
}

enum Found<T> {
    Good(T),
    Nothing,
    /// It is there, but another program holds it.
    Held,
    /// Not in our form. It has been set aside.
    Odd,
}

/// Tries again after each of these pauses, in milliseconds.
fn read<T: DeserializeOwned>(p: &Path, pauses: &[u64]) -> Found<T> {
    for wait in pauses.iter().map(Some).chain([None]) {
        match (fs::read(p), wait) {
            (Err(e), _) if e.kind() == io::ErrorKind::NotFound => return Found::Nothing,
            (Err(_), Some(ms)) => std::thread::sleep(std::time::Duration::from_millis(*ms)),
            (Err(_), None) => return Found::Held,
            (Ok(b), _) => {
                // Some editors put a mark at the start.
                if let Ok(v) = serde_json::from_slice(b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&b)) {
                    return Found::Good(v);
                }
                // Keep an unreadable file for the user instead of overwriting it.
                return if fs::rename(p, p.with_extension("unreadable.json")).is_ok() { Found::Odd } else { Found::Held };
            }
        }
    }
    Found::Held
}

fn write<T: Serialize>(p: &Path, v: &T) -> io::Result<()> {
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension("tmp");
    let mut f = fs::File::create(&tmp)?;
    f.write_all(serde_json::to_string_pretty(v)?.as_bytes())?;
    // On the disk before it takes the place of the old one, in case the power goes.
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, p)
}

impl Store {
    pub fn open(dir: PathBuf) -> Self {
        let mut s = Store { dir, settings: Settings::default(), diary: Diary::default(), unread: [true; 2], news: None, kept: false };
        // Another program, such as a virus scanner, may hold a file for a moment.
        s.look(&[50, 200, 500, 750]);
        // Nobody has to take the tour again because of that.
        s.settings.toured |= s.unread[0];
        let old = s.dir.join("diary.unreadable.json");
        if fs::metadata(&old).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t.as_secs() > KEEP_DAYS as u64 * 86_400) {
            let _ = fs::remove_file(old);
        }
        s
    }

    /// Reads what could not be read so far.
    fn look(&mut self, pauses: &[u64]) {
        let mut odd = vec![];
        if self.unread[0] {
            match read::<Settings>(&self.dir.join("settings.json"), pauses) {
                Found::Good(v) => (self.settings, self.unread[0]) = (v.tidy(), false),
                Found::Nothing => self.unread[0] = false,
                Found::Odd => (self.unread[0], _) = (false, odd.push("settings")),
                Found::Held => {}
            }
        }
        if self.unread[1] {
            match read::<Diary>(&self.dir.join("diary.json"), pauses) {
                Found::Good(mut v) => {
                    // What was written down meanwhile comes after it.
                    for (day, mut new) in std::mem::take(&mut self.diary.days) {
                        v.days.entry(day).or_default().append(&mut new);
                    }
                    (self.diary, self.unread[1], self.kept) = (v, false, true);
                    if self.forget() {
                        let _ = self.save_diary();
                    }
                }
                Found::Nothing => self.unread[1] = false,
                Found::Odd => (self.unread[1], _) = (false, odd.push("diary")),
                Found::Held => {}
            }
        }
        self.news = match odd[..] {
            [] if self.unread != [false; 2] => Some("Another program is using the app's files. The app keeps trying to read them.".into()),
            [] => None,
            _ => Some(format!("The app could not read its {} file. It was set aside, and a new one was started.", odd.join(" and "))),
        };
    }

    /// Called now and then. True if a file could be read at last.
    pub fn look_again(&mut self) -> bool {
        let before = self.unread;
        if before != [false; 2] {
            self.look(&[]);
        }
        before != self.unread
    }

    /// Never over a file that has not been read yet.
    fn may_write(&self, i: usize) -> io::Result<()> {
        if self.unread[i] { Err(io::Error::other("another program is using the file")) } else { Ok(()) }
    }

    /// Lets go of days older than we promise to keep. True if there were any.
    fn forget(&mut self) -> bool {
        let Some(first) = days_before(&stamp().0, KEEP_DAYS) else { return false };
        let kept = self.diary.days.split_off(&first);
        !std::mem::replace(&mut self.diary.days, kept).is_empty()
    }

    pub fn save_settings(&self) -> io::Result<()> {
        self.may_write(0)?;
        write(&self.dir.join("settings.json"), &self.settings)
    }

    pub fn record(&mut self, kind: Kind, how: &str) -> io::Result<()> {
        let (day, time) = stamp();
        // The user has deleted the file by hand: then the old days stay deleted.
        if self.kept && fs::metadata(self.dir.join("diary.json")).is_err_and(|e| e.kind() == io::ErrorKind::NotFound) {
            self.diary = Diary::default();
        }
        self.diary.days.entry(day).or_default().push(Entry { time, kind, how: how.into() });
        self.forget();
        self.save_diary()
    }

    pub fn save_diary(&mut self) -> io::Result<()> {
        self.may_write(1)?;
        write(&self.dir.join("diary.json"), &self.diary)?;
        self.kept = true;
        Ok(())
    }

    pub fn today(&self) -> &[Entry] {
        self.diary.days.get(&stamp().0).map_or(&[], |v| v)
    }

    /// A table for a spreadsheet. `by` is what stands between the columns.
    pub fn csv(&self, by: char) -> String {
        let mut s = format!("date{by}time{by}break{by}how\r\n");
        for (d, v) in &self.diary.days {
            for e in v {
                s += &format!("{d}{by}{}{by}{}{by}{}\r\n", e.time, e.kind.id(), e.how);
            }
        }
        s
    }

    /// Removes only the files this app makes, then the folder if nothing else is in it.
    pub fn delete_all(&mut self) -> io::Result<()> {
        let mut left = Ok(());
        // The diary first. One file that is in use does not save the others.
        for f in ["diary.json", "diary.tmp", "diary.unreadable.json", "settings.json", "settings.tmp", "settings.unreadable.json", "licences.txt"] {
            match fs::remove_file(self.dir.join(f)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => left = Err(e),
                // What is gone from the disk is gone from here at once, whatever happens to
                // the other files. Otherwise the next break would write it all back.
                _ if f == "diary.json" => (self.diary, self.unread[1], self.kept) = (Diary::default(), false, false),
                _ if f == "settings.json" => (self.settings, self.unread[0]) = (Settings { toured: true, ..Settings::default() }, false),
                _ => {}
            }
        }
        self.news = None;
        left?;
        let _ = fs::remove_dir(&self.dir);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = env::temp_dir().join(format!("unbreakables-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn round_trip_export_and_delete() {
        let d = temp("trip");
        let mut s = Store::open(d.clone());
        assert_eq!(s.settings, Settings::default());
        s.settings.chime = false;
        s.settings.rules[0].every = 33;
        s.save_settings().unwrap();
        s.record(Kind::Water, "done").unwrap();
        s.record(Kind::Walk, "away from the desk").unwrap();
        let mut again = Store::open(d.clone());
        assert_eq!(again.settings, s.settings);
        assert_eq!(again.today().len(), 2);
        assert_eq!(again.csv(';').lines().count(), 3);
        assert!(again.csv(';').contains(";water;done"));
        fs::write(d.join("mine.txt"), "not ours").unwrap();
        again.delete_all().unwrap();
        assert!(!d.join("diary.json").exists() && !d.join("settings.json").exists());
        assert!(d.join("mine.txt").exists(), "never touches other files");
        fs::remove_dir_all(d).unwrap();
    }

    /// A backup or a virus scanner holds the files while the app starts.
    #[test]
    fn a_file_in_use_is_not_overwritten() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = temp("held");
        let mut s = Store::open(d.clone());
        (s.settings.toured, s.settings.rules[0].every) = (true, 33);
        s.save_settings().unwrap();
        s.record(Kind::Water, "done").unwrap();
        let hold = |f: &str| fs::OpenOptions::new().read(true).share_mode(0).open(d.join(f)).unwrap();
        let held = (hold("settings.json"), hold("diary.json"));
        let mut s = Store::open(d.clone());
        assert!(s.settings.toured && s.news.is_some());
        assert!(s.save_settings().is_err() && s.record(Kind::Eyes, "done").is_err() && !s.look_again());
        drop(held);
        assert!(s.look_again() && s.news.is_none());
        assert_eq!((s.settings.rules[0].every, s.today().len()), (33, 2));
        s.save_diary().unwrap();
        assert_eq!(Store::open(d.clone()).today().iter().map(|e| e.kind).collect::<Vec<_>>(), [Kind::Water, Kind::Eyes]);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn damaged_or_odd_files_are_survivable() {
        let d = temp("odd");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("diary.json"), "{ not json").unwrap();
        fs::write(d.join("settings.json"), r#"{"rules":[{"every":0},{"every":99999,"secs":1},{},{}],"cast":"nope","style":"lifelike","future":1}"#).unwrap();
        let s = Store::open(d.clone());
        assert!(s.diary.days.is_empty());
        assert!(d.join("diary.unreadable.json").exists());
        assert_eq!((s.settings.rules[0].every, s.settings.rules[1].every, s.settings.rules[1].secs), (1, 600, 300));
        assert_eq!(s.settings.cast, "animals");
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn dates() {
        for (from, n, to) in [("2026-12-24", 0, "2026-12-24"), ("2026-12-24", 90, "2026-09-25"), ("2026-01-01", 1, "2025-12-31"), ("2024-03-01", 1, "2024-02-29"), ("2025-03-01", 1, "2025-02-28"), ("2024-12-31", 366, "2023-12-31"), ("2000-03-01", 1, "2000-02-29")] {
            assert_eq!(days_before(from, n).as_deref(), Some(to));
        }
        // Step by step through eight years, no date is skipped or repeated.
        let (mut d, mut n) = ("2028-12-31".to_string(), 0);
        while d.as_str() > "2020-12-31" {
            let e = days_before(&d, 1).unwrap();
            assert!(e < d && days_before("2028-12-31", n + 1).as_ref() == Some(&e));
            (d, n) = (e, n + 1);
        }
        assert_eq!(n, 2922);
        assert_eq!(days_before("nonsense", 1), None);
    }

    #[test]
    fn a_deleted_diary_does_not_come_back() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = temp("gone");
        for held in ["settings.json", "licences.txt"] {
            let mut s = Store::open(d.clone());
            s.save_settings().unwrap();
            fs::write(d.join("licences.txt"), "x").unwrap();
            s.record(Kind::Eyes, "done").unwrap();
            // Others may read it, but not delete it.
            let f = fs::OpenOptions::new().read(true).share_mode(1).open(d.join(held)).unwrap();
            assert!(s.delete_all().is_err() && s.today().is_empty());
            drop(f);
            s.record(Kind::Water, "done").unwrap();
            assert_eq!(s.today().len(), 1);
            assert!(!fs::read_to_string(d.join("diary.json")).unwrap().contains("eyes"));
        }
        // Deleted by hand while the app runs.
        let mut s = Store::open(d.clone());
        s.record(Kind::Walk, "done").unwrap();
        fs::remove_file(d.join("diary.json")).unwrap();
        s.record(Kind::Water, "done").unwrap();
        assert_eq!(s.today().len(), 1);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_damaged_diary_is_kept_aside() {
        let d = temp("bytes");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("diary.json"), b"{\"days\":{\"2026-12-20\":[]}} \xff").unwrap();
        Store::open(d.clone()).record(Kind::Eyes, "done").unwrap();
        assert!(d.join("diary.unreadable.json").exists());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn keeps_ninety_days() {
        let d = temp("ninety");
        let mut s = Store::open(d.clone());
        let today = stamp().0;
        // Only every second day has entries: it is the date that counts, not their number.
        for i in (2..200).step_by(2) {
            s.diary.days.insert(days_before(&today, i).unwrap(), vec![]);
        }
        s.record(Kind::Eyes, "done").unwrap();
        assert_eq!(s.diary.days.len(), 46);
        assert_eq!(s.diary.days.keys().next(), days_before(&today, 90).as_ref());
        assert_eq!(s.today().len(), 1);
        // Old days also go when the app starts, from the file too.
        s.diary.days.insert("2024-02-29".into(), vec![]);
        s.save_diary().unwrap();
        assert_eq!(Store::open(d.clone()).diary.days.len(), 46);
        assert!(!fs::read_to_string(d.join("diary.json")).unwrap().contains("2024-02-29"));
        fs::remove_dir_all(d).unwrap();
    }
}
