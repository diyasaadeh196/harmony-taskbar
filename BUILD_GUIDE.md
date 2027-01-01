# BUILD GUIDE — HARMONY TASKBAR

## Prerequisites
- **Windows 11** (x64 or ARM64)
- **Rust toolchain** (stable, edition 2021, MSRV 1.85+) — install via [rustup.rs](https://rustup.rs)
- **Visual Studio Build Tools** with the **Desktop development with C++** workload (MSVC linker + Windows SDK)

---

## 1. Clone & Build

```powershell
# Run all unit and integration tests across all 6 crates
cargo test --workspace

# Build optimized release binary (static CRT, no vcruntime140 dependency)
cargo build --release -p harmony-shell
```

The release executable is output to:
`target\release\harmony.exe`

---

## 2. Code Quality Checks

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

---

## 3. Offline Visual Verification (`--render`)

Harmony includes a built-in offscreen Direct2D renderer for verifying every panel and language without touching your live desktop:

```powershell
# Taskbar in English and Arabic RTL
.\target\release\harmony.exe --render bar bar-en.png
.\target\release\harmony.exe --render bar bar-ar.png ar

# Harmony Islamic Center tabs (Prayer, Athkar, Ramadan, Qibla)
.\target\release\harmony.exe --render islamic islamic-prayer.png
.\target\release\harmony.exe --render islamic-athkar islamic-athkar.png
.\target\release\harmony.exe --render islamic-ramadan islamic-ramadan.png
.\target\release\harmony.exe --render islamic-qibla islamic-qibla.png
.\target\release\harmony.exe --render islamic islamic-ar.png ar

# Settings & Home panels
.\target\release\harmony.exe --render settings-look settings-look.png
.\target\release\harmony.exe --render settings-islamic settings-islamic.png
.\target\release\harmony.exe --render home home.png
```

Any text that fails to fit inside its layout box is printed automatically to stderr during `--render`.

---

## 4. Packaging & Verification
- Verify static CRT linking (runs on clean Windows 11 without VC++ Redistributable):
  ```powershell
  Select-String -Path target\release\harmony.exe -Pattern "vcruntime140" -Quiet
  # Should return False
  ```
- Verify version output:
  ```powershell
  .\target\release\harmony.exe --version
  ```
- Distribute `harmony.exe` alongside `LICENSE` and `THIRD_PARTY_NOTICES.md` (required by GPL-3.0).
