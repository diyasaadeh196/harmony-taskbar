# THIRD-PARTY NOTICES & ATTRIBUTION

Harmony Taskbar is licensed under the **GNU General Public License v3.0 (`GPL-3.0-only`)**. See [LICENSE](LICENSE) for the full license text.

---

## 1. Upstream Smooth Project Attribution

Harmony Taskbar builds upon the architecture, Windows shell integration, rendering engine, and core utilities of the open-source **Smooth** project (`https://github.com/fursonek/smooth`, v0.7.0):

- **Main workspace & shell (`crates/core`, `crates/platform`, `crates/shell`):**
  Copyright © Smooth contributors. Licensed under `GPL-3.0-only`.
- **Reusable graphics, geometry, and motion crates (`crates/motion`, `crates/shapes`, `crates/compose`):**
  Copyright © Smooth contributors. Dual-licensed under `MIT OR Apache-2.0` (see `crates/*/LICENSE-MIT` and `crates/*/LICENSE-APACHE`).

All original license files and notices are preserved verbatim.

---

## 2. Independently Authored Harmony Modules

The following modules and assets were independently authored for **Harmony Taskbar** (licensed under `GPL-3.0-only`, or `MIT OR Apache-2.0` where extending `harmony-shapes` / `harmony-compose`):

- **Harmony Visual Identity & Logo:** `harmony logo.png`, `crates/shell/res/harmony.ico`, `crates/shell/res/harmony-logo-128.bgra`, Harmony Design Tokens & `Palette::harmony` in `crates/shapes/src/color.rs`, diagonal glass rim in `crates/compose/src/glass.rs`.
- **Harmony Islamic Center Core:**
  - `crates/core/src/prayer.rs` — Offline solar astronomical prayer calculation engine.
  - `crates/core/src/athkar.rs` — Verified 6-category Athkar database & daily tracker.
  - `crates/core/src/ramadan.rs` — Hijri calendar converter, Islamic occasions, Ramadan countdowns, Quran reading & daily goals tracker.
  - `crates/core/src/qibla.rs` — Spherical great-circle Qibla bearing & distance calculator.
- **Harmony Platform & Shell Extensions:**
  - `crates/platform/src/adhan.rs` — Native Windows prayer alert chime / WAV Adhan playback & local timezone helper.
  - `crates/shell/src/views/islamic.rs` — Harmony Islamic Center glass UI (Prayer, Athkar, Ramadan, Qibla).
  - Smooth → Harmony non-destructive configuration migration in `crates/shell/src/app.rs`.
  - Real Windows CPU model readout in `crates/platform/src/util.rs` and `crates/shell/src/views/widgets.rs`.

---

## 3. Islamic Text Sources

All Arabic supplications and verses in `crates/core/src/athkar.rs` are drawn exclusively from verified classical Islamic primary sources:
- The Noble Quran (Surah al-Baqarah 2:255, Surah al-Ikhlas 112).
- *Sahih al-Bukhari* (Hadiths 4205, 5017, 6306, 6307, 6312, 6324, 6406).
- *Sahih Muslim* (Hadiths 408, 591, 597, 2692, 2704, 2709, 2723).
- *Sunan Abi Dawud* (Hadiths 5045, 5072, 5088), *Jami' at-Tirmidhi* (3388, 3401), and *Hisn al-Muslim*.

---

## 4. Direct Rust Crate Dependencies

All third-party Rust crates listed in `Cargo.toml` and `Cargo.lock` remain subject to their respective open-source licenses:
- `windows`, `windows-core`, `windows-collections`, `windows-future`, `windows-numerics` — MIT OR Apache-2.0 (Microsoft)
- `serde`, `serde_json` — MIT OR Apache-2.0
- `toml` — MIT OR Apache-2.0
- `winresource` — MIT
- `qrcode` — MIT OR Apache-2.0
