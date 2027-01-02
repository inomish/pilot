<h1 align="center"> Pilot </h1>
<p align="center">App launcher similar to rofi. With everything you need built-in</p>


## Screenshots

![Screenshot](./assets/screenshots/screenshot.png)


## Installation

Easiest is to install with [Nix](https://lix.systems/install/) (recommended installer)

```bash
nix profile install github:inomish/pilot
```

Want to add more installation methods? Feel free to open a PR 

If none of these methods are viable you can always compile from source with the following tools
- [Git](https://git-scm.com/install/)
- [Rust](https://rust-lang.org/tools/install/)
- [Pkgconf](https://github.com/pkgconf/pkgconf) or [pkg-config](https://gitlab.freedesktop.org/pkg-config/pkg-config)
- [Gcc](https://github.com/gcc-mirror/gcc) or [Clang](https://releases.llvm.org/download.html)
- [Fontconfig](https://gitlab.freedesktop.org/fontconfig/fontconfig)
- [Libxkbcommon](https://github.com/xkbcommon/libxkbcommon)

Most of these should be installed with your distros package manager. Apart from rust which should be installed with rustup
```bash
cargo install --locked --git https://github.com/inomish/pilot
```
## Tech Stack

- GPUI
- Rust

## Roadmap

- Be more than an app launcher
- Bluetooth
- Wifi
- Time
- Managing music
- Manage volume
- Notifications
- More

