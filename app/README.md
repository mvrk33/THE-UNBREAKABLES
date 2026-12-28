# Unbreakables.exe

*Take breaks. Don't break.* A small Windows tray app that offers eye, walk, water and stretch breaks.

One file. No installation and no administrator rights. The first start shows a five-step tour that ends with a page of what is set; no break is offered before **Start** is pressed. After that everything is in one window with four tabs: Home, My day, Settings and Privacy. Closing the window leaves the app by the clock.

To remove it: press **Delete everything** on My day, choose **Quit the app** on Home, then delete the .exe. Or by hand: switch **Start with Windows** off in Settings if it is on, choose **Quit the app** on Home, then delete the .exe and the folder `%LOCALAPPDATA%\Unbreakables`.

What it can and cannot tell, what it stores, and notes for IT are in [docs/for-it.md](../docs/for-it.md). How to use it is in the [user guide](../docs/user-guide.md).

## Build

Needs Rust with the `stable-x86_64-pc-windows-gnu` toolchain. In PowerShell, from this folder:

    .\build.ps1

This makes `dist\Unbreakables.exe` and adds the icon and version. If the old one is running, the new one is saved as `Unbreakables-new.exe`: quit the old one, delete it and rename the new one. Folder names of the person who builds it are kept out of the program.

If this folder is synced (OneDrive), set `CARGO_TARGET_DIR` to a folder outside it before you use `cargo` yourself; `build.ps1` does so by itself.

After a change to the libraries, run `python ../tools/make_licences.py`. To sign it, first set the thumbprint of a code-signing certificate in your Windows certificate store:

    $env:UNBREAKABLES_CERT = '<thumbprint>'
    $env:UNBREAKABLES_TIMESTAMP = '<your timestamp server>'   # optional; the default is DigiCert's

Signing contacts the timestamp server. Without a certificate the script builds anyway and says NOT SIGNED.

## Release

Raise the version in `Cargo.toml`, add it to `CHANGELOG.md`, and push a tag such as `v0.2.0`. GitHub then builds the .exe from that source, runs the tests and `check_exe.py`, and publishes it (`.github/workflows/build.yml`). That .exe is unsigned.

## Test

    cargo test

This covers the break timing, storage, story, characters, and whether every line fits its bubble at 100% to 200% scaling.

    cargo run --features dev -- --data C:\some\test\folder --check report.txt

This opens the real windows and checks that prompts don't take the keyboard focus, that countdowns run their full time, that the character goes off afterwards, and that settings are saved. The `dev` switches are not in the released app.

    cargo run --features dev -- --data C:\some\test\folder --offscreen 1 --dpi 192 --fit report.txt

This measures whether all words fit on every page and in every bubble, with ordinary and with the largest settings, and whether anything stays behind. `--cost report.txt` measures the processor use of a character with an open bubble on the screen. `--shot picture.png --show offer:walk` (or `guide:`, `done:`, `later:`) saves a picture of character and bubble together; `--film folder --who dog` saves a whole visit as a row of pictures; add `--dpi 192`, `--stand 60` (where it stands), `--cast unbreakables` or `--who stormwell`.

    cargo run --features dev -- --data C:\some\test\folder --live report.txt

This runs the whole app off screen for one and a half to five minutes: tray icon, a prompt that comes by itself, locking, and processor use. Someone must be using the computer meanwhile.

    cargo run --features dev -- --data C:\some\test\folder --pet report.txt

This lets a character come in, sit, show its power, leap onto a small test window and drop down again, and saves pictures of it next to the report. The Dog comes unless you add `--who` and another id from `story/sets.json`, such as `eagle` or `stormwell`. `--visit report.txt` instead of `--pet` plays a whole break: it comes in, its bubble opens, it is dragged about, the break runs, it says goodbye and goes. Then the other ways a visit can end, and one without any movement. `--break walk` chooses the break for Baron Timeout, who comes for all four.

## The realistic characters

The character is the reminder; there is no separate card. When a break is due it comes in along the taskbar, sits or stands for a moment and shows its power. Then a small cloud opens above it (beside it if there is no room above) with its line and the three buttons. The cloud is only as high as its words need. The same character and the same bubble run the guided break and say goodbye, and then the character goes off. It can be dragged, and the bubble goes along.

If someone types again while it is coming in, it waits for the next pause, for up to three minutes, and may leap onto the edge of a window meanwhile. The cross beside it, which is there until its bubble opens, or "Send ... away" in the menu, means the same as "Can't now"; during a guided break the menu ends the break early. "Characters walk in" in Settings can be switched off: the character then simply stands there with its bubble, and is gone afterwards. With "Characters move" off, or with animations turned off in Windows, nothing about it moves.

Only one break asks at a time. If several are due, the order is walk, stretch, water, eyes, with at least four minutes between two prompts. A finished walk also counts as the rest for the eyes and the stretch.

All ten characters have realistic pictures. If one ever had none, its bubble would open by itself in the bottom right corner.

To add a character: its file in `tools/fur` and its name in `fur.rs`, or in `cast.rs` and in `HEROES` in `make_pet.py` for a superhero (whose power is eight pictures of the rise and eight of a loop). Then `GUESTS` in `src/main.rs`, `IDS` in `src/story.rs`, the test in `src/film.rs`, `pack` and `highest` in `src/film.rs` (and `posing` or `magic` if it does something special), `ways` in `src/pet.rs` (`seated: true` if its power starts and ends in its resting pose), and `film_width` in `src/puppet.rs` if it should be larger or smaller. The point of the bubble uses `face` in `sets.json`.

`tools/fur/fur.rs` is our own small 3D renderer, with one file for each character beside it. `tools/fur/make_pet.py` uses it to make all pictures of a character in advance (one to fifteen minutes each on a fast PC) and packs them into `../art/pets`. The app only plays them, so it needs no graphics card.

## Code

| File | What it does |
|---|---|
| `src/engine.rs` | decides when to offer a break |
| `src/sense.rs` | everything the app can sense |
| `src/startup.rs` | the shortcut for starting with Windows |
| `src/card.rs` | the speech cloud: prompt, guided break and goodbye |
| `src/forms.rs` | the app window: tour, Home, My day, Settings, Privacy |
| `src/pet.rs` | the character that comes in when a break is due and stays for it |
| `src/film.rs` | plays the finished pictures of the realistic characters |
| `src/main.rs` | tray icon, menu, one-second timer |
| `src/store.rs` | settings and diary files |
| `src/devtools.rs` | pictures and live checks, only in developer builds |
| `src/story.rs`, `src/puppet.rs`, `src/paint.rs` | words, moving characters, drawing |

The words and art come from `../story/sets.json` and `../art` and are built into the .exe. `../story/README.md` says how to add characters. The libraries used have permissive licences, listed in `assets/licences.txt`; none is GPL. The GNU build of Rust also links small parts of GCC's own support library, which is GPL with the GCC Runtime Library Exception: that exception allows it in programs under any licence. `licences.txt` names the MinGW-w64 runtime and Rust's `addr2line` without their own notices, because the Rust toolchain does not ship them; your legal department may want those added.

The headline letters are the bold Latin part of Baloo 2 by Ek Type, under the SIL Open Font Licence 1.1 (`assets/Baloo2-OFL.txt`), prepared by `tools/make_font.py` and renamed. It is built into the .exe and nothing is installed.
