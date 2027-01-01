# HARMONY DESIGN SYSTEM

Harmony Taskbar's visual language is derived directly from the official Harmony interwoven-H star logo: luminous cyan-to-blue on the left, violet-to-deep-purple on the right, frosted translucent glass, crisp white rim highlights, subtle Islamic geometric accents, and calm native depth.

---

## 1. Official Design Tokens

All core tokens are defined in `crates/shapes/src/color.rs` and wired into `Palette::harmony(dark, strength, ramadan)`.

| Token | Hex | Constant | Usage |
|---|---|---|---|
| Primary Cyan | `#35D8F5` | `HARMONY_CYAN` | Primary gradient start, Qibla needle highlight, dark-mode rim start |
| Primary Blue | `#438BFA` | `HARMONY_BLUE` | Default Harmony accent anchor, active focus rings |
| Primary Purple | `#9254F5` | `HARMONY_PURPLE` | Primary gradient end, active toggles/sliders end, dark-mode rim end |
| Deep Purple | `#6734B8` | `HARMONY_DEEP_PURPLE` | Light-mode contrast accent & deep gradient anchor |
| Light Glass | `#FFFFFF` | `HARMONY_LIGHT_GLASS` | Frosted light-mode panel surface base |
| Dark Background | `#11131B` | `HARMONY_DARK_BG` | Deep obsidian canvas & high-contrast dark solid surface |
| Dark Glass | `#171A26` | `HARMONY_DARK_GLASS` | Primary dark frosted-glass surface base |
| Primary Text | `#FFFFFF` | `HARMONY_TEXT_PRIMARY` | Primary dark-mode typography |
| Secondary Text | `#A8AEC2` | `HARMONY_TEXT_SECONDARY` | Metadata, subtitles, secondary labels |
| Success | `#47D6A0` | `HARMONY_SUCCESS` | Active prayer indicator, completed Athkar/goals, healthy battery |
| Warning | `#FFCA70` | `HARMONY_WARNING` | Approaching limits, medium battery, Ramadan warm highlight |
| Error | `#FF6C83` | `HARMONY_ERROR` | Critical alerts, destructive confirmations, low battery |

### Ramadan Seasonal Theme (`ramadan_theme = true`)
When enabled in Settings → Islamic Center or the Ramadan tab, `Palette::harmony` shifts primary accents to warm crescent gold (`#F6C453`) blended with royal amethyst (`#9254F5`) while preserving contrast ratios and glass clarity.

---

## 2. Glass Material System

Implemented in `crates/compose/src/glass.rs` using Windows `DesktopAcrylicBackdrop` (DirectComposition host backdrop blur) and wallpaper-blur fallback:

- **Adaptive Translucent Tints:** Vertical gradient tint controlled by user `look.tint` (`0.30` – `0.95`, default `0.62`), dark (`#171A26` → `#11131B`) or light (`#FFFFFF` → `#F4F6FC`).
- **Diagonal Luminous Rim:** Subtle top-left-to-bottom-right `(0, 0) -> (1, 1)` frosted rim highlight echoing the Harmony logo's cyan-to-purple glow without excessive bloom.
- **Controlled Depth & Shadows:** Configurable drop shadow intensity (`look.shadows`, `0%–100%`) and configurable corner radius scaling (`look.corners`, `0%–100%`).
- **Windows High-Contrast Respect:** When Windows High-Contrast mode is active (`Palette::contrast`), all translucent gradients and decorative flourishes yield immediately to crisp system-color solid fills and 2px borders (`c.edge.is_some()`).

---

## 3. Shape Language & Iconography

- **Taskbar Islands:** Smooth pill capsules (`radius = min(h/2, 24) * corners%`) floating above the desktop edge, or unified inside a full-width glass strip (`bar.backing = always | filled`).
- **Panels & Cards:** Layered `28px` panel shells, `24px` widget flyouts, `14px–18px` inner cards, `12px` segmented controls.
- **Geometric Islamic Accents:** Subtle 8-pointed Rub el Hizb geometric star rendered natively via Direct2D path contours in the Islamic Center header, plus a precision geometric Qibla compass dial.
- **Official Logo Asset:** `harmony logo.png` compiled into multi-resolution `crates/shell/res/harmony.ico` (16–256px) for the Windows executable/shortcuts and premultiplied 128×128 BGRA `crates/shell/res/harmony-logo-128.bgra` for zero-latency Direct2D rendering in Start, Welcome, and Settings → About.

---

## 4. Motion & Accessibility

Powered by `crates/motion`:
- **Spring Physics:** Configurable `Springy` or `Calm` style and `Relaxed` / `Normal` / `Snappy` speeds.
- **Reduced Motion:** Automatically honors Windows "Animation effects" (`look.animations = windows`) and battery-saver mode (`look.saving = windows`), plus explicit `On` / `Off` overrides.
- **Arabic RTL & Mirrored Layout:** Complete right-to-left coordinate mirroring (`Painter::mirror(st.rtl)`), native DirectWrite Arabic shaping, tabular digits, and localized Arabic date/number formats across every panel.
