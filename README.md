# The Unbreakables

*Take breaks. Don't break.*

A small Windows app that helps people at a desk take healthy breaks. When it is time to rest your eyes, take a walk, drink water or stretch, a character comes in along the taskbar and asks. You choose: "Let's go", "In 5 min" or "Can't now".

![Six superheroes, each with a speech bubble for a break](art/samples/heroes_in_app.png)

- **Ten characters:** four animals and six superheroes, all original. Choose one set or both.
- **Yours to set:** every break can be changed or switched off.
- **Polite:** it waits for a pause in your typing, stays quiet in calls and presentations, and never takes the keyboard from your work.
- **Private:** no keyboard or mouse hooks, no network code. It never reads what you type, your screen or your apps' names. Your diary stays on your computer, and you can export or delete it.
- **Light:** one .exe, no installation, no administrator rights, no graphics card needed.

## Build it

There is no download yet. You need Windows and Rust with the `stable-x86_64-pc-windows-gnu` toolchain. In PowerShell, from the `app` folder:

    .\build.ps1

This makes `dist\Unbreakables.exe`. It is unsigned unless you sign it with your own certificate, so Windows may warn about it or block it.

## Not tested yet

A low-end laptop, two screens, real calls and real screen readers. The app does not follow Windows' "Text size" setting.

## Find your way

| Folder | What is in it |
|---|---|
| [app](app/README.md) | the program, what it can and cannot tell, notes for IT, tests |
| [story](story/README.md) | what the characters say, and the rules for new lines |
| [art](art) | the finished pictures of the characters |
| [tools](tools) | the drawing tool, and a check of what the .exe asks Windows for |

This app is not a medical product.

## Licence

MIT, see [LICENSE](LICENSE). The libraries and the lettering have their own licences, listed in [app/assets/licences.txt](app/assets/licences.txt).
