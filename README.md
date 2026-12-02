<p align="center"><img src="src/img/logo.svg" width="96" alt="zest logo"></p>
<h1 align="center">zest</h1>
<p align="center">Minimal Windows app launcher. Win+F, autostart, Start Menu scan, last 5 searches.</p>
<p align="center">English | <a href="README.tr.md">Türkçe</a></p>

---

During my short time with Linux desktop environments, this was the feature I most wanted to have on Windows.

## Features

- Win+F opens zest instead of Feedback Hub.
- Square window, centered slightly above the middle of the screen.
- Hidden startup and Windows autostart.
- Background scan of Start Menu `.lnk` and `.url` shortcuts.
- Search by app name or Start Menu folder, with last 5 searches.
- No match still saves a non-empty query to history when Enter is pressed.
- JSON config for window size, colors, opacity, always-on-top, transparency, and background image.
- No Tauri and no webview.

## Requirements

- Windows 10 or Windows 11.
- Rust stable, only when building from source.

## Install

Download the latest release, register autostart, and start zest:

```powershell
irm https://raw.githubusercontent.com/akiciemir/zest/main/install.ps1 | iex
```

Or build from a clone:

```powershell
.\install.ps1 -FromSource
```

The script copies `zest.exe` to `%LOCALAPPDATA%\zest`, stops a running copy first, adds the autostart entry, disables the Windows Feedback Hub shortcut, and starts zest. Config, history and other data from the old `%USERPROFILE%\.zest` and `%LOCALAPPDATA%\zest` folders move to `%USERPROFILE%\.config\aea\.zest`. Options: `-InstallDir <path>`, `-Token <github token>` (or `GH_TOKEN`) for a private repository.

## Uninstall

```powershell
.\uninstall.ps1
```

Stops zest, removes the autostart entry, restores the Feedback Hub shortcut, and deletes `%LOCALAPPDATA%\zest` and `%USERPROFILE%\.config\aea\.zest`. Add `-KeepConfig` to keep `%USERPROFILE%\.config\aea\.zest`.

## Build and run

```powershell
cargo build --release
.\target\release\zest.exe
```

Started by hand, zest shows its window. Started with `--background` (as autostart does), it stays hidden. Only one zest runs at a time: starting it again, for example from Windows Search, shows the running one. Press Win+F to show or hide the search box. Press Enter to launch the selected app. Press Escape, or click outside the window, to hide the box.

## Win+F

Windows reserves Win+F for Feedback Hub. zest adds `F` to `DisabledHotkeys` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced`. Explorer reads this value only at sign-in, so the change takes effect after the next sign-in or an Explorer restart.

Until then, zest catches Win+F with a low-level keyboard hook. The hook blocks the `F` key only while Win is held, and keeps the Start menu closed when Win is released. When Win+F registers as a normal hotkey, the hook is not installed.

## Config

Config file:

```text
%USERPROFILE%\.config\aea\.zest\config.json
```

If the file is missing or invalid, zest uses defaults and does not crash.

```json
{
  "shortcut": "win+f",
  "close_keys": ["escape"],
  "close_on_focus_loss": true,
  "width": 480,
  "height": 480,
  "always_on_top": true,
  "transparent": false,
  "background_color": "#1f1f1f",
  "text_color": "#ffffff",
  "opacity": 0.95,
  "background_image": "C:\\Users\\A\\Pictures\\bg.png",
  "background_image_fit": "stretch"
}
```

`close_keys` lists the keys that hide the window, for example `["escape", "f12", "ctrl+w"]`. A key may be combined with `ctrl`, `alt`, or `shift`. Unknown entries are ignored; if none is valid, Escape is used. A plain letter in this list can no longer be typed into the search box. `close_on_focus_loss` hides the window when you click outside it or switch to another app; set it to `false` to keep it open. Restart zest after editing the config.

The window is always square. Its side is the larger of `width` and `height`, clamped to `240` through `1200`.

`shortcut` accepts `win+f`, `windows+f`, `super+f`, `meta+f`, or `cmd+f`. Invalid shortcuts fall back to `win+f`. Win+F stays active even when another shortcut is set. `background_image_fit` accepts `stretch`, `fit`, `fill`, or `center`. `opacity` is clamped to `0.0` through `1.0`. `background_color` and `text_color` accept `#rgb`, `#rrggbb`, or `#rrggbbaa`. `background_image` accepts a local PNG or JPG file; missing or invalid images are skipped.

## Data

```text
%USERPROFILE%\.config\aea\.zest\apps.json
%USERPROFILE%\.config\aea\.zest\history.json
%USERPROFILE%\.config\aea\.zest\zest.log
```

`apps.json` stores the scanned app index. `history.json` stores at most 5 recent searches. `zest.log` stores hotkey, hook, and shortcut policy errors when they occur.

## Autostart

zest registers itself under:

```text
HKCU\Software\Microsoft\Windows\CurrentVersion\Run
```

Value name: `zest`, command `"<path>\zest.exe" --background`. No administrator rights are required.

## Tests

```powershell
cargo test
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

GPL-3.0. See [LICENSE.md](LICENSE.md).

## Repository

https://github.com/akiciemir/zest
