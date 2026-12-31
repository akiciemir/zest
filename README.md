<a id="readme-top"></a>

[![Contributors][contributors-shield]][contributors-url]
[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![License][license-shield]][license-url]

<br />
<div align="center">
  <a href="https://github.com/akiciemir/zest">
    <img src="src/img/logo.svg" alt="Logo" width="80" height="80">
  </a>

  <h3 align="center">zest</h3>

  <p align="center">
    Minimal Windows app launcher. Win+F, autostart, Start Menu scan, last 5 opened apps.
    <br />
    <a href="#usage"><strong>Explore the docs »</strong></a>
    <br />
    <br />
    <a href="https://github.com/akiciemir/zest/releases/latest">Download</a>
    &middot;
    <a href="https://github.com/akiciemir/zest/issues/new?labels=bug">Report Bug</a>
    &middot;
    <a href="https://github.com/akiciemir/zest/issues/new?labels=enhancement">Request Feature</a>
    <br />
    English | <a href="README.tr.md">Türkçe</a>
  </p>
</div>

<details>
  <summary>Table of Contents</summary>
  <ol>
    <li><a href="#about-the-project">About The Project</a><ul><li><a href="#built-with">Built With</a></li></ul></li>
    <li><a href="#getting-started">Getting Started</a><ul><li><a href="#prerequisites">Prerequisites</a></li><li><a href="#installation">Installation</a></li></ul></li>
    <li><a href="#usage">Usage</a></li>
    <li><a href="#roadmap">Roadmap</a></li>
    <li><a href="#contributing">Contributing</a></li>
    <li><a href="#license">License</a></li>
    <li><a href="#contact">Contact</a></li>
    <li><a href="#acknowledgments">Acknowledgments</a></li>
  </ol>
</details>

<a id="about-the-project"></a>

## About The Project

During my short time with Linux desktop environments, this was the feature I most wanted to have on Windows.

### Features

- Win+F opens zest instead of Feedback Hub.
- Square window, centered slightly above the middle of the screen.
- Hidden startup and Windows autostart.
- Background scan of Start Menu `.lnk` and `.url` shortcuts, and of Microsoft Store apps.
- Search by the name Windows shows, the shortcut file name or the Start Menu folder. Turkish letters are optional: `calistir` finds `Çalıştır`.
- The last 5 opened apps are at the top of the list, newest first.
- Each app is shown with its icon.
- Native Windows controls: a few MB of memory, no GPU use.
- JSON config for window size, colors, opacity, always-on-top, transparency, and background image.
- No Tauri and no webview.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="built-with"></a>

### Built With

* [![Rust][Rust-badge]][Rust-url]

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="getting-started"></a>

## Getting Started

<a id="prerequisites"></a>

### Prerequisites

- Windows 10 or Windows 11.
- Rust stable, only when building from source.

<a id="installation"></a>

### Installation

Download the latest release, register autostart, and start zest:

```powershell
irm https://raw.githubusercontent.com/akiciemir/zest/main/install.ps1 | iex
```

Or build from a clone:

```powershell
.\install.ps1 -FromSource
```

The script copies `zest.exe` to `%LOCALAPPDATA%\zest`, stops a running copy first, adds the autostart entry, disables the Windows Feedback Hub shortcut, and starts zest. Config, history and other data from the old `%USERPROFILE%\.zest` and `%LOCALAPPDATA%\zest` folders move to `%USERPROFILE%\.config\aea\.zest`. Options: `-InstallDir <path>`, `-Token <github token>` (or `GH_TOKEN`) for a private repository.

#### Uninstall

```powershell
.\uninstall.ps1
```

Stops zest, removes the autostart entry, restores the Feedback Hub shortcut, and deletes `%LOCALAPPDATA%\zest` and `%USERPROFILE%\.config\aea\.zest`. Add `-KeepConfig` to keep `%USERPROFILE%\.config\aea\.zest`. If you installed with `-InstallDir`, pass the same folder; only `zest.exe` is deleted there, and the folder itself when it ends up empty.

#### Build and run

```powershell
cargo build --release
.\target\release\zest.exe
```

Started by hand, zest shows its window. Started with `--background` (as autostart does), it stays hidden. Only one zest runs at a time: starting it again, for example from Windows Search, shows the running one. Press Win+F to show or hide the search box. Select an app with the up and down arrow keys and press Enter, or click it, to open it. Press Escape, or click outside the window, to hide the box.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="usage"></a>

## Usage

### Win+F

Windows reserves Win+F for Feedback Hub. zest adds `F` to `DisabledHotkeys` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced`. Explorer reads this value only at sign-in, so the change takes effect after the next sign-in or an Explorer restart.

Until then, zest catches Win+F with a low-level keyboard hook. The hook blocks the `F` key only while Win is held, and keeps the Start menu closed when Win is released. When Win+F registers as a normal hotkey, the hook is not installed.

### Config

Config file:

```text
%USERPROFILE%\.config\aea\.zest\config.json
```

If the file is missing or invalid, zest uses defaults and does not crash. The reason an invalid file was ignored is written to `zest.log`.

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

`shortcut` accepts `win+f`, `windows+f`, `super+f`, `meta+f`, or `cmd+f`. A letter, digit, or other typing key needs Ctrl, Alt, or Win; without one it could no longer be typed in any program. Invalid shortcuts fall back to `win+f`. Win+F stays active even when another shortcut is set. `background_image_fit` accepts `stretch`, `fit`, `fill`, or `center`. `opacity` is clamped to `0.0` through `1.0`. `background_color` and `text_color` accept `#rgb`, `#rrggbb`, or `#rrggbbaa`. `background_image` accepts a local PNG or JPG file; missing or invalid images are skipped. With `transparent`, the empty parts of the window let clicks through to the window behind it.

### Data

```text
%USERPROFILE%\.config\aea\.zest\apps.json
%USERPROFILE%\.config\aea\.zest\icons.bin
%USERPROFILE%\.config\aea\.zest\history.json
%USERPROFILE%\.config\aea\.zest\zest.log
```

`apps.json` stores the scanned app index and `icons.bin` the icons, so both are there right after the start. They are loaded again when the app list changes, and once a week. `history.json` stores the paths of the last 5 opened apps. `zest.log` stores hotkey, hook, and shortcut policy errors when they occur.

### Autostart

zest registers itself under:

```text
HKCU\Software\Microsoft\Windows\CurrentVersion\Run
```

Value name: `zest`, command `"<path>\zest.exe" --background`. No administrator rights are required.

### Tests

```powershell
cargo test
```

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="roadmap"></a>

## Roadmap

- [x] Win+F hotkey with a keyboard hook fallback
- [x] Start Menu scan and recently opened apps
- [x] Config for size, colors, opacity and background image
- [ ] Icon embedded in the .exe

See the [open issues](https://github.com/akiciemir/zest/issues) for a full list of proposed features (and known issues).

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="contributing"></a>

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first, then:

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'feat: add AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

### Top contributors:

<a href="https://github.com/akiciemir/zest/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=akiciemir/zest" alt="contrib.rocks image" />
</a>

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="license"></a>

## License

Distributed under the GPL-3.0 License. See [`LICENSE.md`](LICENSE.md) for more information.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="contact"></a>

## Contact

Emir Akıcı - [akici.is-a.dev](https://akici.is-a.dev) - [@akiciemir](https://github.com/akiciemir)

Project Link: [https://github.com/akiciemir/zest](https://github.com/akiciemir/zest)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<a id="acknowledgments"></a>

## Acknowledgments

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Img Shields](https://shields.io)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

[contributors-shield]: https://img.shields.io/github/contributors/akiciemir/zest.svg?style=for-the-badge
[contributors-url]: https://github.com/akiciemir/zest/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/akiciemir/zest.svg?style=for-the-badge
[forks-url]: https://github.com/akiciemir/zest/network/members
[stars-shield]: https://img.shields.io/github/stars/akiciemir/zest.svg?style=for-the-badge
[stars-url]: https://github.com/akiciemir/zest/stargazers
[issues-shield]: https://img.shields.io/github/issues/akiciemir/zest.svg?style=for-the-badge
[issues-url]: https://github.com/akiciemir/zest/issues
[license-shield]: https://img.shields.io/github/license/akiciemir/zest.svg?style=for-the-badge
[license-url]: https://github.com/akiciemir/zest/blob/main/LICENSE.md
[Rust-badge]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[Rust-url]: https://www.rust-lang.org/
