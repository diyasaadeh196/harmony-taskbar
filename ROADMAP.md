# ROADMAP — HARMONY TASKBAR

## Completed in v0.7.0 (Harmony Initial Transformation)
- Full Harmony identity, official interwoven-H logo (`harmony.ico` + Direct2D BGRA), and Harmony Design System tokens (`#35D8F5`, `#438BFA`, `#9254F5`, `#6734B8`).
- Decoupled upstream Smooth update/community infrastructure with configurable `HARMONY_UPDATE_REPO` and safe Smooth→Harmony config migration.
- Complete **Harmony Islamic Center**: offline astronomical Prayer Times (8 calculation methods, Shafi/Hanafi, high-latitude, offsets, daily + 7-day weekly schedules), Prayer Countdown taskbar island, Smart Pill prayer notifications + native Chime/Silent/Custom WAV Adhan audio, verified 6-category Athkar with Arabic RTL & tap-to-count progress, Ramadan Center (Iftar/Suhoor/Imsak/Eid countdowns, 604-page Quran tracker, daily goals, Ramadan Golden Theme), and native Qibla compass dial.
- Native System Center with real Windows processor model readout, CPU/RAM/GPU/Disk/Network monitoring, and native Quick Settings.
- Complete 6-crate workspace test suite (600+ automated tests) and 40-language localization including full Arabic RTL.

## Planned Future Milestones

### v0.8 — Hardware Sensors & Richer Media
- Live WinRT `Compass` sensor integration for laptops/tablets equipped with magnetometers (preserving clear fallback to coordinate-based Qibla bearing on desktop PCs without magnetometers).
- MP3/M4A Adhan playback via Windows Media Foundation in addition to native `.wav` `PlaySoundW`.
- Custom per-prayer minute offset editors directly inside Settings → Islamic Center UI (currently supported in `config.toml` `[islamic] offsets = [...]`).

### v0.9 — Distribution & Release Infrastructure
- Dedicated Harmony Taskbar GitHub Releases repository wired into `DEFAULT_REPO` with SHA-256 verification and GitHub build provenance attestations.
- Signed MSI / MSIX installer and WinGet manifest alongside portable `harmony.exe` and `harmony-arm64.exe` builds.
- ARM64 hardware verification on Windows 11 on ARM devices.

### v1.0 — Extended Localization & Productivity Polish
- Expanded dedicated Athkar & Islamic Center translations for Turkish, French, Indonesian, and Urdu alongside English and Arabic.
- Rich-text / categorized standalone Notes module inside Home panel.
- Recurring tasks and optional external CalDAV/Google Calendar OAuth sync (opt-in).
