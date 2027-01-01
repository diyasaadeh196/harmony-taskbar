# CONTRIBUTING TO HARMONY TASKBAR

Thank you for your interest in contributing to **Harmony Taskbar**!

## Code Architecture
Harmony uses a 6-crate Rust workspace:
- `crates/shapes` (`harmony-shapes`) — Geometry, Harmony color tokens, and palettes (`MIT OR Apache-2.0`).
- `crates/motion` (`harmony-motion`) — Spring physics & reduced-motion curves (`MIT OR Apache-2.0`).
- `crates/compose` (`harmony-compose`) — Direct2D / DirectComposition glass rendering & DirectWrite typography (`MIT OR Apache-2.0`).
- `crates/core` (`harmony-core`) — Pure-Rust logic, config, i18n, Islamic Center engines (`prayer`, `athkar`, `ramadan`, `qibla`), unit-tested without Win32 (`GPL-3.0-only`).
- `crates/platform` (`harmony-platform`) — Native Win32 / WinRT integrations (`GPL-3.0-only`).
- `crates/shell` (`harmony-shell`) — Application loop, glass panels, views, recovery guard (`GPL-3.0-only`).

## Contribution Guidelines
1. **Keep logic pure and unit-tested:** Put new algorithms and state transitions in `harmony-core` with unit tests.
2. **Respect licensing:** Preserve GPL-3.0-only headers/notices for `core`, `platform`, `shell`, and MIT/Apache-2.0 for `shapes`, `motion`, `compose`, along with upstream Smooth attribution.
3. **Never break taskbar recovery:** Changes to startup, shutdown, `--guard`, `--watch`, `--restore`, or `--try` must preserve automatic Windows taskbar restoration.
4. **No fake data or telemetry:** Never fabricate hardware sensors/readings, never hardcode mock prayer times, never invent Islamic quotations, and never add telemetry.
5. **Run verification before submitting:**
   ```powershell
   cargo fmt --all --check
   cargo clippy --workspace --all-targets
   cargo test --workspace
   ```
6. **Verify UI changes visually:** Use `harmony.exe --render <view> out.png` (both English and Arabic `ar`) and confirm zero clipped/cut strings are reported.
