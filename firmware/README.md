# keychorn firmware for the Keychron C3 Pro ANSI RGB

[Русский](README.ru.md)

Regular QMK with VIA and two added effects. No. 23 "My colours": each of the 99 LEDs has its own colour, stored in
the keyboard, and key presses can light up on top. No. 24 plays an animation made of frames; the app has no editor
for it yet. The 22 stock effects and their numbers are unchanged.

So far flashed on **one** keyboard only. Both firmwares, this one and the stock one, were verified by reading them back
from the chip. The commands and colours were checked by software; pressing every key by hand has not been done yet.
You install it at your own risk.

| File | What it is |
|---|---|
| `out/keychron_c3_pro_ansi_rgb_keychorn.bin` | ready-to-flash firmware |
| `SHA256SUMS` | its checksum |
| `keychorn/` | source of the keymap and the effect |
| `test/run.sh` | test of the command handler (needs the MSVC compiler) |
| `build.sh` | build script, writes nothing to the keyboard |

Only for the **C3 Pro ANSI RGB** (`3434:0433`). Not for the Red, 8K, ISO or JIS models.

## Flashing

You will need a mouse and the Windows on-screen keyboard: the keyboard does not type while it is being flashed.

1. **Back up the settings.** In the tray menu choose "Back up keyboard settings". Flashing resets your key bindings,
   macros and lighting. The app cannot restore this backup automatically yet, so save your bindings and macros in VIA
   as well.
2. **Get the stock file so you can go back.** Download
   [c3_pro_ansi_rgb_v1.0.1](https://cdn.shopify.com/s/files/1/0059/0630/1017/files/c3_pro_ansi_rgb_v1.0.1_2403081755.bin?v=1714115519)
   from the [Keychron page](https://www.keychron.com/pages/firmware-and-json-files-of-the-keychron-qmk-s-and-c-pro-series-keyboards).
   SHA-256: `844a05797a7a19fcd39fb7d5948e7b9e087d2db357e484b731e29f342936eab5`.
3. **Get the tools.** `dfu-util` is included in [qmk_flashutils](https://github.com/qmk/qmk_flashutils/releases);
   [Zadig](https://zadig.akeo.ie) installs the driver.
4. **Enter the bootloader.** Unplug the cable from the keyboard, hold Esc (top left), plug the cable back in and keep
   holding for 5 more seconds. The keyboard must be dark and must not type. Fallback: the RESET button under the space bar.
5. **Install the driver, once.** In Zadig: Options → List All Devices → **STM32 BOOTLOADER**, USB ID **0483 DF11**,
   WinUSB, Install Driver. If that entry is missing, the keyboard is not in the bootloader: install nothing and repeat
   step 4. Installing WinUSB on a mouse or any other device will stop it from working. No other STM32 board in DFU mode
   may be connected.
6. **Save what is on the chip now:**
   `dfu-util -d 0483:df11 -a 0 -s 0x08000000:262144 -U current.bin`
7. **Write the firmware:**
   `dfu-util -d 0483:df11 -a 0 -s 0x08000000:leave -D keychron_c3_pro_ansi_rgb_keychorn.bin`
8. The keyboard starts by itself. If it does not, unplug the cable and plug it in again without holding Esc.

After flashing, the Windows layer is active (the Mac/Windows switch works as before) and all "My colours" are white.

The tool does not write the last 16 bytes of the file to the chip: they are a DFU signature. Skip them when comparing.

## Going back

Steps 4 and 7, but with the stock file from step 2. The bootloader is in the chip's read-only memory, and normal
flashing does not touch it.

## Commands (VIA channel 0, 32-byte packets)

| Packet | Action |
|---|---|
| `08 00 01` | reply from byte 3: `'K' 'C'`, version, number of LEDs, effect number, features (bit 0: reactions and frames, bit 1: heat colours), animation effect number |
| `08 00 02 first count` | read colours, up to 9 at a time, RGB from byte 5 |
| `07 00 02 first count RGB…` | change colours without saving them |
| `08 00 03` | read the reaction, 8 bytes from byte 3 |
| `07 00 03 kind random R G B speed range fade` | change the reaction without saving it. Kinds: 0 off, 1 flash, 2 wave, 3 glow, 4 row, 5 heat |
| `08 00 07` | read the heat colours, 5 × RGB from byte 3, from cold to red-hot |
| `07 00 07 RGB×5` | change the heat colours without saving them |
| `09 00` | save the colours, the reaction and the heat colours to permanent memory |
| `08 00 04` | reply from byte 3: state (0 empty, 1 ready, 2 erasing), frames now, frames at most (2 bytes each) |
| `07 00 04 'E' 'R' 'A' 'S'` | erase the animation; the keyboard freezes for a second or two |
| `07 00 05 offset(4) length data` | write up to 24 bytes, a multiple of 4. Frames start at offset 16, 304 bytes each, see `frames.h` |
| `07 00 06 count(2) checksum(4)` | check the frames (FNV-1a) and switch the animation on |
| `07 00 10 'B' 'O' 'O' 'T'` | enter the bootloader |

A bad command comes back with `FF` as its first byte. LEDs 0–86 are under the keys, 87–92 on the left from top to bottom, 93–98 on the right from
bottom to top.

## Building

`build.sh` expects the tools in a `keychorn-tools` folder next to the project (not part of the repository).
Set `KEYCHORN_TOOLS` to use another folder:

- `qmk/`: qmk_firmware, commit `6edd6171afbf32db7149817868f47aadf6259ebe`, with submodules
- `gcc/`: qmk_toolchains, GCC 15.2.0, windowsX64
- `flash/`: qmk_flashutils 20260711, windowsX64
- `msysmake/`: `make-4.4.1-3` from MSYS2. The usual make for Windows does not work
- `uv/qmk/`: `uv venv --python 3.12 ../keychorn-tools/uv/qmk`, then the `qmk` package and `qmk/requirements.txt`.
  The path must contain the word `uv`: QMK uses it to recognise the environment

QMK is licensed under the GPL: if you pass the firmware on, include its source code.
