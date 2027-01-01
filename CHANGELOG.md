# CHANGELOG — HARMONY TASKBAR

## 1.0.0 — Harmony Taskbar Release

### Brand & Visual Design System
- Transformed upstream Smooth v0.7.0 codebase into the independently branded **Harmony Taskbar** (*"One beautiful desktop. Everything in harmony."*).
- Integrated the official interwoven-H Harmony logo across executable icon (`harmony.ico`), Start button, Welcome onboarding, and Settings → About (`harmony-logo-128.bgra`).
- Implemented the Harmony Design System tokens (`#35D8F5`, `#438BFA`, `#9254F5`, `#6734B8`, `#11131B`, `#171A26`, `#47D6A0`, `#FFCA70`, `#FF6C83`), `Palette::harmony(dark, strength, ramadan)`, diagonal frosted glass rim highlights, and cyan-to-purple gradients on primary controls while fully preserving Windows High-Contrast accessibility.
- Added non-destructive one-time Smooth (`%LOCALAPPDATA%\Smooth`) → Harmony (`%LOCALAPPDATA%\Harmony`) configuration migration.
- Decoupled upstream Smooth update/community infrastructure (`fursonek/smooth`, Discord announcements) and made update checks explicitly configurable via `HARMONY_UPDATE_REPO`.

### Harmony Islamic Center (Independently Authored)
- **Prayer Times (`harmony-core::prayer`):** Offline astronomical solar calculation engine supporting Fajr, Sunrise, Dhuhr, Asr, Maghrib, Isha, Imsak, and Last Third of Night across 8 recognized calculation methods, Shafi'i/Hanafi Asr, high-latitude adjustments, manual per-prayer offsets, 12 city presets + Weather location sync, daily and 7-day weekly timetables, and offline schedule caching.
- **Prayer Countdown Island & Alerts:** Added hideable/reorderable `Island::Prayer` taskbar countdown pill, Smart Pill prayer notifications (at prayer time + configurable lead-time), and native Windows prayer audio (`harmony-platform::adhan`: Silent / Chime / Custom `.wav` Adhan).
- **Interactive Athkar (`harmony-core::athkar`):** Verified authentic supplications across all 6 categories (Morning, Evening, After Prayer, Before Sleeping, Upon Waking, Daily General) with Arabic RTL layout, transliteration, English translation, verified Hadith/Quran references, tap-to-count progress, daily reset, and favorites.
- **Ramadan Center (`harmony-core::ramadan`):** Hijri calendar conversion with ±2 day adjustment, Islamic occasions, live Iftar / Suhoor / Imsak / Eid al-Fitr countdowns, 604-page / 30-Juz Quran reading tracker, daily Ramadan goals checklist, and toggleable Ramadan Golden Theme.
- **Qibla Compass (`harmony-core::qibla`):** Native Direct2D compass dial with spherical great-circle bearing and distance to Makkah, clearly distinguishing coordinate-calculated direction from hardware compass sensors.
- **Settings → Islamic Center (`Page::Islamic`):** Full UI controls for location, calculation method, Asr madhhab, high-latitude rules, timezone, Hijri offset, Adhan mode, preview sound, Ramadan theme, and Athkar reminders.

### System Center & Reliability
- Added real Windows processor model readout (`CentralProcessor\0\ProcessorNameString`) to the Processor system panel without fabricating unavailable sensor values.
- Preserved and verified detached taskbar recovery (`--guard`, `--watch`, `--restore`, `--try`) and full 40-language localization including Arabic RTL.
- Updated complete documentation suite (13 documents) and license/attribution notices (`GPL-3.0-only` + upstream Smooth attribution).
