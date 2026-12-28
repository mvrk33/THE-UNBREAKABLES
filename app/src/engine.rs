//! Decides when to offer a break. No Windows calls and no real clock in here:
//! everything arrives through `Input`, so the rules can be tested on simulated days.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Hash, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Eyes,
    Walk,
    Water,
    Stretch,
}

pub const KINDS: [Kind; 4] = [Kind::Eyes, Kind::Walk, Kind::Water, Kind::Stretch];

impl Kind {
    pub fn id(self) -> &'static str {
        ["eyes", "walk", "water", "stretch"][self as usize]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Rule {
    pub on: bool,
    /// Minutes between breaks. For stretch, minutes of heavy input.
    pub every: u32,
    /// Walk only: minutes when input has been heavy.
    pub heavy: u32,
    /// Length of the guided break in seconds. Water has none.
    pub secs: u32,
}

impl Default for Rule {
    fn default() -> Self {
        Rule { on: true, every: 20, heavy: 0, secs: 0 }
    }
}

pub fn default_rules() -> [Rule; 4] {
    let r = |every, heavy, secs| Rule { on: true, every, heavy, secs };
    [r(20, 0, 20), r(50, 40, 300), r(60, 0, 0), r(25, 0, 40)]
}

const AWAY: u64 = 120_000;
const COUNTS_AS_WALK: u64 = 300_000;
pub const LULL: u64 = 3_000;
pub const WAIT_FOR_LULL: u64 = 180_000;
const GAP: u64 = 240_000;
/// A call that drops for a moment, or a change of slides, is not the end of it.
const AFTER_CALL: u64 = 20_000;
const SNOOZE: f64 = 300.0;
/// In a call or a presentation people listen without touching anything: they are still there.
const AWAY_IN_CALL: u64 = 3 * 3_600_000;
/// Longer than this is a meeting elsewhere or the night, not a walk. The timers start anew, but nothing
/// is written down about it.
const NOT_A_WALK: u64 = 3 * 3_600_000;
/// A longer silence between ticks means the computer was asleep.
const SLEPT: u64 = 15_000;

pub struct Input {
    pub now: u64,
    /// Time since the last key press or mouse action. Which one is never known.
    pub idle: u64,
    pub locked: bool,
    /// In a call, presenting, or something is full screen.
    pub call: bool,
    /// The same, or the user paused the breaks.
    pub busy: bool,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Event {
    Offer(Kind),
    /// Take the open prompt away without a word: the person left, or a call began.
    Withdraw,
    /// Back after five minutes to three hours away.
    Walked,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Answer {
    Done,
    Later,
    No,
}

#[derive(Default)]
pub struct Engine {
    last: Option<u64>,
    /// Seconds collected towards each break. For stretch, only heavy minutes count.
    pub t: [f64; 4],
    snooze: [Option<f64>; 4],
    minute: (f64, f64),
    desk_minutes: u32,
    heavy_minutes: u32,
    waiting: Option<u64>,
    closed: Option<u64>,
    open: Option<Kind>,
    /// The open card is one the user asked for, so a call does not take it away.
    asked: bool,
    guiding: bool,
    away_since: Option<u64>,
    /// When the last guided break ended. Time before that was the break, not an absence.
    ended: u64,
    /// When the last call was still on. Quiet minutes before that were spent listening.
    called: u64,
    /// The absence began in a call: listening with the screen locked is not a walk.
    from_call: bool,
    /// It was a walk, and the person has not touched the computer since.
    walked: bool,
    pub held: bool,
    /// Since when the break that was offered last had been waiting for a pause in input.
    pub due_since: u64,
}

#[cfg(feature = "dev")]
impl Engine {
    pub fn waits_for_an_answer(&self) -> bool {
        self.open.is_some()
    }
    pub fn inside(&self) -> String {
        format!("open {:?} guiding {} waiting since {:?} closed {:?} away since {:?} last {:?}", self.open, self.guiding, self.waiting, self.closed, self.away_since, self.last)
    }
}

impl Engine {
    fn wants(&self, k: Kind, r: &Rule) -> bool {
        let i = k as usize;
        if !r.on {
            return false;
        }
        if let Some(s) = self.snooze[i] {
            return s <= 0.0;
        }
        self.t[i] >= self.limit(k, r)
    }

    /// Seconds to collect before a break is due. A busy walk comes sooner.
    fn limit(&self, k: Kind, r: &Rule) -> f64 {
        let heavy = k == Kind::Walk && r.heavy > 0 && self.desk_minutes > 0 && self.heavy_minutes * 2 >= self.desk_minutes;
        let limit = if heavy { r.heavy.min(r.every) } else { r.every };
        limit.max(1) as f64 * 60.0
    }

    fn reset(&mut self, k: Kind) {
        self.t[k as usize] = 0.0;
        self.snooze[k as usize] = None;
        if k == Kind::Walk {
            self.desk_minutes = 0;
            self.heavy_minutes = 0;
        }
    }

    /// A break that was switched on again starts a new round.
    pub fn renew(&mut self, k: Kind) {
        self.reset(k);
    }

    pub fn snoozed(&self, k: Kind) -> bool {
        self.snooze[k as usize].is_some()
    }

    /// Leaving the desk rests the eyes and loosens the body too.
    fn reset_after_walk(&mut self) {
        for k in [Kind::Walk, Kind::Eyes, Kind::Stretch] {
            self.reset(k);
        }
    }

    pub fn tick(&mut self, i: Input, rules: &[Rule; 4]) -> Vec<Event> {
        let mut out = vec![];
        let prev = self.last.replace(i.now).unwrap_or(i.now);
        let dt = i.now.saturating_sub(prev);
        if dt > SLEPT && self.away_since.is_none() {
            self.away_since = Some(prev);
            self.from_call = self.called == prev && prev > 0;
        }
        if self.guiding {
            return out;
        }

        // Something at an empty desk may use the microphone too: only input says who is back.
        let still = self.away_since.is_some_and(|s| i.now.saturating_sub(i.idle) <= s);
        if i.call && self.away_since.is_none() {
            self.called = i.now;
        }
        let away = i.locked || if i.call { i.idle >= AWAY_IN_CALL || still } else { i.idle.min(i.now - self.called) >= AWAY };
        if away {
            if self.away_since.is_none() {
                let quiet = i.now.saturating_sub(i.idle).max(self.ended).max(if i.call { 0 } else { self.called });
                self.from_call = i.call;
                self.away_since = Some(if i.locked { i.now - i.idle.min(dt) } else { quiet });
                // The quiet minutes before we noticed were not desk time.
                if !i.locked {
                    for t in &mut self.t[..3] {
                        *t = (*t - (i.now - quiet).min(AWAY) as f64 / 1000.0).max(0.0);
                    }
                }
                self.minute = (0.0, 0.0);
            }
            self.waiting = None;
            self.asked = false;
            if self.open.take().is_some() {
                self.closed = Some(i.now);
                out.push(Event::Withdraw);
            }
            return out;
        }
        if let Some(s) = self.away_since.take() {
            // The computer slept with a prompt open, or with its character on the way in.
            if dt > SLEPT && self.open.take().is_some() {
                self.asked = false;
                self.closed = Some(i.now);
                out.push(Event::Withdraw);
            }
            let gone = i.now.saturating_sub(s);
            let same_walk = std::mem::take(&mut self.walked);
            if gone >= COUNTS_AS_WALK {
                self.reset_after_walk();
                // Staying away after a guided walk is still that walk.
                if !same_walk && gone <= NOT_A_WALK && !self.from_call {
                    out.push(Event::Walked);
                }
            } else if gone >= AWAY {
                self.reset(Kind::Eyes);
            }
            return out;
        }

        if i.now.saturating_sub(i.idle) > self.ended {
            self.walked = false;
        }
        let s = dt as f64 / 1000.0;
        for k in [Kind::Eyes, Kind::Walk, Kind::Water] {
            self.t[k as usize] += s;
        }
        for z in self.snooze.iter_mut().flatten() {
            *z -= s;
        }
        self.minute.0 += s;
        if i.idle < dt {
            self.minute.1 += s;
        }
        if self.minute.0 >= 60.0 {
            let heavy = self.minute.1 >= 30.0;
            self.desk_minutes += 1;
            if heavy {
                self.heavy_minutes += 1;
                self.t[Kind::Stretch as usize] += 60.0;
            }
            self.minute = (0.0, 0.0);
        }

        let next = [Kind::Walk, Kind::Stretch, Kind::Water, Kind::Eyes].into_iter().filter(|&k| self.wants(k, &rules[k as usize]));
        // Of those that are due: first one that was not put off, then the one that has waited
        // longest since. Otherwise two that are put off again and again would shut out the rest.
        let put_off = |k: Kind| self.snooze[k as usize].unwrap_or(f64::NEG_INFINITY);
        let next = next.min_by(|&a, &b| put_off(a).total_cmp(&put_off(b)));
        self.held = i.busy && (next.is_some() || self.open.is_some());
        if i.busy {
            self.waiting = None;
            if self.asked {
                return out;
            }
            if self.open.take().is_some() {
                self.closed = Some(i.now);
                out.push(Event::Withdraw);
            }
            return out;
        }
        if let Some(k) = self.open {
            // Switched off in Settings while it asks.
            if !self.asked && !rules[k as usize].on {
                self.missed(i.now);
                out.push(Event::Withdraw);
            }
            return out;
        }
        let Some(k) = next else {
            self.waiting = None;
            return out;
        };
        if self.closed.is_some_and(|c| i.now - c < GAP) || self.called > 0 && i.now - self.called < AFTER_CALL {
            return out;
        }
        let since = *self.waiting.get_or_insert(i.now);
        if i.idle >= LULL || i.now - since >= WAIT_FOR_LULL {
            self.waiting = None;
            self.due_since = since;
            self.open = Some(k);
            out.push(Event::Offer(k));
        }
        out
    }

    /// Minutes until a break is due, rounded up. None if it is switched off.
    pub fn left(&self, k: Kind, r: &Rule) -> Option<u32> {
        if !r.on {
            return None;
        }
        let secs = self.snooze[k as usize].unwrap_or(self.limit(k, r) - self.t[k as usize]);
        Some((secs.max(0.0) / 60.0).ceil() as u32)
    }

    /// The break that is due first, and in how many minutes. Stretch counts only
    /// busy minutes, so it is left out: nobody can say when it will come.
    pub fn next(&self, rules: &[Rule; 4]) -> Option<(Kind, u32)> {
        [Kind::Walk, Kind::Water, Kind::Eyes].into_iter().filter_map(|k| Some((k, self.left(k, &rules[k as usize])?))).min_by_key(|x| x.1)
    }

    /// The user opened a break themselves.
    pub fn opened(&mut self, k: Kind) {
        self.asked = true;
        self.open = Some(k);
        self.waiting = None;
    }

    /// Nobody saw the card, or it could not be shown. The break stays due and is tried again later.
    pub fn missed(&mut self, now: u64) {
        self.open = None;
        self.asked = false;
        self.closed = Some(now);
    }

    /// "Let's go": timers stand still until the guided break ends.
    pub fn start(&mut self, k: Kind) {
        self.open = Some(k);
        self.guiding = true;
    }

    pub fn answer(&mut self, k: Kind, a: Answer, now: u64) {
        self.open = None;
        self.asked = false;
        if std::mem::take(&mut self.guiding) {
            self.ended = now;
            self.walked = k == Kind::Walk;
        }
        self.closed = Some(now);
        // It ended by itself right after the computer woke up: the sleep still counts as time away.
        if let Some(l) = self.last.replace(now).filter(|&l| now.saturating_sub(l) > SLEPT) {
            self.away_since.get_or_insert(l);
        }
        match a {
            Answer::Later => self.snooze[k as usize] = Some(SNOOZE),
            Answer::Done if k == Kind::Walk => self.reset_after_walk(),
            _ => self.reset(k),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lives through simulated time one second at a time.
    struct Sim {
        e: Engine,
        r: [Rule; 4],
        now: u64,
        idle: u64,
        busy: bool,
        locked: bool,
        log: Vec<(u64, Event)>,
    }

    fn only(on: &[Kind]) -> Sim {
        let mut r = default_rules();
        for k in KINDS {
            r[k as usize].on = on.contains(&k);
        }
        Sim { e: Engine::default(), r, now: 1_000_000, idle: 0, busy: false, locked: false, log: vec![] }
    }

    impl Sim {
        /// `every`: an input arrives every so many seconds. 0 = hands off.
        fn run(&mut self, secs: u64, every: u64) -> &mut Self {
            for n in 1..=secs {
                self.now += 1000;
                self.idle = if every > 0 && n % every == 0 { 0 } else { self.idle + 1000 };
                for ev in self.e.tick(Input { now: self.now, idle: self.idle, locked: self.locked, call: self.busy, busy: self.busy }, &self.r) {
                    self.log.push((self.now, ev));
                }
            }
            self
        }
        fn offers(&self) -> Vec<Kind> {
            self.log.iter().filter_map(|(_, e)| if let Event::Offer(k) = e { Some(*k) } else { None }).collect()
        }
        fn minute(&self, i: usize) -> f64 {
            (self.log[i].0 - 1_000_000) as f64 / 60_000.0
        }
    }

    #[test]
    fn eyes_after_twenty_minutes() {
        let mut s = only(&[Kind::Eyes]);
        s.run(19 * 60, 5);
        assert!(s.log.is_empty());
        s.run(120, 5);
        assert_eq!(s.offers(), [Kind::Eyes]);
        assert!((20.0..20.2).contains(&s.minute(0)), "{}", s.minute(0));
    }

    #[test]
    fn a_card_that_failed_to_open_is_tried_again() {
        let mut s = only(&[Kind::Eyes]);
        s.run(21 * 60, 5);
        assert_eq!(s.offers().len(), 1);
        s.e.missed(s.now);
        s.run(3 * 60, 5);
        assert_eq!(s.offers().len(), 1);
        s.run(2 * 60, 5);
        assert_eq!(s.offers().len(), 2);
    }

    #[test]
    fn walk_at_fifty_or_forty_when_heavy() {
        let mut light = only(&[Kind::Walk]);
        light.run(55 * 60, 5);
        assert!((50.0..50.2).contains(&light.minute(0)), "{}", light.minute(0));
        let mut heavy = only(&[Kind::Walk]);
        // Constant input: no lull, so the offer comes 3 minutes after the 40.
        heavy.run(50 * 60, 1);
        assert!((43.0..43.2).contains(&heavy.minute(0)), "{}", heavy.minute(0));
    }

    /// Listening for an hour is not a walk, and neither is a night at home.
    #[test]
    fn a_call_is_not_a_walk() {
        let mut s = only(&[Kind::Walk]);
        s.run(5 * 60, 5);
        s.busy = true;
        s.run(60 * 60, 0);
        s.busy = false;
        s.run(30, 5);
        assert_eq!(s.log.iter().map(|e| e.1).collect::<Vec<_>>(), [Event::Offer(Kind::Walk)], "it was desk time");
        let mut n = only(&[Kind::Walk]);
        n.run(40 * 60, 5);
        n.run(14 * 3600, 0);
        // Going away right after a call counts from the end of the call.
        let mut c = only(&[Kind::Walk]);
        c.busy = true;
        c.run(30 * 60, 0);
        c.busy = false;
        c.run(4 * 60, 0);
        c.run(5, 1);
        assert!(c.log.is_empty(), "four minutes away are not five");
        c.busy = true;
        c.run(10 * 60, 0);
        c.busy = false;
        c.run(6 * 60, 0);
        c.run(5, 1);
        assert_eq!(c.log.iter().map(|e| e.1).collect::<Vec<_>>(), [Event::Walked]);
        n.run(60, 5);
        assert!(n.log.is_empty() && n.e.t[Kind::Walk as usize] < 100.0, "a new round, and nothing written down");
    }

    #[test]
    fn a_call_with_the_screen_locked_is_not_a_walk() {
        for asleep in [false, true] {
            let mut s = only(&[Kind::Walk]);
            s.run(300, 5);
            s.busy = true;
            s.run(60, 5);
            if asleep {
                s.now += 600_000;
                s.busy = false;
                s.idle = 0;
            } else {
                s.locked = true;
                s.run(600, 0);
                (s.locked, s.busy) = (false, false);
            }
            s.run(5, 1);
            assert!(s.log.is_empty(), "asleep: {asleep}");
            // The next absence counts again.
            s.run(400, 0);
            s.run(5, 1);
            assert_eq!(s.log.iter().map(|e| e.1).collect::<Vec<_>>(), [Event::Walked]);
        }
    }

    #[test]
    fn a_microphone_used_during_lunch_does_not_split_it() {
        let mut s = only(&[Kind::Walk]);
        s.run(300, 5);
        s.run(1800, 0);
        s.busy = true;
        s.run(3, 0);
        s.busy = false;
        s.run(1800, 0);
        s.run(5, 1);
        assert_eq!(s.log.iter().map(|e| e.1).collect::<Vec<_>>(), [Event::Walked]);
    }

    /// "In 5 min", every time, for four hours: every kind still gets its turn.
    #[test]
    fn putting_off_shuts_nobody_out() {
        let mut s = only(&[Kind::Walk, Kind::Water, Kind::Eyes]);
        for i in 0..4 * 3600 {
            s.run(1, (i % 5 == 0) as u64);
            if let Some((_, Event::Offer(k))) = s.log.last().copied() {
                if s.e.open == Some(k) {
                    s.e.answer(k, Answer::Later, s.now);
                }
            }
        }
        for k in [Kind::Walk, Kind::Water, Kind::Eyes] {
            let at: Vec<u64> = s.log.iter().filter(|e| e.1 == Event::Offer(k)).map(|e| e.0).collect();
            assert!(at.len() > 9 && s.now - at.last().unwrap() < 20 * 60_000, "{k:?}: {}", at.len());
        }
    }

    #[test]
    fn a_break_switched_off_does_not_ask_any_more() {
        let mut s = only(&[Kind::Eyes]);
        s.run(21 * 60, 5);
        assert_eq!(s.offers(), [Kind::Eyes]);
        s.r[Kind::Eyes as usize].on = false;
        s.run(2, 5);
        assert_eq!(s.log.last().unwrap().1, Event::Withdraw);
        // One that the user asked for stays.
        s.e.opened(Kind::Eyes);
        s.run(5, 5);
        assert_eq!(s.log.len(), 2);
    }

    #[test]
    fn a_prompt_nobody_saw_stays_due() {
        let mut s = only(&[Kind::Water]);
        s.run(61 * 60, 5);
        s.run(95, 0);
        s.e.missed(s.now);
        s.run(150, 0);
        s.run(5 * 60, 5);
        assert_eq!(s.offers(), [Kind::Water, Kind::Water]);
    }

    #[test]
    fn time_left_for_home() {
        let mut s = only(&[Kind::Eyes]);
        assert_eq!(s.e.left(Kind::Eyes, &s.r[0]), Some(20));
        assert_eq!(s.e.left(Kind::Water, &s.r[2]), None);
        s.run(5 * 60 + 1, 1);
        assert_eq!(s.e.left(Kind::Eyes, &s.r[0]), Some(15));
        s.e.answer(Kind::Eyes, Answer::Later, 0);
        assert_eq!(s.e.left(Kind::Eyes, &s.r[0]), Some(5));
    }

    #[test]
    fn water_after_an_hour() {
        let mut s = only(&[Kind::Water]);
        s.run(62 * 60, 5);
        assert!((60.0..60.2).contains(&s.minute(0)));
    }

    #[test]
    fn stretch_needs_heavy_input() {
        let mut calm = only(&[Kind::Stretch]);
        calm.run(120 * 60, 10);
        assert!(calm.log.is_empty());
        let mut busy = only(&[Kind::Stretch]);
        busy.run(30 * 60, 1);
        assert_eq!(busy.offers(), [Kind::Stretch]);
        assert!((28.0..28.2).contains(&busy.minute(0)), "{}", busy.minute(0));
    }

    #[test]
    fn waits_for_a_three_second_pause_but_not_for_ever() {
        let mut s = only(&[Kind::Eyes]);
        s.run(20 * 60 + 60, 1);
        assert!(s.log.is_empty(), "no prompt while typing");
        s.run(2, 0);
        assert!(s.log.is_empty());
        s.run(1, 0);
        assert_eq!(s.offers(), [Kind::Eyes]);
        let mut t = only(&[Kind::Eyes]);
        t.run(24 * 60, 1);
        assert!((23.0..23.1).contains(&t.minute(0)), "{}", t.minute(0));
    }

    #[test]
    fn four_minutes_between_prompts() {
        let mut s = only(&KINDS);
        for k in KINDS {
            s.e.t[k as usize] = 9999.0;
        }
        s.run(10, 5);
        assert_eq!(s.offers(), [Kind::Walk]);
        s.e.answer(Kind::Walk, Answer::No, s.now);
        s.run(235, 5);
        assert_eq!(s.offers().len(), 1);
        s.run(20, 5);
        assert_eq!(s.offers(), [Kind::Walk, Kind::Stretch]);
    }

    /// Everything is due at the same moment, and each prompt is answered at once.
    #[test]
    fn several_due_together_come_one_by_one() {
        let due = |a: Answer| {
            let mut s = only(&KINDS);
            for k in KINDS {
                s.e.t[k as usize] = 9999.0;
            }
            for _ in 0..20 * 12 {
                let n = s.offers().len();
                s.run(5, 5);
                if s.offers().len() > n {
                    s.e.answer(s.offers()[n], a, s.now);
                }
            }
            s
        };
        // Skipped: the others still come, the most important one first.
        let s = due(Answer::No);
        assert_eq!(s.offers(), [Kind::Walk, Kind::Stretch, Kind::Water, Kind::Eyes]);
        for w in s.log.windows(2) {
            let gap = (w[1].0 - w[0].0) / 1000;
            assert!((240..250).contains(&gap), "four minutes in between: {gap} s");
        }
        // A walk rests the eyes and loosens the body too, so only the water is left.
        assert_eq!(due(Answer::Done).offers(), [Kind::Walk, Kind::Water]);
    }

    /// Put off, one that is due waits its turn behind the others.
    #[test]
    fn put_off_while_another_is_due() {
        let mut s = only(&[Kind::Walk, Kind::Water]);
        (s.e.t[Kind::Walk as usize], s.e.t[Kind::Water as usize]) = (9999.0, 9999.0);
        s.run(5, 5);
        s.e.answer(Kind::Walk, Answer::Later, s.now);
        s.run(250, 5);
        assert_eq!(s.offers(), [Kind::Walk, Kind::Water]);
        s.e.answer(Kind::Water, Answer::Done, s.now);
        s.run(200, 5);
        assert_eq!(s.offers().len(), 2, "due again, but too soon after the last prompt");
        s.run(50, 5);
        assert_eq!(s.offers(), [Kind::Walk, Kind::Water, Kind::Walk]);
    }

    #[test]
    fn only_one_prompt_at_a_time() {
        let mut s = only(&KINDS);
        s.run(3 * 3600, 5);
        assert_eq!(s.offers().len(), 1, "an unanswered prompt is never stacked");
    }

    #[test]
    fn five_minutes_away_counts_as_a_walk() {
        let mut s = only(&[Kind::Walk]);
        s.run(45 * 60, 5).run(5 * 60 + 5, 0).run(10, 1);
        assert_eq!(s.log.len(), 1);
        assert_eq!(s.log[0].1, Event::Walked);
        assert!(s.e.t[Kind::Walk as usize] < 15.0);
    }

    #[test]
    fn a_short_absence_pauses_the_walk_timer_and_rests_the_eyes() {
        let mut s = only(&[]);
        s.run(600, 5).run(180, 0).run(2, 1);
        assert!(s.log.is_empty());
        let w = s.e.t[Kind::Walk as usize];
        assert!((590.0..610.0).contains(&w), "{w}");
        assert!(s.e.t[Kind::Eyes as usize] < 3.0);
    }

    #[test]
    fn no_prompts_while_away_and_open_ones_go() {
        let mut s = only(&[Kind::Eyes]);
        s.run(21 * 60, 5);
        assert_eq!(s.offers().len(), 1);
        s.run(130, 0);
        assert_eq!(s.log.last().unwrap().1, Event::Withdraw);
        s.run(3600, 0);
        assert_eq!(s.offers().len(), 1);
    }

    #[test]
    fn locked_and_asleep_count_as_away() {
        let mut s = only(&[Kind::Walk]);
        s.run(600, 5);
        s.locked = true;
        s.run(301, 5);
        s.locked = false;
        s.run(3, 1);
        assert_eq!(s.log.last().unwrap().1, Event::Walked);
        // Asleep: no ticks at all, then input wakes the computer.
        s.run(600, 5);
        s.now += 3_600_000;
        s.idle = 0;
        s.run(3, 1);
        assert_eq!(s.log.iter().filter(|e| e.1 == Event::Walked).count(), 2);
        assert!(s.e.t[Kind::Walk as usize] < 10.0);
    }

    #[test]
    fn a_short_nap_is_not_a_walk() {
        let mut s = only(&[Kind::Walk]);
        s.run(600, 5);
        s.now += 60_000;
        s.idle = 0;
        s.run(3, 1);
        assert!(s.log.is_empty());
    }

    #[test]
    fn a_break_the_user_asked_for_stays_during_a_call() {
        let mut s = only(&[Kind::Water]);
        s.busy = true;
        s.run(10, 1);
        s.e.opened(Kind::Water);
        s.run(30, 1);
        assert!(s.log.is_empty());
    }

    #[test]
    fn held_during_a_call_then_offered() {
        let mut s = only(&[Kind::Eyes]);
        s.busy = true;
        s.run(40 * 60, 5);
        assert!(s.log.is_empty());
        assert!(s.e.held);
        // It drops for a moment: still quiet.
        s.busy = false;
        s.run(10, 0);
        s.busy = true;
        s.run(60, 5);
        assert!(s.log.is_empty());
        s.busy = false;
        s.run(30, 5);
        assert_eq!(s.offers(), [Kind::Eyes]);
        // A call that starts while a prompt is open takes it away, not the break.
        s.busy = true;
        s.run(2, 1);
        assert_eq!(s.log.last().unwrap().1, Event::Withdraw);
        s.busy = false;
        s.run(250, 5);
        assert_eq!(s.offers().len(), 2);
    }

    #[test]
    fn answers() {
        let mut s = only(&[Kind::Eyes]);
        s.run(21 * 60, 5);
        s.e.answer(Kind::Eyes, Answer::Later, s.now);
        let at = s.now;
        s.run(400, 5);
        assert_eq!(s.offers().len(), 2);
        let wait = (s.log[1].0 - at) / 1000;
        assert!((300..310).contains(&wait), "{wait}");
        s.e.answer(Kind::Eyes, Answer::No, s.now);
        let at = s.now;
        s.run(21 * 60, 5);
        assert!((s.log[2].0 - at) / 1000 >= 1200, "a no starts a full new round");
    }

    #[test]
    fn a_guided_break_stops_the_clock() {
        let mut s = only(&[Kind::Walk, Kind::Water]);
        s.run(51 * 60, 5);
        s.e.start(Kind::Walk);
        let water = s.e.t[Kind::Water as usize];
        s.run(300, 0);
        s.e.answer(Kind::Walk, Answer::Done, s.now);
        s.run(1, 1);
        assert_eq!(s.offers(), [Kind::Walk]);
        assert!(!s.log.iter().any(|e| e.1 == Event::Walked), "not counted twice");
        assert!(s.e.t[Kind::Water as usize] - water < 3.0);
    }

    #[test]
    fn sleep_with_a_prompt_open_counts_as_time_away() {
        // Whichever wakes first: the engine, or the bubble that gives up.
        for gives_up in [false, true] {
            let mut s = only(&[Kind::Eyes, Kind::Walk]);
            s.run(21 * 60, 5);
            assert_eq!(s.offers(), [Kind::Eyes]);
            s.now += 3_600_000;
            if gives_up {
                s.e.answer(Kind::Eyes, Answer::No, s.now);
            }
            s.run(1, 1);
            let after: Vec<_> = s.log.iter().skip(1).map(|e| e.1).collect();
            assert_eq!(after, if gives_up { vec![Event::Walked] } else { vec![Event::Withdraw, Event::Walked] });
            assert!(s.e.t[Kind::Walk as usize] < 3.0, "an hour away is a walk");
            // The app is not silent afterwards.
            s.run(25 * 60, 5);
            assert_eq!(s.offers().len(), 2);
        }
    }

    #[test]
    fn a_guided_walk_with_the_lid_shut_is_one_walk() {
        let mut s = only(&[Kind::Walk]);
        s.run(51 * 60, 5);
        s.e.start(Kind::Walk);
        s.run(5, 0);
        s.now += 1_800_000;
        s.run(1, 1);
        s.e.answer(Kind::Walk, Answer::Done, s.now);
        s.run(5, 1);
        assert!(!s.log.iter().any(|e| e.1 == Event::Walked));
        assert!(s.e.t[Kind::Walk as usize] < 10.0);
    }

    #[test]
    fn a_guided_walk_is_written_down_once() {
        // Back at once, a little later, or much later.
        for late in [1, 10, 60, 200, 1800] {
            let mut s = only(&[Kind::Walk]);
            s.run(51 * 60, 5);
            s.e.start(Kind::Walk);
            s.run(300, 0);
            s.e.answer(Kind::Walk, Answer::Done, s.now);
            s.run(late, 0).run(3, 1);
            assert!(!s.log.iter().any(|e| e.1 == Event::Walked), "back after {late} s");
            assert!(s.e.t[Kind::Walk as usize] < 200.0);
            // A later absence is a new walk.
            s.run(600, 5).run(400, 0).run(3, 1);
            assert_eq!(s.log.iter().filter(|e| e.1 == Event::Walked).count(), 1, "back after {late} s");
        }
    }

    #[test]
    fn switched_on_again_starts_a_new_round() {
        let mut s = only(&[]);
        s.run(3 * 3600, 5);
        s.r[Kind::Water as usize].on = true;
        s.e.renew(Kind::Water);
        s.run(59 * 60, 5);
        assert!(s.log.is_empty());
        s.run(120, 5);
        assert_eq!(s.offers(), [Kind::Water]);
    }

    #[test]
    fn switched_off_means_silent() {
        let mut s = only(&[]);
        s.run(5 * 3600, 5);
        assert!(s.log.is_empty());
    }
}
