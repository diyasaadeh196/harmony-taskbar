<div align="center">

<img src="docs/images/harmony-banner.gif" alt="Harmony Taskbar Animated Banner" width="640" />

# HARMONY TASKBAR

> **One beautiful desktop. Everything in harmony.**

[![Release v1.0.0](https://img.shields.io/badge/Download-Harmony_v1.0.0-35D8F5?style=for-the-badge&logo=windows11&logoColor=0b1220)](https://github.com/diyasaadeh196/harmony-taskbar/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Rust-Direct2D_%26_DirectComposition-9254F5?style=for-the-badge&logo=rust&logoColor=white)](HARMONY_ARCHITECTURE.md)
[![License: GPL v3](https://img.shields.io/badge/License-GPL--3.0-47D6A0?style=for-the-badge)](LICENSE)

</div>

Harmony Taskbar is a native, privacy-first Windows 11 desktop shell written in Rust with Direct2D and DirectComposition. It combines a floating frosted-glass taskbar, native Windows shell integration, an offline **Harmony Islamic Center**, productivity tools, real-time system monitoring, and full English & Arabic RTL localization.

---

## Screenshots

<div align="center">
  <img src="docs/images/harmony-showcase.png" alt="Harmony Taskbar Desktop Showcase" width="100%" />
  <br /><br />
  <img src="docs/images/harmony-bar.png" alt="Harmony Floating Glass Taskbar Islands" width="100%" />
  <p><em>Floating frosted-glass taskbar islands: AI agent monitor, CPU sparkline, RAM, Weather &amp; Hijri clock, 2FA Smart Pill, App Dock, and Disk gauge.</em></p>
</div>

| Quick Settings | DPAPI Clipboard Vault (OCR & QR) | Home & Productivity Panel |
| :---: | :---: | :---: |
| <img src="docs/images/harmony-quick.png" alt="Harmony Quick Settings" width="260" /> | <img src="docs/images/harmony-clips.png" alt="Harmony Clipboard Vault" width="320" /> | <img src="docs/images/harmony-home.png" alt="Harmony Home Panel" width="260" /> |

| Offline Islamic Center (English) | Offline Islamic Center (Arabic RTL) |
| :---: | :---: |
| <img src="docs/images/harmony-islamic.png" alt="Harmony Islamic Center English" width="360" /> | <img src="docs/images/harmony-islamic-ar.png" alt="Harmony Islamic Center Arabic RTL" width="360" /> |

---

## Highlights

- **Floating Glass Taskbar:** Top, bottom, left, or right edge; floating islands or full-width glass strip; compact & auto-hide modes; multi-monitor per-screen configuration; drag-and-drop app & island ordering; **press-and-hold any island for 5 seconds to resize its width** (snaps back to Auto near its natural width); live DWM window previews; hover magnification.
- **Harmony Design System:** Driven by the official interwoven-H Harmony logo — cyan (`#35D8F5`), blue (`#438BFA`), purple (`#9254F5`), and deep violet (`#6734B8`) gradients over adaptive frosted glass, with full Windows High-Contrast and reduced-motion accessibility support.
- **Harmony Islamic Center:**
  - **Prayer Times:** Offline astronomical solar calculations for Fajr, Sunrise, Dhuhr, Asr, Maghrib, Isha, Imsak, and Last Third of Night across 8 calculation methods (Umm al-Qura, MWL, Egyptian, Jordan, ISNA, Karachi, Dubai, Diyanet), Shafi'i/Hanafi Asr, high-latitude adjustments, manual offsets, 7-day weekly view, taskbar countdown island, and Smart Pill notifications with Chime / Silent / Custom WAV Adhan audio.
  - **Interactive Athkar:** Verified authentic Quranic and Sahih Hadith supplications across all 6 categories (Morning, Evening, After Prayer, Before Sleeping, Upon Waking, Daily General) with Arabic RTL typography, transliteration, English translation, authentic sources, tap-to-count progress, and favorites.
  - **Ramadan Center:** Live Hijri date with ±2 day adjustment, Iftar / Suhoor / Imsak / Eid al-Fitr countdowns calculated from your prayer schedule, 604-page / 30-Juz Quran reading tracker, daily Ramadan goals, and a toggleable Golden-Amethyst Ramadan theme.
  - **Qibla Compass:** Native Direct2D compass dial computing the exact spherical great-circle bearing and distance to the Kaaba, clearly indicating coordinate-based calculation vs hardware compass sensor readings.
- **Productivity Center:** Dual-calendar (Gregorian + Hijri/Islamic and 6 other calendars), tasks, quick-add events, DPAPI-encrypted clipboard history with image OCR & QR codes, focus timer, stopwatch, and countdown timers.
- **System Center & Quick Settings:** Live CPU (with real processor model), RAM, GPU (load/VRAM/temperature where supported), Disk, Network, Battery, and native Windows Quick Settings (Wi-Fi, Bluetooth, per-app volume mixer, brightness, power modes, Night Light, VPN, Airplane mode, removable drives).
- **Safe Recovery Architecture:** Detached watchdog supervisor (`--guard` / `--watch`), panic-hook taskbar restoration, safe side-by-side preview mode (`harmony --try`), and instant one-command recovery (`harmony --restore`).

> **Tip — Resize Any Island:** Press and hold any taskbar island for **5 seconds**, then drag horizontally (or vertically on a side-mounted bar) to adjust its width live. Drag back near its default size to snap to **Auto**.

---

## Quick Start

```powershell
# Safe preview beside the standard Windows taskbar (hides nothing, grabs no hotkeys)
.\harmony.exe --try

# Run Harmony Taskbar normally
.\harmony.exe

# Install to user programs with Start Menu shortcut & Installed Apps uninstaller
.\harmony.exe --install

# Restore the Windows taskbar immediately at any time
.\harmony.exe --restore
```

See [INSTALLATION.md](INSTALLATION.md), [BUILD_GUIDE.md](BUILD_GUIDE.md), and [RECOVERY_GUIDE.md](RECOVERY_GUIDE.md) for complete instructions.

---

## Documentation

| Document | Purpose |
|---|---|
| [HARMONY_ARCHITECTURE.md](HARMONY_ARCHITECTURE.md) | Six-crate architecture, module map, and Windows shell integration |
| [HARMONY_DESIGN_SYSTEM.md](HARMONY_DESIGN_SYSTEM.md) | Official color tokens, glass material, geometry, motion, and RTL rules |
| [FEATURES.md](FEATURES.md) | Complete feature inventory |
| [INSTALLATION.md](INSTALLATION.md) | Installer, portable mode, and Smooth→Harmony migration |
| [RECOVERY_GUIDE.md](RECOVERY_GUIDE.md) | Crash recovery, watchdog supervisor, and `--restore` |
| [BUILD_GUIDE.md](BUILD_GUIDE.md) | Building from source, running tests, and offline visual rendering |
| [PRIVACY.md](PRIVACY.md) | Privacy guarantees, local-first storage, and optional network services |
| [ROADMAP.md](ROADMAP.md) | Planned future milestones |
| [CHANGELOG.md](CHANGELOG.md) | Release history |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribution guidelines |
| [LICENSE](LICENSE) | GNU General Public License v3.0 (`GPL-3.0-only`) |
| [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) | Upstream attribution and third-party license notices |

---

## Open-Source License & Upstream Attribution

Harmony Taskbar is independently branded open-source software licensed under the **GNU General Public License v3.0 (`GPL-3.0-only`)** — see [LICENSE](LICENSE).

Harmony Taskbar builds upon the architecture and working shell foundation of the open-source [Smooth](https://github.com/fursonek/smooth) Windows shell project (copyright Smooth contributors, licensed under GPL-3.0-only, with its reusable rendering/shape/motion crates `motion`, `shapes`, and `compose` dual-licensed under MIT / Apache-2.0). All original copyright and license notices are preserved, and independently authored Harmony modules (including the Harmony Design System, Harmony Islamic Center, Prayer Engine, Athkar, Ramadan Center, Qibla, and Adhan audio) are documented in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and [HARMONY_ARCHITECTURE.md](HARMONY_ARCHITECTURE.md).

Harmony Taskbar is an independent open-source project and is not affiliated with Microsoft.
