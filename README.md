# Keychorn

[Русский](README.ru.md) · Website: [English](https://kiryacherkasov90-netizen.github.io/keychron-c3-pro-per-key-rgb/), [Українська](https://kiryacherkasov90-netizen.github.io/keychron-c3-pro-per-key-rgb/uk/), [Español](https://kiryacherkasov90-netizen.github.io/keychron-c3-pro-per-key-rgb/es/), [Polski](https://kiryacherkasov90-netizen.github.io/keychron-c3-pro-per-key-rgb/pl/),
[Русский](https://kiryacherkasov90-netizen.github.io/keychron-c3-pro-per-key-rgb/ru/)

A small Windows tray app and QMK firmware for the **Keychron C3 Pro ANSI RGB** that let you give every key its own
colour. No browser, no installation. Unofficial, not affiliated with Keychron.

![The "Key colours" tab](docs/colors-en.png)

## What it does

| | Stock firmware | keychorn firmware |
|---|---|---|
| Effect, colour, brightness and speed from the tray and a window | yes | yes |
| Backup of the keyboard settings to a file | yes | yes |
| A separate colour for each of the 87 keys and 12 side LEDs | no | yes |
| A reaction to key presses on top of your colours | no | yes, from 0.4.0 |

- **Brush:** choose a colour once, then click the keys you want in it, or drag across several. A right click takes the
  colour of a key.
- **Selection:** select keys first, then choose their colour. Select by clicking, by dragging a
  frame, as an area with Shift, or one by one with Ctrl.
- **Key press:** a flash, a wave, a glow around the key, a run along the row, or heat. With heat, the more
  often you press a key, the hotter it gets, warming the keys around it. It goes from dark blue to red-hot, or through
  five colours of your own (from 0.6.0). For the others you set the colour (or a new one for
  each press), speed, range and fade. Click a key in the window to preview it. The keyboard plays it by itself, the app
  does not have to be running.
- **Colours:** save your own colours to the palette (up to 24) and use the picker (the I key) to take the colour of any
  key that is already painted.
- Layouts are saved under names on your computer. The current one is also stored in the keyboard itself.
- The window fits itself to your screen and can be resized with the mouse; everything in it scales along.
- Languages: English, Spanish, Polish, Ukrainian, Russian. The app starts in your Windows language; you can change it
  in the window or in the tray menu.
- The app cannot remap keys yet. You can use VIA for that.

## This model only

You need exactly the **C3 Pro ANSI RGB**: wired, 87 keys, coloured backlight.
The firmware is **not suitable** for the C3 Pro Red, 8K, ISO, JIS or any other model. To check yours, open Device
Manager: the keyboard must show `VID_3434&PID_0433`.

## Running it

Download `keychorn.exe` from
[Releases](https://github.com/kiryacherkasov90-netizen/keychron-c3-pro-per-key-rgb/releases) and run it.
Nothing needs to be installed. Tested on 64-bit Windows 10. The file is not digitally signed, so Windows may show
a warning. The checksum is in the release description.

To build it yourself you need [Rust](https://rustup.rs) (the MSVC variant):

```
cargo build --release
target\release\keychorn.exe
```

Close VIA and Keychron Launcher first: two programs talking to the keyboard at once get in each other's way.

## Firmware

You only need it for per-key colours. How to flash it and how to go back: [firmware/README.md](firmware/README.md).

**So far the firmware has been flashed on one keyboard only. You install it at your own risk**, and it may affect your
warranty. The commands and colours were checked by software; pressing every key by hand has not been done yet.
The chip's bootloader is in read-only memory, so after a failed write the keyboard can be flashed again.

## Licence

GPL-2.0-or-later, see [LICENSE](LICENSE). The firmware is based on [QMK](https://github.com/qmk/qmk_firmware).
