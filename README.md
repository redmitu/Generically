# Generically

Generically is a Rust desktop assistant for installing Generic System Images (GSIs) on Android devices with Project Treble support. The interface uses a Material You-inspired dark palette. Windows and Linux AppImage packaging are provided.

## Current scope

- Detects devices in bootloader fastboot and fastbootd with Android Platform Tools.
- Reads the bootloader unlock state and only enables flashing when the device reports unlocked.
- Requires fastbootd, a selected `system.img`, and an explicit data-loss acknowledgement before flashing.
- Installs the image to `system` and keeps command output visible in the app.
- Samsung Download Mode is not a fastboot transport. Generically can check whether Heimdall is available, but does not yet detect or flash Samsung devices in Download Mode. Samsung models that expose fastboot can use the normal fastboot flow.

Flashing can erase data or leave a device unable to boot. Back up data and verify that an image matches the exact device family before proceeding. Generically does not unlock bootloaders.

## Development

Install a current Rust toolchain and Android Platform Tools. From the repository root:

```sh
cargo run
cargo build --release
```

Connect the phone in fastbootd and ensure `fastboot` is available on `PATH`. The app requires an explicit unlock-state response from the device; if a device does not expose that variable, flashing remains disabled.

## Packaging

Build a Windows executable with `cargo build --release` on Windows. To create a Linux AppImage, install `appimagetool` and run `packaging/linux/build-appimage.sh` on Linux. AppImage USB access may require system udev rules for the phone.

## Project layout

- `src/` - desktop UI and device/flash command handling.
- `packaging/linux/` - AppImage metadata and build script.
- `telegram-intro-ru.txt` - Russian project introduction for Telegram.

