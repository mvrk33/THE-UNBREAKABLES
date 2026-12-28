# For IT, privacy officers and works councils

The Unbreakables is one portable .exe. It needs no installation and no administrator rights, has no network code, and keeps its data on the user's computer. This page says exactly what it can tell, what it stores and what to look at before you allow it. The source is public, so all of it can be checked.

![The Privacy page of the app](images/privacy.png)

In short:

| Question | Answer |
|---|---|
| Does it read keys, screens, window titles or app names? | No |
| Does it listen or watch? | No. It only learns whether a microphone or camera is in use |
| Does it send anything? | No |
| Does the employer get reports? | No. There are no reports, rankings or accounts |
| Who can open the diary? | The user, and anyone who can open that user's files on the computer, such as administrators |
| Is it a medical product? | No, and it makes no health claims |

## What it can and cannot tell

| It can tell | How (all in `app/src/sense.rs`, plus lock messages in `app/src/main.rs`) |
|---|---|
| Time since the last input | `GetLastInputInfo` |
| Where the pointer is | `GetCursorPos` |
| Locked or unlocked | Windows session messages; while locked, it also asks Windows every five seconds (`WTSQuerySessionInformation`), in case the unlock message is missed |
| Full screen or presenting | `SHQueryUserNotificationState` |
| Microphone in use, yes or no | state of the recording sessions; no sound is opened |
| Camera in use, yes or no | Windows' camera activity report; only the "streaming" flag is read. The report also holds the numbers of the programs using the camera; the app does not read them |
| The edges of one window, to sit on | `WindowFromPoint` at a few points of the screen, then `GetWindowRect`; no title, class or program is asked for |

It has no keyboard or mouse hooks. It does not read keys, text, other windows' titles, app names, the screen, sound or pictures. It has no network code. Windows itself may load a network library (`ws2_32.dll`) into the program along with other parts of Windows.

`python tools/check_exe.py` lists every Windows function linked into the .exe and fails if a forbidden one appears. It also fails on any function that is not in `tools/allowed_functions.txt`, the list of those already looked at. It cannot see a function looked up by name while the app runs, or what is done through COM (the microphone and camera checks, the Startup shortcut, names for screen readers), so a reviewer should read the source too. The list contains `GetWindowText` and `GetForegroundWindow`: the app uses them for its own windows, and to see whether one of its windows is in front. `GetDC` is for drawing in its own windows and measuring text.

## Data

`settings.json` and `diary.json` in `%LOCALAPPDATA%\Unbreakables`. The diary holds the time, the kind of break and how it ended, for the last 90 days; older days are deleted. The limit goes by the clock of the computer. Five minutes to three hours without input is written down as a walk, with the time of the return, unless it began in a call or a presentation. "Can't now", "In 5 min" and a break that is closed by something else within its first ten seconds are not written down.

If a file cannot be read, it is set aside as `diary.unreadable.json` or `settings.unreadable.json` and the user is told; one set aside from the diary is deleted after 90 days. If a file is only in use, nothing is overwritten and the app tries again. **Licences** on the Privacy page writes `licences.txt` into the same folder to show it. **Delete everything** removes all of these. **My day** can export it, open the folder or delete everything. Nothing is sent anywhere.

## Before you allow it

- The .exe is **unsigned** until someone builds it with your certificate ([how](../app/README.md#build)).
- Microsoft Defender can block an unsigned build, for example by the attack surface reduction rule "Use advanced protection against ransomware". This happened once during development, when a script started the program; started by hand, it ran. Every new build is a new file for Defender and may be blocked again. The app does nothing to get around this. Please review the app, sign it, and decide whether to allow it.
- Keep the .exe in a folder that other users cannot write to, not in Downloads or on an open share. Like most programs, it would load a Windows library of the same name (such as `winmm.dll`) from its own folder first.
- The app itself writes no registry entries (Windows' own "Save as" window, used by Export, may remember the last folder). It starts with Windows only if the user switches that on in Settings (off at first). The switch makes an ordinary shortcut, `The Unbreakables.lnk`, in the user's own Startup folder, and removes it again (`app/src/startup.rs`). Windows lists it under Settings, Apps, Startup, and can switch it off there; the app does not see that and still shows its own switch as on. If the .exe that the shortcut points to is gone, the next copy that is started takes its place.

## Not tested yet

A low-end laptop, two screens at once, real calls in Teams or other apps, and real screen readers. The app does not follow Windows' "Text size" setting. An app that keeps the microphone open all day holds back all breaks.
