<p align="center">
  <img src="docs/banner.jpg" alt="Cheip OS for Lumia 735" width="100%">
</p>

<p align="center">
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/"><b>Install from your browser</b></a> ·
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/demo/">Live demo</a> ·
  <a href="https://github.com/cheipstudio-cmyk/cheip-os/releases/latest">Latest release</a> ·
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/#shop">Buy one ready to go</a>
</p>

---

**Cheip OS** is a light phone system for the **Nokia Lumia 735**, built on mainline Linux with its own interface written in Rust. It is made for 1 GB of RAM, installs on a microSD from a web page, and leaves Windows Phone on the phone.

<p align="center"><img src="docs/gallery.jpg" alt="Cheip OS screens" width="100%"></p>

## Install

Open **[cheipstudio-cmyk.github.io/cheip-os](https://cheipstudio-cmyk.github.io/cheip-os/)** in Chrome or Edge on a Windows PC and follow the steps. About 20 minutes the first time, 5 minutes for each update.

You need:

- a Lumia 735 (RM-1038), charged above 50%
- a microSD card of 8 GB or more
- a USB data cable
- for the one-time bootloader unlock with [WPInternals](https://github.com/ReneLergner/WPinternals): your phone's own FFU firmware, the emergency programmer for your model and a donor FFU (a Lumia 550 FFU works for the 735). All are on [LumiaDB](https://lumiadb.com/?model=RM-1038).

## Status

| Working | In progress | Next |
|---|---|---|
| GPU-drawn interface, 4 CPU cores | Wi-Fi | Sound and microphone |
| Screen, touch, keyboard, vibration | Accurate battery gauge | Calls, SMS, mobile data |
| Charging | Data kept across updates | Camera and flash |
| Home, settings, files, clock, calendar, notes, calculator | Over-the-air updates | GPS, Bluetooth |
| Dual boot with Windows Phone | Android apps | |

Only what has been tested on a real Lumia 735 is listed as working.

## Make it yours

<p align="center"><img src="docs/looks.jpg" alt="Wallpapers and icon styles" width="100%"></p>

Five wallpapers, Material You colors and four icon styles: themed, colorful, monochrome and outline.

## Under the hood

postmarketOS and mainline Linux · interface in Rust with [Slint](https://slint.dev) · Adreno 305 through freedreno · boot chain [BootShim](https://github.com/imbushuo/boot-shim) and [lk2nd](https://github.com/msm8916-mainline/lk2nd) · USB install with [fastboot.js](https://github.com/kdrag0n/fastboot.js).

Building and contributing: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## License

GPL-3.0-or-later. Made by [Cheip Studio](https://cheipstudio.org). Not affiliated with Microsoft or Nokia. Experimental software, use it at your own risk.
