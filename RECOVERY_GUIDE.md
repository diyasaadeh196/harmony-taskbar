# RECOVERY GUIDE — HARMONY TASKBAR

Harmony Taskbar is engineered so that you are **never left without a usable Windows taskbar**, even after an unexpected crash, power loss, or Explorer restart.

---

## Immediate Recovery Command

If the Windows taskbar ever remains hidden, run:

```powershell
harmony.exe --restore
```

This immediately unhides every Windows taskbar across all monitors, restores desktop working areas (`SPI_SETWORKAREA`), and exits cleanly.

If `harmony.exe` is still running and you want to stop it cleanly:

```powershell
harmony.exe --quit
```

---

## How Automatic Recovery Works

1. **Detached Watchdog Supervisor (`--guard` / `--watch`):**
   - When Harmony starts in normal mode (not `--try`), it spawns an independent detached watchdog process (`harmony.exe --guard <pid>` → `harmony.exe --watch <pid>`).
   - The watchdog holds a Windows process handle to the main Harmony process (`WaitForSingleObject`).
   - If the main process exits abnormally (crash, forced termination via Task Manager, or abort), the watchdog immediately restores the native Windows taskbar and desktop work areas before exiting.
2. **Panic Hook Restoration:**
   - Harmony installs a Rust panic hook (`crates/shell/src/main.rs`) that writes diagnostic backtrace info locally to `%LOCALAPPDATA%\Harmony\crash.txt` (never uploaded), restores the Windows taskbar immediately, and terminates cleanly.
3. **Startup Hygiene:**
   - On every normal launch, Harmony ensures any leftover hidden taskbar state from a prior unclean shutdown is restored before taking control.
4. **Windows Explorer Restart Handling:**
   - Harmony listens for the `TaskbarCreated` broadcast message and tracks Explorer taskbar handles; if `explorer.exe` restarts, Harmony re-synchronizes desktop work areas and taskbar visibility automatically.
5. **Emergency Manual Fallback (No Harmony Binary Needed):**
   - Press `Ctrl + Shift + Esc` to open **Task Manager**.
   - Find **Windows Explorer** → right-click → **Restart**.
   - Windows Explorer will recreate the standard Windows taskbar immediately.
