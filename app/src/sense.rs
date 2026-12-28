//! Everything the app can sense, all in one file so it is easy to check:
//!   1. how long ago the last input was (not what it was)
//!   2. where the pointer is
//!   3. whether something is full screen or presenting
//!   4. whether any app is using the microphone or camera (yes or no)
//!   5. the edges of the window at a point of the screen, so that a character can sit
//!      on it. Not its title, its program or what is in it.
//! Lock and unlock messages arrive in main.rs.
//! There are no keyboard or mouse hooks, and nothing here asks for an app's name.

use std::sync::atomic::{AtomicBool, Ordering};
use windows::core::implement;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::SystemInformation::{GetTickCount, GetTickCount64};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{GetAncestor, GetCursorPos, GetWindowRect, IsIconic, IsWindowVisible, IsZoomed, WindowFromPoint, GA_ROOT};

pub fn now() -> u64 {
    unsafe { GetTickCount64() }
}

pub fn idle() -> u64 {
    // Tests only: pretend the last input was up to this many milliseconds ago,
    // over and over. The released app has no such switch.
    if let Some(ms) = crate::dev("--pretend").and_then(|v| v.parse::<u64>().ok()) {
        return now() % ms.max(1);
    }
    let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        if !GetLastInputInfo(&mut i).as_bool() {
            return 0;
        }
        let d = GetTickCount().wrapping_sub(i.dwTime);
        // An input stamped a moment ahead of the clock is new, not 49 days old.
        if d > u32::MAX - 60_000 { 0 } else { d as u64 }
    }
}

/// True if Windows is sure that this session is not locked.
pub fn unlocked() -> bool {
    use windows::Win32::System::RemoteDesktop::*;
    let (mut p, mut n) = (windows::core::PWSTR::null(), 0u32);
    unsafe {
        if WTSQuerySessionInformationW(WTS_CURRENT_SERVER_HANDLE, WTS_CURRENT_SESSION, WTSSessionInfoEx, &mut p, &mut n).is_err() || p.is_null() {
            return false;
        }
        let i = &*(p.0 as *const WTSINFOEXW);
        let open = n as usize >= size_of::<WTSINFOEXW>() && i.Level == 1 && i.Data.WTSInfoExLevel1.SessionFlags as u32 == WTS_SESSIONSTATE_UNLOCK;
        WTSFreeMemory(p.0 as _);
        open
    }
}

pub fn pointer() -> (i32, i32) {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

/// The window at a point of the screen, and its edges.
pub fn window_at(x: i32, y: i32) -> Option<(HWND, RECT)> {
    let h = unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) };
    edges(h).map(|r| (h, r))
}

/// The edges of a window, unless it is closed, minimised or fills the screen.
pub fn edges(h: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe {
        if h.is_invalid() || !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || IsZoomed(h).as_bool() {
            return None;
        }
        GetWindowRect(h, &mut r).ok()?;
    }
    Some(r)
}

pub fn presenting() -> bool {
    matches!(unsafe { SHQueryUserNotificationState() }, Ok(QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE))
}

static IN_CALL: AtomicBool = AtomicBool::new(false);

/// Is a microphone or camera in use? Checked every three seconds, on a thread
/// of its own so that a slow sound driver can never make the app stutter.
pub fn in_call() -> bool {
    IN_CALL.load(Ordering::Relaxed)
}

pub fn watch_calls() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        std::thread::spawn(watch);
    });
}

fn watch() {
    {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let c = Calls::new();
        loop {
            IN_CALL.store(c.camera() || c.microphone(), Ordering::Relaxed);
            std::thread::sleep(std::time::Duration::from_secs(3));
        }
    }
}

static CAMERA: AtomicBool = AtomicBool::new(false);

/// Windows calls this when any camera starts or stops. The report also holds
/// process ids; we only read the "is it streaming" flag.
#[implement(IMFSensorActivitiesReportCallback)]
struct CameraWatch;

impl IMFSensorActivitiesReportCallback_Impl for CameraWatch_Impl {
    fn OnActivitiesReport(&self, report: Option<&IMFSensorActivitiesReport>) -> windows::core::Result<()> {
        let mut on = false;
        if let Some(r) = report {
            unsafe {
                for i in 0..r.GetCount()? {
                    let cam = r.GetActivityReport(i)?;
                    for j in 0..cam.GetProcessCount()? {
                        on |= cam.GetProcessActivity(j)?.GetStreamingState()?.as_bool();
                    }
                }
            }
        }
        CAMERA.store(on, Ordering::Relaxed);
        Ok(())
    }
}

pub struct Calls {
    devices: Option<IMMDeviceEnumerator>,
    camera: Option<IMFSensorActivityMonitor>,
}

impl Calls {
    /// COM must be ready on this thread. If a part is unavailable we carry on without it.
    pub fn new() -> Self {
        unsafe {
            let devices = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok();
            let camera = (|| {
                MFStartup(MF_VERSION, MFSTARTUP_LITE).ok()?;
                let cb: IMFSensorActivitiesReportCallback = CameraWatch.into();
                let m = MFCreateSensorActivityMonitor(&cb).ok()?;
                m.Start().ok()?;
                Some(m)
            })();
            Calls { devices, camera }
        }
    }

    #[cfg(any(test, feature = "dev"))]
    pub fn watching(&self) -> (bool, bool) {
        (self.devices.is_some(), self.camera.is_some())
    }

    pub fn camera(&self) -> bool {
        CAMERA.load(Ordering::Relaxed)
    }

    /// True if any recording session is running. Opens no audio stream itself.
    pub fn microphone(&self) -> bool {
        self.mic().unwrap_or(false)
    }

    fn mic(&self) -> windows::core::Result<bool> {
        let Some(d) = &self.devices else { return Ok(false) };
        unsafe {
            let all = d.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
            for i in 0..all.GetCount()? {
                let Ok(m) = all.Item(i).and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)) else { continue };
                let Ok(list) = m.GetSessionEnumerator() else { continue };
                for j in 0..list.GetCount()? {
                    // One that ends at this moment does not hide the others.
                    if list.GetSession(j).and_then(|s| s.GetState()).is_ok_and(|s| s == AudioSessionStateActive) {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }
}

impl Drop for Calls {
    fn drop(&mut self) {
        if let Some(c) = &self.camera {
            let _ = unsafe { c.Stop() };
        }
    }
}

