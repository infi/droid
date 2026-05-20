# droid

Android development CLI designed to complement Google's [Android CLI](https://developer.android.com/tools/agents/android-cli) — but this one is for humans, not machines.

## Commands

### `droid run`

Builds the debug APK, installs it on the connected device, and launches the app.

```
droid run
```

Requires `adb` on your `PATH` and a device connected (physical or emulator).

### `droid doctor`

Checks your environment for required tools and SDKs. Currently checks for:

- Java JDK
- Android SDK
- ADB

```
droid doctor
```

## Installation

Build from source:

```
cargo build --release
cp target/release/droid /usr/local/bin/droid
```

## Scaffolding

This CLI pairs beautifully with [BrandNew](https://github.com/infi/BrandNew), a project scaffolding tool that can be used to generate a new Android project without having to open Android Studio.
