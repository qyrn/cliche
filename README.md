<div align="center">

<img src="resources/icon.png" width="110" height="110" alt="cliché icon" />

# cliché

Screenshots and screen recordings for KDE Plasma on Wayland, with a history and local text recognition.

**English** | [Français](README.fr.md)

[![Download](https://img.shields.io/github/v/release/qyrn/cliche?label=download&color=f2c230&style=for-the-badge)](../../releases/latest)
[![KDE Plasma 6](https://img.shields.io/badge/KDE%20Plasma%206-Wayland-202326?style=for-the-badge)](../../releases/latest)

<br />

<img src="docs/en/hero.png" width="600" alt="cliché's selection screen: an area outlined in yellow, its size in pixels above it, and the Copy, Copy text, Record, Blur, Cancel bar right below" />

</div>

<br />

I was tired of struggling every time I wanted to copy the text out of an image on KDE. So I made cliché: press Print, pick an area, and the image lands in your clipboard. Press T instead, and you get the text from that area, read right on your machine.

## 📸 What's inside

Press `Print` and the screen freezes and dims right away. Drag to pick an area, its size in pixels shows up just above it. While you aim, a small loupe follows your cursor and magnifies the pixels around it, handy for landing exactly on the edge of a button.

<div align="center">
<img src="docs/en/loupe.png" width="460" alt="The loupe next to the cursor, magnifying the pixels of a letter, with the coordinates below" />
</div>

Once the area is drawn, you can move it, drag an edge or a corner, or nudge it pixel by pixel with the arrow keys. Enter copies the area and saves it to `Pictures/Screenshots`, then a small notification shows you a preview (click it to open the history). With no area picked, Enter takes the whole screen.

| In the selection screen                           | What it does                                  |
| ------------------------------------------------- | --------------------------------------------- |
| Drag                                              | Pick an area                                  |
| Click a window                                    | Take the whole window                         |
| Drag an edge, a corner or the inside              | Resize or move the area                       |
| Arrow keys                                        | Move the area by one pixel (10 with `Ctrl`)   |
| `Shift` + arrow keys                              | Grow or shrink the area                       |
| `Enter`, `Ctrl+C` or double-click inside the area | Copy and save                                 |
| `T`                                               | Copy the text in the area                     |
| `R`                                               | Record the area                               |
| `B`                                               | Blur personal details, then anything you want |
| `Esc` or right-click                              | Cancel                                        |

## 🪟 Capture a window in one click

Hover a window and it lights up, with its size on top. One click and it's selected, title bar included, no need to draw anything. Double-click it to copy it straight away.

<div align="center">
<img src="docs/en/window.png" width="600" alt="The selection screen with the Terminal window highlighted and its size, 560 × 340, right above it" />
</div>

It also works with the Plasma panel or a dialog box.

## 🌫️ Blur before copying

Press `B` (or Blur in the bar): cliché reads the area and blurs every email address, phone number, IBAN, card number and API key it finds there on its own. At the bottom of the screen, it tells you how many it hid.

<div align="center">
<img src="docs/en/blur.png" width="600" alt="The header of a recipe where Camille's email address and phone number are blurred into big pixels, with the Blur button lit" />
</div>

Did it miss one, or do you want to hide something else? Drag over it and it turns into big pixels too. `Ctrl+Z` removes the last blur, and pressing `B` again lets you adjust the area. If you press Enter while it's still looking, the copy waits for it to finish, so nothing leaves unblurred.

> [!NOTE]
> cliché only spots what Tesseract manages to read. On tiny or blurry text, take a quick look before sending.

## 🔤 Copy the text from an image

In the selection screen, press `T` instead of Enter: cliché reads the text in the area and copies it instead of the image. A notification shows you the start of what it understood, so you can tell right away if it's right. In that case the image isn't saved, only the text goes to the clipboard.

Reading is done locally by [Tesseract](https://github.com/tesseract-ocr/tesseract), in your system language and in English. cliché enlarges small areas before reading them, so even the text of a menu or a caption comes out well.

## 🎬 Record an area

In the selection screen, press `R` (or Record): the area you picked gets recorded, cursor included. A red frame surrounds it and a small pill right next to it shows the timer. Both stay outside the area, so they don't end up in the video. With no area picked, the whole screen is recorded.

To stop, press `Print` again or click cliché's icon, which turns red while recording. The video is copied as a file, so you can paste it straight into Discord or a folder, and it's also saved as an MP4 in `Videos/Screencasts`.

Your computer's sound is recorded too, as you hear it in your headset or speakers. Even if your sound goes through virtual outputs like Sonar or an equalizer, cliché follows it to the real output, so the game, Discord and everything else end up in the video.

> [!NOTE]
> The microphone isn't recorded, and blurring only works on screenshots, not on videos.

## 🗂️ The history

The history sorts all your captures by day: today, yesterday, then the date. Click an image to copy it again, double-click to open it in your image viewer, or drag it straight into another app. Under each capture you also get Text to copy what it says, Open, and Delete, which sends it to the trash.

<div align="center">
<img src="docs/en/history.png" width="600" alt="The History window, with the search field at the top and today's captures in a grid" />
</div>

The best part is the search. cliché reads the text of your captures in the background, so you type a word in the field at the top and it only shows the ones that contain it. No need for accents or capitals: “vanille” finds “Vanillé”.

<div align="center">
<img src="docs/en/search.png" width="600" alt="The history filtered on the word vanille, with 3 captures out of 8 shown" />
</div>

To open it, click cliché's icon in the system tray, or the notification right after a capture. Right-clicking the icon also lets you start a capture, open your captures or your videos, or stop it from starting at login. On the keyboard, `Ctrl+F` jumps to the search, `T` reads the text of the selected capture and `Delete` moves it to the trash.

## 📥 Installation

1. Download `cliche-x.x.x-1-x86_64.pkg.tar.zst` from the [releases page](../../releases/latest).
2. Install it with `sudo pacman -U cliche-x.x.x-1-x86_64.pkg.tar.zst`. pacman pulls in `wl-clipboard`, Tesseract with English and GStreamer for videos on its own.
3. Launch cliché from the menu: it settles in the system tray, takes barely 5 MB of RAM while you're not using it, and will start by itself every time you log in. Press `Print` to try it.

> [!NOTE]
> By default, Spectacle (KDE's screenshot tool) keeps the Print key for itself, and cliché tells you it's taken. Go to System Settings → Keyboard → Shortcuts, remove Print from Spectacle, then give it to cliché.

The interface is in English or French, depending on your system language. To read text in another language, install its Tesseract pack (`tesseract-data-deu` for German, `tesseract-data-jpn` for Japanese…). If the one for your system language is missing, cliché tells you the first time it reads text.

The package is made for Arch and its derivatives, like CachyOS or EndeavourOS. On another distribution, cliché installs from source with `sh scripts/install-linux.sh` (everything is explained in the hacking section, at the very bottom).

## 🔄 Updates

No automatic updates for now. When a new version comes out, download the new package and install it the same way, it replaces the old one. Your captures and videos don't move, they stay in `Pictures/Screenshots` and `Videos/Screencasts`.

## 🔒 What about your data?

Nothing leaves your machine. The screen image goes straight from KWin to cliché without a temporary file, videos are encoded on your machine with GStreamer, text reading runs locally with Tesseract, and cliché talks to no server at all. For the window click, it only asks KWin where the open windows are, not their title or their content.

Your captures are plain PNG files in `Pictures/Screenshots`, named after the date and time (`2026-11-04_14-32-10.png`). You can move, rename or delete them like any other file, the history keeps up on its own. Videos are MP4 files named the same way, in `Videos/Screencasts`.

For the search, cliché keeps the text it read from your captures in `~/.config/cliche/text-index.json`. You can delete it whenever you want, it will read your captures again the next time you open the history. Same for the history thumbnails in `~/.cache/cliche/thumbnails`: it remakes any that are missing.

## 🤔 Troubleshooting

<details>
<summary><b>“Capture failed”</b></summary>
<br />
cliché asks KWin, Plasma's window manager, for the screen image, and this message means it didn't answer. Check that you're in a Plasma 6 session on Wayland, then restart cliché. The error details are written in the notification, under the title.
</details>

<details>
<summary><b>“Tesseract is missing languages”</b></summary>
<br />
The notification says which packages to install, like <code>tesseract-data-deu</code> for German. Install them and read the text again, no need to restart cliché.
</details>

<details>
<summary><b>“/usr/bin/cliche exists in filesystem”</b></summary>
<br />
Version 0.6.0 and older left a shortcut there that pacman doesn't know about, so it refuses to overwrite it when you move to 0.7.0. Run the install again and tell it that it can replace it: <code>sudo pacman -U --overwrite /usr/bin/cliche cliche-x.x.x-1-x86_64.pkg.tar.zst</code>. It only happens once.
</details>

<details>
<summary><b>“Recording failed”</b></summary>
<br />
Most of the time a piece of GStreamer is missing, and the notification tells you which package to install (<code>gst-plugins-ugly</code> for encoding the image, <code>gst-libav</code> for the sound, <code>gst-plugin-pipewire</code> to get the image). Otherwise, the error details are written under the title.
</details>

<details>
<summary><b>The search can't find a capture</b></summary>
<br />
cliché reads your captures one by one in the background. As long as the counter at the top of the history says “N left to read”, some haven't been read yet. If the text is blurry or very small, Tesseract may have misread it: the search only finds what it understood.
</details>

<details>
<summary><b>“No text found”</b></summary>
<br />
Tesseract didn't recognize anything in the area. Take a bit more room around the text, and if it's blurry, zoom in on the page before capturing.
</details>

<details>
<summary><b>The icon disappeared from the system tray</b></summary>
<br />
It's probably hiding behind the small arrow in the system tray. Right-click the arrow, open the system tray settings and set cliché to “Always shown”.
</details>

<details>
<summary><b>I want to uninstall cliché</b></summary>
<br />
First turn off starting at login from the icon's right-click menu, then quit cliché. With the package, run <code>sudo pacman -R cliche</code>. From source, delete <code>~/.local/bin/cliche*</code>, <code>~/.local/share/cliche</code> and <code>~/.local/share/applications/cliche.desktop</code>. Your captures stay in <code>Pictures/Screenshots</code> and your videos in <code>Videos/Screencasts</code>.
</details>

---

<details>
<summary>🛠️ <b>Hacking on the code</b></summary>

<br />

Rust, GTK4 and gtk4-layer-shell, plus three small C programs to talk to KWin. Rust 1.88+ (2024 edition).

### Requirements

- KDE Plasma 6 on Wayland
- `rust`, `gtk4` and `gtk4-layer-shell` to build the app
- `gcc`, `pkgconf`, `libsystemd`, `wayland` and `wayland-scanner` to build the C helpers
- `gstreamer`, `gst-plugins-base`, `gst-plugins-good`, `gst-plugins-ugly`, `gst-plugin-pipewire`, `gst-libav` and `pipewire-pulse` to record
- `wl-clipboard` and `tesseract` (with `tesseract-data-eng`) in the PATH

### Commands

```bash
sh scripts/build-native.sh     # builds the C helpers into resources/bin
cargo build --release          # builds cliche, cliche-overlay, cliche-history and cliche-indicator
CLICHE_RESOURCES=$PWD/resources target/release/cliche --hidden   # runs the dev build (quit cliché first)
cargo test
cargo clippy --all-targets
cargo fmt
sh scripts/package.sh          # builds the dist/cliche-x.x.x-1-x86_64.pkg.tar.zst package
sh scripts/install-linux.sh    # builds and installs into ~/.local, with the menu entry
```

To add an interface language: add a constant next to `FRENCH` and `ENGLISH` in `crates/cliche-shared/src/texts.rs`, translate every text, and wire it into `texts()`. The compiler refuses a translation that misses a text.

To publish a version: bump `version` in `Cargo.toml` and `pkgver` in `packaging/PKGBUILD`, run `sh scripts/package.sh`, then attach the package from `dist/` to a GitHub release.

### How it works

`cliche` is a small daemon that stays in the system tray. It registers the Print key with `kglobalaccel` (that's why it shows up in KDE's settings) and holds the `io.github.qyrn.Cliche` name on D-Bus. The windows are separate programs, started only when needed, so almost nothing sits in memory while you're not capturing.

When you press Print, the daemon starts `cliche-overlay`. `native/kwin-grab.c` asks KWin for the screen image over D-Bus (`org.kde.KWin.ScreenShot2`) and writes it as raw pixels to its output, without going through a file. At the same time, `native/kwin-windows.c` loads a small KWin script that sends back where the visible windows are, which is what makes the window click work. The overlay shows up on top of everything with gtk4-layer-shell, does its job, then quits.

To record, the overlay hands the area to the daemon over D-Bus. `native/kwin-record.c` asks KWin for a PipeWire stream of that exact area (`zkde_screencast_unstable_v1` protocol), then starts `gst-launch-1.0`, which encodes it to H.264 at 60 frames per second in an MP4, with AAC sound. The daemon reads the PipeWire graph (`pw-dump`) to find the real output behind the default one, and that's the one that gets recorded. A `SIGINT` stops the recording cleanly and finishes the file.

The icons are drawn in `resources/source/icon.svg`, `tray.svg` and `tray-recording.svg`. If you change them, `sh scripts/render-icons.sh` redraws the PNGs (it needs `rsvg-convert`).

| Folder                    | Role                                                                           |
| ------------------------- | ------------------------------------------------------------------------------ |
| `crates/cliched`          | the `cliche` daemon: system tray, Print key, notifications, videos             |
| `crates/cliche-overlay`   | the selection screen, the loupe and the blur                                   |
| `crates/cliche-history`   | the History window, its thumbnails and its search                              |
| `crates/cliche-indicator` | the red frame and the timer during a recording                                 |
| `crates/cliche-shared`    | paths, translations, geometry, pixelation, Tesseract and clipboard             |
| `native`                  | `kwin-grab`, `kwin-windows` and `kwin-record`, the C helpers that talk to KWin |
| `packaging`               | the `PKGBUILD` and the package's menu entry                                    |
| `scripts`                 | helper build, package, install into `~/.local`, icons                          |
| `resources`               | icons, and the compiled helpers in `resources/bin` (generated, not tracked)    |

</details>

## 📄 License

[MIT](LICENSE)
