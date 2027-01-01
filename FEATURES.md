# FEATURES — HARMONY TASKBAR

This inventory documents the verified, implemented capabilities of Harmony Taskbar (`0.7.0`) and clearly distinguishes hardware-dependent capabilities.

---

## 1. Harmony Taskbar & Shell
- **Positioning:** Bottom, Top, Left, and Right screen edges.
- **Bar Modes:** Floating glass islands, full-width glass strip (`always` or when maximized), auto-hide (`covered` or `always`), game/fullscreen step-aside mode, and multi-monitor per-screen visibility & island overrides.
- **Application Management:** Pinned apps, running app indicators (dots/lines), hover magnification, drag-and-drop reordering, grouped or per-window icons, live DWM window previews, hover window peek, middle-click actions, right-click jump lists & run-as-administrator, drag-and-drop files onto taskbar apps, virtual desktop switcher, and Show Desktop button.
- **Modular Smart Islands:** Clock & Status, **Prayer Times Countdown**, Smart Pill, Apps, CPU, Memory, GPU, Disk, Network, AI Limits, GitHub, Screen Time, Wallpaper, Tray Icons, Virtual Desktops, Show Desktop — every non-core island can be toggled, reordered, moved between Left / Middle / Right zones, and **resized by pressing and holding any island for 5 seconds** and dragging (snapping back to `Auto` near its natural width).

## 2. Harmony Islamic Center
- **Prayer Times (`harmony_core::prayer`):**
  - Offline astronomical solar computation (Fajr, Sunrise, Dhuhr, Asr, Maghrib, Isha, Imsak, Last Third of Night / Qiyam).
  - 8 calculation methods: Umm al-Qura (including 120-minute Ramadan Isha rule), Muslim World League, Egyptian General Authority, Jordan Awqaf, ISNA, Karachi, Dubai, Turkey Diyanet.
  - Shafi'i / Standard & Hanafi Asr jurisprudence.
  - High-latitude rules: Angle-based, Middle of Night, One-Seventh of Night, None.
  - Manual per-prayer minute corrections, 12 world city presets + automatic Weather town sync + custom coordinates, automatic Windows timezone/DST tracking, daily & 7-day weekly timetable views, and offline schedule caching.
  - Smart Pill prayer notifications (at prayer time and configurable lead-time: 0/5/10/15/30 min) with Chime, Silent, or custom local `.wav` Adhan playback (`harmony_platform::adhan`).
- **Interactive Athkar (`harmony_core::athkar`):**
  - All 6 daily categories: Morning, Evening, After Prayer, Before Sleeping, Upon Waking, Daily General.
  - Verified Quranic verses and authentic Hadith texts with source citations, Arabic RTL display, transliteration, English translation, interactive tap-to-count progress, daily auto-reset, and persistent favorites.
- **Ramadan Center (`harmony_core::ramadan`):**
  - Hijri calendar date with ±2 day adjustment and Islamic occasions.
  - Live Iftar, Suhoor/Imsak, and Eid al-Fitr countdowns derived from your configured prayer schedule.
  - 604-page / 30-Juz Quran reading tracker (`-1`, `+1`, `+5`, `+20` pages).
  - Interactive daily Ramadan goals checklist and toggleable Ramadan Golden Theme.
- **Qibla Direction (`harmony_core::qibla`):**
  - Exact spherical great-circle bearing and Haversine distance to the Kaaba in Makkah with a native Direct2D compass dial.
  - Explicitly distinguishes calculated location-based bearing (`True North = 0°`) from onboard hardware compass sensor readings (never fabricates sensor data).

## 3. Productivity Center
- **Calendar:** Day agenda, expandable month grid, dual calendar display (Gregorian/Miladi + Islamic/Hijri), local event creation & quick-add natural language parsing, external `.ics` calendar feeds, and upcoming event reminders.
- **Tasks & Notes:** Quick task creation, completion toggles, deletion, and persistent local JSON storage.
- **Encrypted Clipboard:** Text, image, and file history encrypted at rest with Windows DPAPI (`vault.rs`), search, pinning, secret/token skipping, retention expiration, image OCR text extraction, and QR code rendering.
- **Focus & Timers:** Focus sessions with optional auto-break, customizable quick countdown timers, stopwatch, snooze, and alarm ring option.

## 4. System Center & Quick Settings
- **Live Hardware Monitoring:** Real CPU load + history graph + uptime + real processor model string (`CentralProcessor\0`), Memory usage + top processes, GPU load/VRAM/adapter list/temperature (only when reported by hardware), Disk usage & activity, Network throughput graph & adapter selection, Battery level/charging/saver status.
- **Quick Settings:** Native Windows controls for Wi-Fi (connect/disconnect/password/forget), Bluetooth (paired devices & battery rings), Audio output & per-application volume mixer, Display brightness, Power mode & power plans, Night Light, Windows Dark Mode, Airplane mode, Mobile Hotspot, VPN, Microphone mute, Screen casting/projection, Color picker, Screenshot capture, and safe removable drive ejection.

## 5. Start, Search & Notifications
- **Harmony Start:** Pinned app grid with drag-and-drop folders, recent apps, full A–Z app list, Windows settings & file search, calculator, web search with configurable engines, and configurable global shortcuts (`Win`, `Win+S`, `Win+N`, `Win+V`, `Alt+Tab`).
- **Smart Pill:** Adapts dynamically to media playback (with lyrics & playback controls), prayer alerts, timers, login/2FA codes, screenshots, download completions, calendar reminders, and Windows notifications, respecting Do Not Disturb and screen-sharing quiet mode.

## 6. Personalization, Localization & Reliability
- **Localization:** 40 built-in language catalogs including English and full Right-to-Left Arabic (`ar`) with instant live language switching.
- **Accessibility:** Windows High-Contrast theme support, UI Automation (`uia.rs`) accessibility tree labels, keyboard navigation, interface scaling (`70%–150%`), and reduced-motion mode.
- **Recovery:** Detached watchdog (`--guard` / `--watch`), panic hook restoration, safe `--try` preview mode, and `harmony --restore`.
