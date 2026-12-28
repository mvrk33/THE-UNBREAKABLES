# The Unbreakables

*Take breaks. Don't break.*

A small Windows app that helps people at a desk take healthy breaks. When it is time to rest your eyes, take a walk, drink water or stretch, a character comes in along the taskbar and asks. You choose.

![A superhero walks in, asks for a walk, and the break begins](docs/images/a-visit.gif)

**[Download](https://github.com/mvrk33/THE-UNBREAKABLES/releases)** · **[User guide](docs/user-guide.md)** · **[For IT and privacy](docs/for-it.md)** · **[Changes](CHANGELOG.md)**

> The .exe is not signed yet, so Windows or your company may warn about it or block it. On a work computer, ask IT first.

## About

People who work at a screen often forget to look up, stand up or drink something. Most reminders are easy to click away, and some feel like being watched. The Unbreakables tries another way: a friendly character comes by, asks once, and accepts a no.

- **For whom:** anyone who works at a Windows computer, and workplaces that want to encourage breaks without checking on people.
- **The idea:** breaks make you strong. The app never shames anyone, never locks the screen, and has no scores or rankings.
- **Made with:** Rust and plain Windows functions. The characters are original, and are drawn by the processor.
- **Status:** 0.1.0, an early version. See [what is not tested yet](#not-tested-yet).

## The team

![Four animals and six superheroes, with the break each one comes for](docs/images/characters.png)

Choose the animals, the superheroes, or both. All ten are original characters.

## What it does

- **Four breaks:** eyes, walk, water and stretch. Every time can be changed, and each break can be switched off.
- **Polite:** it waits for a pause in your typing, stays quiet in calls and presentations, and never takes the keyboard from your work.
- **Private:** no keyboard or mouse hooks, no network code. It never reads what you type, your screen or your apps' names. Your diary stays on your computer, and you can export or delete it.
- **Light:** one .exe, no installation, no administrator rights, no graphics card needed.

| Home | Settings |
|---|---|
| ![Home](docs/images/home.png) | ![Settings](docs/images/settings.png) |
| **My day** (example) | **Privacy** |
| ![My day](docs/images/my-day.png) | ![Privacy](docs/images/privacy.png) |

## Build it yourself

You need Windows and Rust with the `stable-x86_64-pc-windows-gnu` toolchain. In PowerShell, from the `app` folder:

    .\build.ps1

This makes `dist\Unbreakables.exe`. [More about the code, tests and signing](app/README.md).

| Folder | What is in it |
|---|---|
| [app](app/README.md) | the program |
| [docs](docs/user-guide.md) | the user guide and the page for IT |
| [story](story/README.md) | what the characters say, and the rules for new lines |
| [art](art) | the finished pictures of the characters |
| [tools](tools) | the drawing tool, and a check of what the .exe asks Windows for |

## Not tested yet

A low-end laptop, two screens, real calls and real screen readers. The app is not a medical product and makes no health claims.

## Licence

MIT, see [LICENSE](LICENSE). The libraries and the lettering have their own licences, listed in [app/assets/licences.txt](app/assets/licences.txt).
