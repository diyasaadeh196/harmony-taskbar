# HARMONY TASKBAR — ARCHITECTURE MAP

> **Product:** Harmony Taskbar (*"One beautiful desktop. Everything in harmony."*)  
> **Foundation:** Native Windows 11 Rust shell built upon the 6-crate Smooth v0.7.0 architecture (`GPL-3.0-only`; `shapes`/`motion`/`compose` dual-licensed `MIT OR Apache-2.0`).

---

## 1. Six-Crate Workspace Architecture

| Crate | Path | License | Responsibility |
|---|---|---|---|
| `harmony-shapes` | `crates/shapes` | MIT / Apache-2.0 | Rectangles, layout geometry, official Harmony color tokens (`#35D8F5`..`#6734B8`), `Palette::harmony`, `Palette::contrast` |
| `harmony-motion` | `crates/motion` | MIT / Apache-2.0 | Spring physics, easing curves, reduced-motion accessibility compliance |
| `harmony-compose` | `crates/compose` | MIT / Apache-2.0 | Direct2D painter, DirectComposition layers, Windows `DesktopAcrylicBackdrop` glass with diagonal luminous rim, DirectWrite RTL text & tabular numerals, DWM window thumbnails |
| `harmony-core` | `crates/core` | GPL-3.0-only | Pure-Rust, unit-tested business logic (no Win32 dependency): `config`, `i18n` (40 catalogs + `tr_h`), `calendars`, `prayer`, `athkar`, `ramadan`, `qibla`, `tasks`, `stash`, `ics`, `quickadd`, `calc`, `qr`, `release`, `store` |
| `harmony-platform` | `crates/platform` | GPL-3.0-only | Native Windows 11 APIs: `taskbar` (hide/restore/work-area), `wins`, `audio`, `adhan`, `media`, `net`, `power`, `stats`, `gpu`, `notify`, `vault` (DPAPI), `ocr`, `clipboard`, `keys`, `tray`, `desks`, `util` (incl. `cpu_model`) |
| `harmony-shell` | `crates/shell` | GPL-3.0-only | Single-threaded event loop (`app.rs`), action dispatch (`acts.rs`), detached recovery supervisor (`guard.rs`), installer (`install.rs`), self-updater (`update.rs`), offscreen verifier (`render.rs`), and all native glass views (`views/*`) |

---

## 2. Independently Authored Harmony Modules

1. **Harmony Design System (`crates/shapes/src/color.rs`, `crates/compose/src/glass.rs`, `crates/shell/src/ui.rs`):**
   - Official 12 Harmony color tokens + `Palette::harmony(dark, strength, ramadan)`.
   - Diagonal cyan→purple glass rim highlight and gradient primary buttons/toggles/sliders (automatically disabled under Windows High-Contrast).
   - Embedded Harmony logo (`crates/shell/res/harmony.ico`, `harmony-logo-128.bgra`) drawn natively in Direct2D.
2. **Harmony Islamic Center:**
   - `crates/core/src/prayer.rs`: Offline solar astronomical prayer engine (8 methods, Shafi/Hanafi, high-latitude, offsets, weekly schedule, offline cache).
   - `crates/core/src/athkar.rs`: Verified 6-category Athkar database, daily resettable repeat counter, and persistent favorites.
   - `crates/core/src/ramadan.rs`: Hijri date math (±2 day offset), Islamic events, Iftar/Suhoor/Imsak/Eid countdowns, 604-page Quran tracker, daily Ramadan goals, and `IslamicData` persistence (`islamic.json`).
   - `crates/core/src/qibla.rs`: Great-circle Qibla bearing & Haversine distance to Makkah with explicit `QiblaSource` honesty (`CalculatedFromCoordinates` vs `DeviceSensorHeading`).
   - `crates/platform/src/adhan.rs`: Native `PlaySoundW` chime/custom-WAV Adhan playback + live Windows UTC offset helper.
   - `crates/shell/src/views/islamic.rs`: 4-tab Harmony Islamic Center glass flyout (`Prayer`, `Athkar`, `Ramadan`, `Qibla`) with Rub el Hizb geometric header motif and native Qibla compass dial.
   - `Island::Prayer` in `crates/shell/src/views/bar.rs` & `Page::Islamic` in `crates/shell/src/views/settings.rs` & Smart Pill prayer alert scheduler in `crates/shell/src/app.rs`.
3. **Migration & Independent Infrastructure:**
   - Non-destructive Smooth→Harmony migration (`migrate_from_legacy`) in `crates/shell/src/app.rs`.
   - Independent self-updater (`crates/core/src/release.rs`, `crates/shell/src/update.rs`) targeting `diyasaadeh196/harmony-taskbar` (overridable via `HARMONY_UPDATE_REPO`, always rejecting `fursonek/smooth`) with SHA-256 verification and automatic rollback.
   - Real CPU hardware model (`util::cpu_model`) in `crates/platform/src/util.rs` and `crates/shell/src/views/widgets.rs`.

---

## 3. Startup, Persistence & Recovery Flow

- **Data Directory:** `%LOCALAPPDATA%\Harmony` (or `%HARMONY_HOME%` in portable mode).
- **Files:** `config.toml`, `todos.json`, `events.json`, `stash.json` (DPAPI encrypted), `screen.json`, `habits.json`, `islamic.json`, `crash.txt` (local-only on panic).
- **Recovery Safety:** Detached watchdog (`--guard` → `--watch`) + Rust panic hook + `harmony --restore` + non-invasive `harmony --try` mode guarantee Windows taskbar restoration under every failure scenario.
