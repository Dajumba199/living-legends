# Cross-Platform Compatibility (Windows / Android)

Living Legends targets **Windows desktop** and **Android**. The engine (`game-core`),
persistence (`game-storage`), and cloud interface (`game-cloud`) are designed to compile and run on
both. At the time of writing, **Windows is validated; Android is not yet validated** on this
machine because no Android SDK/NDK is installed here.

---

## 1. What is validated today

| Platform | Status | Evidence |
|---|---|---|
| Windows (MSVC) | ✅ **Validated** | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`. Full `cargo test` passes. |

`cargo test` result (reproduced from the build log on this machine):

| Crate | Tests | Result |
|---|---|---|
| `game-core` (unit) | 6 | all pass |
| `game-storage` (unit, migrations) | 2 | all pass |
| `game-storage` (integration, `tests/save_system.rs`) | 14 | all pass |
| `game-cloud` | 0 (no tests; traits/types only) | n/a |
| **Total** | **22** | **all pass** |

The integration suite covers: save/load round-trip, deterministic RNG continuation, multiple save
slots, overwrite-in-place, delete cascade, missing-save errors, foreign-key enforcement, transaction
rollback, database reopen, backup (`VACUUM INTO`), WAL mode, and a 100-year simulation with 100
autosaves.

---

## 2. What is unverified today

| Platform | Status | Notes |
|---|---|---|
| Android | ⚠️ **Unverified** | No Android SDK/NDK installed on the current machine. The code is written to be portable, but no Android build has been performed or run on a device/emulator. |

The cross-platform design choices that *should* make Android work are in place (pure `game-core`,
bundled SQLite, explicit `Path` handling — see below), but **"should work" is not "works"**. Do not
claim Android support until the procedure in §3 has been run to completion.

---

## 3. Exact reproducible Android validation procedure

Run this to confirm the workspace builds and runs on Android. This is a checklist to execute on a
machine with an Android SDK/NDK; it is **not** yet done here.

### 3.1 Install the toolchain

1. Install **Android Studio** (which bundles the SDK Manager).
2. In SDK Manager, install:
   - **Android SDK Platform** (latest stable API level, e.g. API 35+).
   - **NDK (Side by side)** — the latest LTS NDK.
   - **Android SDK Build-Tools** and **Platform-Tools** (`adb`).
3. Add the Rust cross-compilation targets:

   ```bash
   rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
   ```

   For a real device you only strictly need `aarch64-linux-android` (64-bit ARM, which covers
   essentially all modern phones); add the others for emulator/32-bit coverage.

### 3.2 Configure the linker

The Android target needs the NDK's C compiler for the `cc` crate (used by `libsqlite3-sys` to build
the bundled SQLite C source). Point Cargo at the NDK via one of:

- A `.cargo/config.toml` in the repo:

  ```toml
  [target.aarch64-linux-android]
  linker = "aarch64-linux-android24-clang"
  ```

  with the NDK toolchain `bin` dir on `PATH` (or `ANDROID_NDK_HOME` exported), or
- Export `ANDROID_NDK_HOME` and let the `cc` crate locate the toolchain:

  ```bash
  export ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/<version>"   # macOS
  # or, on Windows:  set ANDROID_NDK_HOME=C:\Users\<you>\AppData\Local\Android\Sdk\ndk\<version>
  ```

  (Adjust the SDK path to wherever Android Studio installed it.)

### 3.3 Build the crates for Android

```bash
cd /path/to/living-legends
cargo build --target aarch64-linux-android -p game-core -p game-storage
```

**Expected outcome:** both crates compile. `game-storage` pulls in `rusqlite` with the `bundled`
feature, which compiles the single SQLite C amalgamation via the `cc` crate using the NDK
clang — this is the cross-compilation path that must succeed for persistence to work on Android.

### 3.4 Run on a device or emulator

There is no Android app shell in the workspace yet (the UI layer — Tauri 2 on desktop, and an
Android wrapper — is future work). Until that exists, validate the engine/storage on Android via one
of:

- **An emulator** (`adb` + AVD) and a minimal `main` that opens a database at a writable path,
  creates a `SaveRepository`, and round-trips a `GameState`.
- **A device** over `adb` (`adb install` of a future debug APK), running the same smoke test.
- As a minimum gate: confirm `cargo build --target aarch64-linux-android` succeeds and the produced
  `libgame_core`/`libgame_storage` link without unresolved symbols.

**Acceptance criteria for "Android validated":**
1. `cargo build --target aarch64-linux-android -p game-core -p game-storage` succeeds.
2. The `SaveRepository` round-trip test logic passes when executed on-device/emulator against a real
   (sandboxed) file path.
3. Bundled SQLite opens in WAL mode on the device (Android filesystems support WAL; confirm no
   path/FAT-incompatibility issue on the specific device).

---

## 4. Bundled SQLite: why the same C source on both platforms

`game-storage` depends on `rusqlite` with the **`bundled`** feature. This means:

- The SQLite C amalgamation (`sqlite3.c`) is compiled from source by `libsqlite3-sys` via the `cc`
  crate, rather than linking against an OS-provided `libsqlite3`.
- On **Windows** it is compiled by the MSVC toolchain; on **Android** it is compiled by the NDK
  clang. The **same C source** is used in both cases, so behavior is identical and there is no
  dependency on a system SQLite that may be absent, outdated, or ABI-different (Android's bundled
  SQLite is not exposed to ordinary apps anyway).

Consequence: no SQLite version mismatch between desktop and mobile, and no native library
packaging step for SQLite — it is statically compiled into the crate.

---

## 5. File paths and sandboxing

`game-storage` deliberately takes an **explicit `Path`** and never hardcodes a location:

```rust
pub fn open_database(path: &Path) -> Result<Connection>   // game-storage/src/connection.rs
```

Choosing *where* that path points is a **UI-layer concern**, not a storage-layer concern. Guidance:

| Platform | Where the app-data directory comes from |
|---|---|
| Windows (future Tauri 2) | `tauri` / the `dirs` crate — e.g. `%APPDATA%\<app>\save.db`. |
| Android | The **app sandbox** returned by the Android framework (`context.getFilesDir()` or `getDatabasePath(...)`), surfaced into the Rust layer by the Android wrapper (e.g. via JNI/`tauri-android`). Never a hardcoded absolute path; the sandbox path varies per install. |

Rules for any future UI layer:

- Resolve the app-data directory on the platform (Tauri `dirs` on desktop; Android context on
  mobile), then pass the resulting `Path` into `open_database`.
- Keep the database inside the sandbox on Android so it is auto-managed (backup/delete) by the OS.
- Never write to the process's current working directory (unreliable on both platforms).

---

## 6. Desktop-only dependency warning

The workspace currently has **no desktop-only or OS-specific dependencies** — `game-core` uses only
`serde`/`uuid`, `game-storage` uses `rusqlite`/`thiserror`/`uuid`, and `game-cloud` uses
`serde`/`async-trait`/`thiserror`/`uuid`. This is deliberate.

When desktop-specific functionality is added later (e.g. Windows-native dialogs, Tauri plugins,
DirectX/windowing), it **must** be:

1. Optional (`[features]`) or
2. Isolated behind `#[cfg(target_os = "windows")]`, and
3. Kept out of `game-core` and `game-storage` entirely.

Anything that references Windows APIs or pulls a Windows-only crate must not be a required
dependency of the crates that target Android. The clean separation (core/storage = pure portable
logic; UI/desktop = platform layer) is what keeps the Android target buildable.
