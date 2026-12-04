# rv64-emu-gui

A libcosmic GUI frontend for `rv64-emu`, the Rust RISC-V emulator for
Linux. Wayland only (no X11) — same libcosmic pin as Pluto, minus the
`"x11"` feature.

## Status

Step 1 (skeleton): the app shell opens a window titled "RV64 Emulator"
with a dark theme. Steps 2–5 (emulator thread, UART terminal, display,
registers + file loading) are tracked in `ROUNDLOG.md`.

## Build

```sh
cargo build
cargo test
cargo clippy
cargo fmt --check
```

The sandbox has no display and no Wayland compositor, so the GUI cannot
be run or screenshotted here. Verification in the sandbox is `cargo
build` / `cargo test` / `cargo clippy` / `cargo fmt --check` plus
headless smoke tests of the emulator wiring behind the UI. Joel's
on-box run is the real visual verification.

## Layout

- `src/main.rs` — entry point (`cosmic::app::run`).
- `src/app.rs` — the libcosmic `Application` (state, messages, view).
- `assets/hello.elf` — the demo hello ELF from the proven core's
  sample (`riscv-emulator-android/sample/hello/hello.elf`), copied in
  for local use and embedded with `include_bytes!`. It is a binary and
  is **not** pushed to GitHub by the snapshot-push route (UTF-8 only);
  regenerate it from the Android emulator's sample if missing.

## Emulator crates

Path dependencies on the sibling workspace `../rv64-emu/`:

- `rv-core` — CPU, decoder, CSR file, memory buses.
- `rv-devices` — system bus, UART, CLINT, PLIC, framebuffer,
  virtio-MMIO, `SystemEmulator`.
- `rv-linux-user` — user-mode ELF loader + syscall bridge,
  `UserEmulator`.
