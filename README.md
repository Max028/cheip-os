<p align="center">
  <img src="docs/banner.jpg" alt="Cheip OS" width="100%">
</p>

<p align="center">
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/"><b>Install from your browser</b></a> ·
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/demo/">Live demo</a> ·
  <a href="https://github.com/cheipstudio-cmyk/cheip-os/releases/latest">Latest release</a> ·
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/#shop">Buy one ready to go</a>
</p>

---

**Cheip OS** is a free, private and calm system that brings old phones and tablets back to life. No account, no ads, no trackers, no endless feeds: a light, stable system that runs smooth on 1 GB of RAM, installed from a web page in a few clicks. Think ChromeOS Flex, for your pocket.

<p align="center"><img src="docs/gallery.jpg" alt="Cheip OS screens" width="100%"></p>

## Devices

| Device | Status |
|---|---|
| Lumia 735 | **Available**, dual boot with Windows Phone |
| Lumia 830, 630 / 635 | Next, same Snapdragon 400 |
| Moto G 2013 / 2014 | Planned, same Snapdragon 400 |
| Lumia 730, 640, 640 XL | Planned |
| Lumia 950 / 950 XL | Later |
| More Android phones and tablets | Later, with a tablet interface |

## Install

Open **[cheipstudio-cmyk.github.io/cheip-os](https://cheipstudio-cmyk.github.io/cheip-os/)** in Chrome or Edge on a Windows PC and follow the steps. About 20 minutes the first time, 5 minutes for each update. Cheip OS runs from a microSD card and Windows Phone stays on the phone.

For the one-time bootloader unlock with [WPInternals](https://github.com/ReneLergner/WPinternals) you need your phone's own FFU firmware, the emergency programmer for your model and a donor FFU. For the Lumia 735: its own FFU plus a Lumia 550 donor, all on [LumiaDB](https://lumiadb.com/?model=RM-1038).

## Status

| Working | In progress | Next |
|---|---|---|
| GPU-drawn interface, 4 CPU cores | Wi-Fi | Sound and microphone |
| Screen, touch, keyboard, vibration | Accurate battery gauge | Calls, SMS, mobile data |
| Charging | Data kept across updates | Camera and flash |
| Home, settings, files, clock, calendar, notes, calculator | Over-the-air updates | GPS, Bluetooth |
| Dual boot with Windows Phone | Android apps | |

Tested on the Lumia 735. Only what works on real hardware is listed as working.

## Make it yours

<p align="center"><img src="docs/looks.jpg" alt="Wallpapers and icon styles" width="100%"></p>

Five wallpapers, Material You colors and four icon styles: themed, colorful, monochrome and outline.

## Goals

- **Simple:** plug in the cable, open a web page, follow the steps.
- **Wide support:** one system across as many older devices as possible.
- **Private:** no account, no ads, no trackers, nothing sent anywhere.
- **Calm:** a digital detox phone, only what you need.
- **Smooth and stable** on old hardware.
- **Free and open:** GPL, free forever.

## Under the hood

postmarketOS and mainline Linux · interface in Rust with [Slint](https://slint.dev) · Adreno 305 through freedreno · boot chain [BootShim](https://github.com/imbushuo/boot-shim) and [lk2nd](https://github.com/msm8916-mainline/lk2nd) · USB install with [fastboot.js](https://github.com/kdrag0n/fastboot.js).

Building and contributing: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## License

GPL-3.0-or-later. Made by [Cheip Studio](https://cheipstudio.org). Not affiliated with Microsoft or Nokia. Experimental software, use it at your own risk.
