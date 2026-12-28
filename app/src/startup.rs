//! "Start with Windows": an ordinary shortcut in the user's own Startup folder, made only
//! when the user switches it on, and removed when it is switched off. Nothing is written
//! to the registry and no administrator rights are needed. Windows lists it under
//! Settings, Apps, Startup, where it can be switched off too.

use crate::paint::wide;
use std::path::{Path, PathBuf};
use std::{env, fs, io};
use windows::core::{Interface, PCWSTR};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ};
use windows::Win32::UI::Shell::{FOLDERID_Startup, IShellLinkW, SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT, SLGP_RAWPATH};

/// Given to the app by the shortcut: start by the clock, without opening the window.
pub const TRAY_ONLY: &str = "--tray";

fn file() -> Option<PathBuf> {
    // Tests keep away from the real folder.
    if let Some(d) = crate::dev("--data") {
        return Some(Path::new(&d).join("startup").join("The Unbreakables.lnk"));
    }
    let dir = unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Startup, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string();
        CoTaskMemFree(Some(p.0 as _));
        s.ok()?
    };
    Some(Path::new(&dir).join("The Unbreakables.lnk"))
}

pub fn is_on() -> bool {
    file().is_some_and(|f| f.exists())
}

pub fn set(on: bool) -> io::Result<()> {
    let f = file().ok_or_else(|| io::Error::other("Windows did not name the Startup folder"))?;
    if on {
        fs::create_dir_all(f.parent().unwrap_or(&f))?;
        return Ok(link(&f, &env::current_exe()?)?);
    }
    match fs::remove_file(f) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

fn link(f: &Path, exe: &Path) -> windows::core::Result<()> {
    let w = |p: &Path| wide(&p.display().to_string());
    let (target, dir, f) = (w(exe), w(exe.parent().unwrap_or(exe)), w(f));
    let (args, about) = (wide(TRAY_ONLY), wide("Offers short breaks"));
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(PCWSTR(target.as_ptr()))?;
        l.SetArguments(PCWSTR(args.as_ptr()))?;
        l.SetWorkingDirectory(PCWSTR(dir.as_ptr()))?;
        l.SetDescription(PCWSTR(about.as_ptr()))?;
        l.cast::<IPersistFile>()?.Save(PCWSTR(f.as_ptr()), true)
    }
}

/// The program the shortcut starts.
pub fn target() -> Option<PathBuf> {
    let f = wide(&file()?.display().to_string());
    let mut b = [0u16; 1024];
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(PCWSTR(f.as_ptr()), STGM_READ).ok()?;
        l.GetPath(&mut b, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32).ok()?;
    }
    let n = b.iter().position(|c| *c == 0)?;
    Some(String::from_utf16_lossy(&b[..n]).into())
}

/// If the .exe was moved or renamed, a switch that is on points at the one that is running
/// now. As long as the old one is there, it stays the one the user has chosen.
pub fn mend() {
    if is_on() && target().is_some_and(|t| fs::metadata(t).is_err_and(|e| e.kind() == io::ErrorKind::NotFound)) {
        let _ = set(true);
    }
}
