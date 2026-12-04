# rv64-emu-gui ROUNDLOG

One entry per step: what landed, what was verified (exact commands and
results), known limits.

**Verification limits (apply to every step):** the sandbox has NO
display and NO Wayland compositor, so the GUI cannot be run or
screenshotted here. Verification is `cargo build` / `cargo test` /
`cargo clippy` / `cargo fmt --check` plus headless smoke tests of the
emulator wiring behind the UI. Joel's on-box run is the real visual
verification.

**Push note (applies to every step):** pushes go to
`infektedpc/rv64-emu-gui` via the GitHub snapshot-push route
(UTF-8 files only). `assets/hello.elf` is a binary and is NEVER in a
push manifest; it is regenerable from
`riscv-emulator-android/sample/hello/hello.elf`. `target/` is never
pushed.

## Step 1 — Skeleton (2026-12-04)

- Package `rv64-emu-gui` 0.1.0, edition 2021, own `[workspace]`.
- `src/main.rs`: `cosmic::app::run::<App>` with client decorations.
- `src/app.rs`: libcosmic `Application` shell — `APP_ID`
  `org.rv64emu.Rv64EmuGui`, header title "RV64 Emulator", dark theme
  forced via `core.set_theme(Theme::dark())`, placeholder body.
- `libcosmic` pinned exactly like Pluto
  (`rev ecc5fe4164e1c9024b932382d24ea41f24147e75`,
  `default-features = false`, features `wgpu`, `tokio`, `wayland`)
  — **no `"x11"`** (Wayland only, per Joel).
- Path deps on the sibling workspace: `rv-core`, `rv-devices`,
  `rv-linux-user` from `../rv64-emu/<crate>`.
- `assets/hello.elf` copied in from
  `riscv-emulator-android/sample/hello/hello.elf`
  (sha256 `c6aa5f0d304c3a661df10028b4006b4dc4cbadcffede2ab945a7078aa671082f`)
  for later steps; excluded from pushes (binary).
- `README.md` written.

Verification:
- `cargo build --offline` — OK (Finished dev profile in 50.18s).
  **Offline path worked**, but only after seeding `Cargo.lock` from
  Pluto's lock: a fresh offline resolve failed because every cached
  `pin-project-lite` (0.2.13/0.2.17/0.2.18) is yanked in the index,
  and tokio 1.54.1 requires `^0.2.11`. Pluto's lock pins 0.2.18, so
  the seeded lock resolves offline. No online fallback was needed.
  libcosmic itself compiled fine in the sandbox (Wayland dev libs,
  xkbcommon, udev, fontconfig, freetype all present).
- `cargo clippy --offline --all-targets` — no errors, 1 warning only
  (dead-code `Message::None` placeholder, replaced in step 2).
- `cargo fmt --check` — clean (after one `cargo fmt` import-order fix).
- `cargo test --offline` — 0 tests, ok.
- Two API fixes vs the plan, both from reading the pinned sources:
  `Core::set_theme` does not exist — theme is applied with
  `cosmic::command::set_theme(cosmic::Theme::dark())` returned from
  `init` (as Pluto does in `apply_theme_pref`); `widget::column()`
  takes its children as an argument in this iced rev.
- GUI NOT run: no display / Wayland compositor in the sandbox.
  Joel's on-box run is the real visual verification.

Push: (recorded after the push attempt)
