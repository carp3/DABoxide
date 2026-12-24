<p align="center"><img src="packaging/icons/DABoxide-256.png" width="128" alt=""></p>

# DABoxide

Digital radio (DAB and DAB+) for your computer. All you need is an inexpensive RTL-SDR USB stick:
plug it in, press **Find stations**, and listen. No internet needed.

<p align="center"><img src="docs/macos.jpg" width="720" alt="DABoxide on a Mac, playing a station with its picture, title and artist"></p>

<p align="center">
  <img src="docs/windows.png" width="49%" alt="DABoxide on Windows">
  <img src="docs/linux.png" width="49%" alt="DABoxide on Linux">
</p>

## Download

Get the newest version from the [releases page](https://github.com/carp3/DABoxide/releases).

| System | File | Needs |
|---|---|---|
| Windows | `…-setup.exe` to install, or `…-portable.zip` to run from any folder | Windows 10 or 11, 64 bit |
| Mac | `.dmg` | macOS 12 or newer, Intel or Apple silicon |
| Linux | `.AppImage` | Ubuntu 24.04, Fedora 40, Debian 13 or newer, 64 bit Intel or AMD |

**The first start.**

- **Windows:** DABoxide is not signed with a paid certificate yet, so Windows warns you. Choose
  *More info*, then *Run anyway*.
- **Mac:** the app is signed and checked by Apple. macOS only asks if you want to open an app from
  the internet.
- **Linux:** allow the file to run as a program in its properties, or with `chmod +x`.

**The stick.** On Windows and Linux, DABoxide offers to set up access to the stick the first time.
Your system asks for permission.

## What it does

- Finds all stations in your area, in DAB and DAB+
- Shows the title and artist, pictures and station logos that are broadcast
- Keeps your favourite and recent stations at hand
- Shows how good the reception is, to find the best place for the antenna
- Works with your keyboard's media keys, and shows up in the media controls of your system
- Keeps playing in the background, with an icon in the menu bar (Mac) or taskbar (Windows)
- Has a web page, if you switch it on, to listen from other devices in your home
- Speaks 23 languages, from Azerbaijani to Ukrainian

Everything works offline. If you want, DABoxide looks up missing station logos with
[RadioDNS](https://radiodns.org), the directory of the broadcasters. This is off at first.

## Which sticks work

Sticks with an RTL2832U chip, which are sold as RTL-SDR or as DVB-T receivers. All their common
tuners are supported: R820T, R820T2, R828D, E4000, FC0012, FC0013 and FC2580. So far, only the
FC0012 has been tested with a real stick. If yours works, or does not,
[please tell us](https://github.com/carp3/DABoxide/issues).

The stick can also be somewhere else in your home:
[how to use a stick on a Raspberry Pi](docs/raspberry-pi.md) with several computers.

A stick needs an antenna for 174 to 240 MHz. Stand it upright near a window.

## Without a window

`daboxide-cli` is the same radio for the terminal. On a small computer without a screen, it can
serve the web page:

```
daboxide-cli scan
daboxide-cli play "Station name"
daboxide-cli serve --bind network
```

Set a password for the page with the variable `DABOXIDE_PASSWORD`, because otherwise everyone on your
network can control the radio.

It comes with every download. With the AppImage, add the command to its name:
`./DABoxide-….AppImage serve`.

## Help to translate

The translations were not written by native speakers of every language, so some will sound odd.
Corrections are very welcome, above all for Azerbaijani, Estonian, Luxembourgish, Maltese and
Slovenian. Each language is one file in [`crates/i18n/locales`](crates/i18n/locales). It can be
edited right here on GitHub.

## Build it yourself

You need [Rust](https://rustup.rs), which installs the right version by itself.

| System | Also needed | Command |
|---|---|---|
| Mac | Xcode's command line tools | `packaging/macos/bundle.sh` |
| Windows | Visual Studio's C++ build tools | `cargo build --release -p daboxide-windows -p daboxide-usb` |
| Linux | `libasound2-dev libudev-dev libgtk-4-dev libadwaita-1-dev` | `cargo build --release -p daboxide-linux -p daboxide-usb` |

No stick at hand? `cargo test` checks the whole radio with an artificial signal.

The interfaces are native: AppKit on the Mac, WinUI 3 on Windows, and GTK 4 with libadwaita on Linux.
They all share the radio itself, in [`crates/core`](crates/core), and the decoder, in
[`crates/dab`](crates/dab).

## Licence

DABoxide is by Pedram Azimaei and contributors, under the [Mozilla Public License 2.0](LICENSE).

The small program that talks to the USB stick, in [`crates/usb`](crates/usb), is GPL-2.0-or-later
because it builds on the work of the [librtlsdr](https://github.com/steve-m/librtlsdr) project.

The stations in the pictures above are made up.
