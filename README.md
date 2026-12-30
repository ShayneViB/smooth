<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The bar over three wallpapers: its glass takes their colours while the pill shows music, a message and the volume"></p>
<h1 align="center">Smooth</h1>
<p align="center">A shell for Windows 11: a floating bar of glass islands, and one pill that grows into whatever you need.</p>
<p align="center"><a href="#customizations-in-this-build">Custom build</a> · <a href="https://github.com/ShayneViB/smooth">This fork</a> · <a href="https://github.com/fursonek/smooth">Upstream</a> · <a href="CHANGELOG.md">Upstream changes</a></p>

![Upstream dark theme preview: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

Smooth takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account.

> **This is a custom build of Smooth.** It is based on upstream commit `bbcdaf1` (workspace version 0.6.1, from the
> 0.7.0 development cycle) and carries personal changes: weather, GitHub activity, Start search and T3 Code are removed;
> AI plan limits read local Orca usage history by default; plus a few fixes and a custom CI workflow. It does **not**
> include later upstream 0.7.0 features or the 0.7.1 fixes. See [Customizations in this build](#customizations-in-this-build).
>
> **State: 0.6.1 (custom), early.** It runs, and it is careful with your taskbar, but it is young, so expect
> rough edges. `smooth --try` starts it next to the normal taskbar and changes nothing.

The banner, preview images and `film` come from upstream and may show features this build removes.

## What it does

**The bar** has one island per thing: apps, date, memory, processor, disks, network, AI plan limits, screen time, wallpaper. Drag islands and apps to reorder them, within the middle of the bar or to one of its
ends, or put them all on one strip of glass from side to side. Icons grow under the pointer, windows show live previews
that can be dragged to where the window should go, a program that wants you turns amber. It appears on every screen, at
the bottom or at the top. It can hide by itself, always or only while a window reaches it: touch the edge of the screen
and it comes out from under the pointer, spreading to both sides.

Hover over a player on the bar to play, pause or skip tracks from its window preview. Smooth shows the controls the
player offers to Windows when it can match the app to a single media session. Turn off *Settings → Home panel → Music*
to hide these controls.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. Click it and it becomes the home panel:

- player with seeking, timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start** opens with the Windows key or Ctrl+Esc. It shows pinned apps, recent files and the app list.
There is no search field in Start: <kbd>Win</kbd>+<kbd>S</kbd> and <kbd>Win</kbd>+<kbd>Q</kbd> are left to Windows and other launchers.
Right-click an app to pin it, run it as administrator, show its location or uninstall it.

**Alt+Tab** shows live windows. Type to filter, press a number to jump, Delete to close. The filter still understands
the wrong keyboard layout (for example Russian typed on an English layout) and ignores paths and addresses.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. Smooth reads local Orca usage history by default: `%APPDATA%\orca\orca-usage-readings.json` (format version 1).
It groups local series by provider, account and allowance family, keeps only a hashed local identifier for each account,
and ignores WorkBuddy and Magpie series. Native Codex session scanning is skipped while Orca has a valid Codex reading.
The Claude app, Claude Code, Codex and [custom sources](#limits-from-anywhere) remain available. Orca samples older than
30 minutes are marked in the panel and excluded from forecasts and alerts, and a window disappears at its reset or after
a full window without a new reading.

**Quick settings** hold Wi-Fi, Bluetooth with the batteries of your devices, sound output, a volume for every app, brightness
(external monitors too), power mode, colour picker, night light, and the icons other programs keep in the notification area.
The tiles can be chosen and put in order under *Settings → Quick settings*, where more of them wait: dark mode, airplane mode,
hotspot, VPN, battery saver and muting the microphones.

**The language of the keyboard** stands next to them as soon as you have more than one: a click opens the list, the wheel
goes to the next. The clock can have seconds and other dates, the batteries of your Bluetooth devices can be small rings, and what
you do not need can be hidden, all under *Settings → Islands*.

![Upstream light theme preview](docs/images/light.jpg)

Colours follow the wallpaper. There is a dark and a light theme, keyboard control everywhere, names and values for screen readers,
and no movement when Windows is told to show no animations.

**Languages:** English, Čeština, Deutsch, Español, Français, Italiano, Magyar, Polski, Português, Tiếng Việt, Türkçe, Русский, 日本語,
简体中文, 繁體中文 and 한국어. Smooth follows the display language of Windows, or the one you choose under *Settings → General*. A better word
or another language is [a small change](CONTRIBUTING.md#languages).

| Keys | |
|---|---|
| <kbd>Win</kbd> or <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifications in the home panel |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | volume of each app, and where the sound goes |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in quick settings. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window by default. Turn on *Settings → Apps and windows → Middle-click to close an app* to close all its windows instead |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| drag a file onto an app and wait | its window comes forward, or its windows to choose from |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |
| <kbd>Shift</kbd>+*Restart* | restart into the recovery options of Windows |

Each of these can be handed back to Windows in the settings.

Turn on *Settings → Bar → Floating panels* to open Start, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen. With several monitors, *Settings for* at the top of the pages *Bar*
and *Islands* chooses one of them: whether it has a bar, when that hides, and which islands are left out there.

Turn on *Settings → Islands → Show desktop* for a button in the corner that works like <kbd>Win</kbd>+<kbd>D</kbd>.
Click it to show the desktop and click again to bring your windows back. Drag it along the bar to move it.

If an open window is missing from the bar and Alt+Tab, look under *Settings → Bar → Always show*. Apps that ask to be left out are listed
there, and so are overlays that let clicks through. Switch one on to see its windows.

To keep a notification-area icon on the bar, open quick settings and choose *Pin icons* beside *In the background*.
You can also use *Settings → Islands → Tray icons*. Pinned icons appear together while their apps are running.
Drag the group to move it. When space runs out, select the count to see the rest in quick settings.

If a message shows twice, as a banner of Windows and in the pill, choose one of them under *Settings → Notifications*. To keep the pill,
click *Open settings* beside *Windows shows its own banners too* and turn off the banners of that app, but leave its notifications in the
notification center on: Smooth reads them there. To keep the banner, turn off *Show in the pill*.

## Customizations in this build

This fork keeps the rest of Smooth as it is upstream (based on `bbcdaf1`) and changes the following. Later upstream
0.7.0 features and the 0.7.1 fixes are not part of it.

### Removed

- **Weather.** No Open-Meteo town search or forecast, no weather panel or status symbol, no `[weather]` settings, and no
  `weather` entry in `status.hidden`.
- **GitHub activity.** No GitHub activity island or panel, no GitHub user name setting. The former *Weather and accounts*
  settings page is now *Calendar subscriptions* and only manages `.ics` calendars.
- **Start search.** Start no longer has a search field or results. Calculator, file search, web search engines and
  shortcuts (`yt`, `gh`, …), the Windows settings/tools index, and search habits are gone. Start still shows pinned apps,
  recent files and the optional app list, with the app context menu. <kbd>Win</kbd>+<kbd>S</kbd>
  and <kbd>Win</kbd>+<kbd>Q</kbd> are passed through to Windows. In *Settings*, the *Start and search* page is now *Start*
  and only has *Show recent files* and *Show all apps*. Clipboard search, the settings filter and Alt+Tab filtering remain;
  wrong-keyboard-layout matching stays available there, decoupled from the removed web launcher.
- **T3 Code.** T3 usage reading and T3 agent notifications (in the pill, under *Notifications*) are removed.

### Orca usage history

- AI plan limits read local Orca usage by default (`[ai] orca = true`; the *AI limits* settings page shows **Orca (local)**).
- Source file: `%APPDATA%\orca\orca-usage-readings.json`, format version 1, at most 2 MiB, at most 128 series of at most
  400 points each.
- Only `local|provider|account|bucket` series are used; WorkBuddy and Magpie are skipped. Windows are grouped by provider,
  account and allowance family; only a hashed local account identifier is kept for seat and alert preferences.
- A window expires at its reset time or after one full window without a newer reading; expired windows are not shown.
  Readings older than 30 minutes are marked as stale in the panel and excluded from forecasts and alerts.
- Native Codex session scanning is skipped while Orca supplies a valid Codex plan. The Claude app, Claude Code and custom
  files/addresses still work as before.
- *Settings → AI limits* lists sources under *Where the numbers come from* and shows the remaining accounts under *Placement*.

### Configuration loading and fixes

- Retired settings are dropped when reading `config.toml` instead of invalidating the file: `github` in `bar.order`,
  `bar.left`, `bar.right` and per-display `bar.screens.<name>.without`; `weather` in `status.hidden`; the `[weather]`
  section; `[feeds].github`; `[alerts].agents`; `[search].files`; and `[ai].t3`. Other values in the same section and
  per-display overrides (such as a display's `hide` setting) are preserved.
- Preview rendering (`--render bar`) only hides the Wallpaper island when no display has a desktop background, so
  per-screen wallpaper previews are not dropped when the global wallpaper state is empty.
- Alt+Tab's wrong-layout filter treats paths, addresses, dotted names and `:` as plain text rather than links after the
  web launcher was removed. Config cleanup iterates the locked TOML crate's mutable table API to stay compatible with the
  pinned dependency.

### Custom CI

- The workflow [`.github/workflows/custom-build.yml`](.github/workflows/custom-build.yml) runs on pushes to branches
  matching `ShayneViB/*` and on manual dispatch. It checks `cargo fmt`, `cargo clippy --workspace --all-targets --locked`
  and `cargo test --workspace --locked`, builds `smooth-shell` in release mode with `--locked`, verifies the `--version`
  output, renders Simplified Chinese preview screenshots, writes `SHA256SUMS.txt`, and uploads the artifact
  **`smooth-custom-windows-x64`** (`out/smooth.exe`, `out/SHA256SUMS.txt`, `out/screenshots/*.png`).

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Smooth again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smooth --restore`.

## Getting it

This fork does not publish its own installers or arm64 build. Get `smooth.exe` from a run of the
[`Smooth custom build`](https://github.com/ShayneViB/smooth/actions/workflows/custom-build.yml) workflow (artifact
`smooth-custom-windows-x64`), or build it locally. Only the x64 build is produced by the custom workflow.

To build locally, install [Rust](https://rustup.rs) with `rustfmt` and `clippy`, and the Visual Studio C++ build tools, then:

```
cargo build --release --locked -p smooth-shell
```

The program is then `target\release\smooth.exe`. It is one file:

```
smooth.exe --try        beside the Windows taskbar, no keys taken
smooth.exe              the real thing
smooth.exe --install    copies it to your programs, with a shortcut
```

The last one is also a button under *Settings → General* while Smooth is not installed.

The file is not signed, so Windows may warn about it the first time.

`--quit` ends it, and `--uninstall` (or *Installed apps* in Windows) removes it, with everything it added elsewhere. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\Smooth`; `config.toml` can be edited by hand, and a change counts as soon as the file is saved. They are only deleted if you say so.
*Settings → Privacy* writes the settings into a file for another PC, and reads them from one.

Needs Windows 11 on x64; the custom workflow does not build the upstream ARM64 version. So far it has run on one build of Windows, 26300.

**Updates:** the updater still points at upstream `fursonek/smooth`. If upstream publishes a newer version, accepting an
update would replace this custom build with the official upstream build. To stay on the custom build, switch off *Look for
new versions* under *Settings → About*. Upstream updates behave as before: the pill says when one is available, a click
shows what is new, and nothing is installed without that click.

## What it costs

Upstream release build measurements (the custom build differs only by the changes above), Ryzen 7 9800X3D, Radeon RX
7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | 4.2 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. One thing is on from the start, and can be switched off under *Settings → About*: a few times a
day Smooth asks GitHub whether there is a new upstream version (`fursonek/smooth`). GitHub sees what it sees of every visitor, an
address and the name of the program. Everything else talks to the network only once you switch it on:

| | |
|---|---|
| New versions | nothing about you or your computer, to [GitHub](https://github.com/fursonek/smooth/releases) |
| Calendars | the `.ics` addresses you add |
| AI plan limits | the `https://` addresses you add, if any |

Login codes are found by looking at notifications on your computer, stay there, and are never written to the disk unless you
pin one. The clipboard list, pictures included, is a folder on your computer and nothing else. It can be switched off, and
leaves out what password managers mark as private. AI plan limits come from local Orca usage history
(`%APPDATA%\orca\orca-usage-readings.json`), files the Claude app and Codex keep on your computer, and the status line of
Claude Code, which you can connect and disconnect in the settings; Smooth never signs in anywhere for them. Orca account
names are not kept — only a hashed local identifier for display preferences — and WorkBuddy/Magpie series are ignored. The
pictures of people in notifications come from the list of notifications Windows keeps, which is only read while the home
panel, the pill or login codes need it.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light has no public interface. Its tile switches it as long as Windows writes it down the way it does today, and
  otherwise opens the page Windows has for it. Casting has none either, so that tile always opens the page.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, and some games do the same. The Start
  menu of Windows may be seen there for a moment before the one of Smooth takes its place, and Alt+Tab is the one of Windows.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen.
- Custom-build specific: weather, GitHub activity, Start search/calculator/web shortcuts and T3 Code are intentionally
  absent; the base is `bbcdaf1` (0.6.1 development snapshot), so later upstream 0.7.0 features and 0.7.1 fixes are not
  included; only x64 is built by the custom workflow.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

Fork-specific pieces: [`crates/core/src/usage/orca.rs`](crates/core/src/usage/orca.rs) parses local Orca usage history,
[`crates/core/src/config.rs`](crates/core/src/config.rs) retires removed settings, and
[`.github/workflows/custom-build.yml`](.github/workflows/custom-build.yml) builds the custom artifact.

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0.

Smooth is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
Upstream project: [fursonek/smooth](https://github.com/fursonek/smooth). This fork is maintained independently.
