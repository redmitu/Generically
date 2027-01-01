# Contributing

## Development setup

Install the stable Rust toolchain, then install Android Platform Tools so `fastboot` is available on `PATH`. Run the desktop application with `cargo run` and make a release build with `cargo build --release`.

## Changes

Keep device operations behind the `device` module and keep long-running commands off the UI thread. Flashing changes must preserve the bootloader-unlock and fastbootd checks. Do not add a device-specific command unless its partition behavior is documented.

Use `cargo fmt` before committing. Keep UI copy direct and state clearly when a device mode is detected but cannot be flashed.

## Commit messages

Use short imperative messages with a conventional prefix, for example:

- `feat(ui): add GSI image selection`
- `fix(fastboot): block flashing when unlock state is unknown`
- `docs: clarify Samsung Download Mode support`

## Pull requests

Describe the user-visible change, affected device modes, and manual steps needed to review it. Include screenshots for UI changes and state which OS builds were produced. Never claim device flashing is verified without testing on the relevant device and transport.
