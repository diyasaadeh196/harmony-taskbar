# HARMONY TASKBAR — PRIVACY POLICY

Harmony Taskbar is built on a **privacy-first, local-first** architecture.

## Core Guarantees
- **Zero hidden telemetry:** Harmony contains no analytics SDKs, no usage tracking, no crash uploaders, and no background beacons.
- **No account required:** Every core shell, Islamic Center, productivity, and system monitoring feature works 100% offline with no sign-in.
- **Local-first storage:** Settings (`config.toml`), tasks (`todos.json`), events (`events.json`), Islamic Center progress (`islamic.json`), and usage history remain strictly on your device inside `%LOCALAPPDATA%\Harmony` (or `%HARMONY_HOME%` in portable mode).
- **Encrypted clipboard:** Clipboard history (`stash.json`) is encrypted at rest using Windows DPAPI (`CryptProtectData`) tied to your Windows user account. Secret-like strings (API keys, tokens, private keys) are automatically skipped when `feeds.skip_secrets = true` (enabled by default).
- **No code injection or system file modification:** Harmony never patches Windows DLLs or injects code into `explorer.exe`.

## Explicit Optional Network Integrations

Harmony only makes network requests when you explicitly enable or configure an optional feature:

| Feature | Default | Endpoint / Source | Data Sent | How to Disable |
|---|---|---|---|---|
| **Prayer Times & Qibla** | **100% Offline** | Local astronomical math | **None** | Always offline |
| **Athkar & Ramadan Center** | **100% Offline** | Embedded verified texts | **None** | Always offline |
| **Weather** | Opt-in / Manual town | Open-Meteo (`open-meteo.com`) | Selected city coordinates only | Leave Weather unconfigured / hide Weather symbol |
| **Automatic Location** | Off unless requested | Windows Location API (WinRT) | OS permission prompt required | Select a city manually in Settings |
| **External Calendars (`.ics`)** | Empty | User-supplied HTTPS URLs | GET request to your chosen URL | Remove calendar URLs in Settings → Weather and accounts |
| **GitHub Contributions** | Empty | GitHub public profile | Configured username | Leave GitHub username empty |
| **Song Lyrics** | Off by default | LRCLIB (`lrclib.net`) | Current song title & artist | Keep `pill.lyrics = false` |
| **Update Checks** | On (toggleable) | `github.com/diyasaadeh196/harmony-taskbar` (or `HARMONY_UPDATE_REPO`) | Release metadata GET request | Toggle off `Look for new versions` in Settings → About |

## Removing Local Data
- Uninstalling via `harmony --uninstall` removes the installed binary and shortcuts while preserving your `%LOCALAPPDATA%\Harmony` folder by default so you never lose data accidentally.
- To erase all local Harmony data permanently, delete `%LOCALAPPDATA%\Harmony`.
