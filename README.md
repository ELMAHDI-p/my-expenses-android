# My Expenses

An offline-first Android expense tracker for Moroccan dirhams. Record purchases, organize categories, set a monthly budget and see how much is left. Google Drive sync is optional.

## Features

- Start offline or connect a Google account on first launch.
- Review daily totals, category breakdowns and spending trends over 12 months.
- Search by category, amount or note.
- Export PDF reports and Excel workbooks, or save and restore a JSON backup.
- Follow the system theme or choose light or dark mode.

## Project layout

| File or directory | Purpose |
| --- | --- |
| `My Expenses.html` | English interface with embedded styles, icons, scripts and fonts |
| `android/src` | Rust validation and atomic storage through JNI |
| `android/java` | Android WebView, document pickers, Google authorization and Drive sync |
| `android/tests` | Mock Drive tests |
| `android/build.ps1` | Windows build for arm64-v8a, armeabi-v7a and x86_64 |

## Build on Windows

Use Windows x64 with Visual Studio C++ build tools, Windows SDK, stable Rust MSVC, JDK 17, Android SDK platform 36, build tools 36.0.0, NDK r28c and Gradle 8.11.1. Set `JAVA_HOME`, `ANDROID_HOME` and `ANDROID_NDK_HOME`. Put Gradle and Cargo on PATH, then run these commands at the repository root.

```powershell
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo test --locked --manifest-path .\android\Cargo.toml
.\android\build.ps1
```

The default build produces an unsigned release APK in the local staging directory. To sign an installable APK, set `EXPENSES_KEYSTORE` to a private keystore path outside the repository and rerun the build. The Android signing tool prompts for passwords locally. Use the same signing certificate to update an existing installation.

For a Play bundle, place [bundletool 1.18.3](https://github.com/google/bundletool/releases/tag/1.18.3) in `%LOCALAPPDATA%\MesDepensesBuild\bundletool-all-1.18.3.jar`. Run `.\android\build.ps1 -Play` with an existing upload key. For a new independent distribution only, add `-CreateUploadKey` once to create a new local upload key. Keep the key and Windows-protected password private.

## Google Drive

The Android version uses Google Play services and the [Drive app data folder](https://developers.google.com/workspace/drive/api/guides/appdata). Enable the Drive API in your own Cloud project and register an Android OAuth client for the package name and signing certificate. For Play installs use the Play app signing certificate. The standalone HTML can run locally without the native Google integration.

Connect the same Google account on another device after sync finishes. Each installation can store its own backup. Review conflicts before choosing which copy to keep. Off-device exports may contain private notes and amounts. Store them securely.

## Source privacy

This repository contains source files only. The ignore rules allow specific source paths and exclude new files by default. Review any additions before updating the allowlist. Keep personal records, exports, credentials, service configuration, signing materials and release packages outside version control.

The embedded DM Sans and jsPDF distributions retain their original license notices.
