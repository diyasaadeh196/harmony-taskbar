# INSTALLATION GUIDE — HARMONY TASKBAR

## System Requirements
- **Operating System:** Windows 11 (22H2 / 23H2 / 24H2 or newer) — x64 (and ARM64 when built for ARM64).
- **Runtime Dependencies:** None. Release builds statically link the C runtime (`+crt-static`) and use built-in Windows Direct2D / DirectComposition / WinRT APIs.
- **Privileges:** Standard user account (administrator rights are not required).

---

## 1. Safe Preview Mode (`--try`)

Before replacing your Windows taskbar, you can preview Harmony safely beside the standard Windows taskbar:

```powershell
.\harmony.exe --try
```

In `--try` mode:
- The Windows taskbar is **not** hidden.
- Global Windows hotkeys (`Win`, `Alt+Tab`, `Win+V`) are **not** intercepted.
- Closing Harmony leaves your desktop completely untouched.

---

## 2. Standard Installation

To install Harmony Taskbar to your local user programs folder (`%LOCALAPPDATA%\Programs\Harmony\harmony.exe`), create a Start Menu shortcut, and register an entry in Windows **Installed Apps**:

```powershell
.\harmony.exe --install
```

You can also click **Install Harmony** inside **Settings → General**.

### Uninstalling
Uninstall from Windows **Settings → Apps → Installed apps → Harmony**, or run:

```powershell
harmony.exe --uninstall
```

This restores the Windows taskbar, removes startup registration, deletes the Start Menu shortcut, and removes the installed executable. Your user data in `%LOCALAPPDATA%\Harmony` is kept safely unless you manually delete it.

---

## 3. Portable Mode

Harmony runs as a single self-contained `harmony.exe` executable. To store all configuration and data next to the binary (e.g., on a USB drive or custom folder), set `HARMONY_HOME`:

```powershell
$env:HARMONY_HOME = "D:\Portable\HarmonyData"
.\harmony.exe
```

---

## 4. Safe Migration from Smooth

If you previously used the upstream Smooth shell and start Harmony for the first time (without `HARMONY_HOME` set):
- Harmony checks whether `%LOCALAPPDATA%\Harmony\config.toml` already exists.
- If not, and `%LOCALAPPDATA%\Smooth\config.toml` exists, Harmony performs a **non-destructive one-time copy** of `config.toml`, `todos.json`, `events.json`, `habits.json`, and `screen.json` into `%LOCALAPPDATA%\Harmony\`.
- Your original `%LOCALAPPDATA%\Smooth\` directory is never modified or deleted.
