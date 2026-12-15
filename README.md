# Matrix Calculator

A native cross-platform Matrix Calculator written in Rust, with a **native Android app (`.apk`)**, a **native Windows desktop GUI (`.exe`)**, an interactive terminal REPL (`cli`), one-shot CLI subcommands, and an optional built-in Web UI (`web`).

## Features

- **Operations**: `A + B`, `A − B`, `A × B`, `k · A`, and `Aᵀ`
- **Interactive Grids (`1×1` to `8×8`)**: Row/column steppers, `Identity`, `Random`, `Zero`, `Paste` (`"1 2; 3 4"`, CSV, or multi-line), `Swap A ⇄ B`, live dimension compatibility badge, and one-click dimension matching
- **Step-by-Step Cell Inspector**: Tap or click any result cell to highlight contributing rows/columns in `A` and `B` and see the exact arithmetic expression
- **Workflow Helpers**: `Send → A`, `Send → B`, `Copy` to clipboard, Light/Dark theme toggle, and calculation history
- **CLI & Web Modes**: Interactive terminal REPL (`cli`), scriptable one-shot CLI (`add`, `sub`, `mul`, `scale`, `transpose`), and zero-dependency HTTP Web UI (`web`)

## Downloads (`v0.1.2`)

### Android APK (Android 7.0+ / API 24–35, `arm64-v8a` / `armeabi-v7a` / `x86_64`)

1. Download [`matrix_calculator.apk`](https://github.com/ShockPlayer15/matrix-calculator/raw/v0.1.2/dist/matrix_calculator.apk) from [GitHub Releases](https://github.com/ShockPlayer15/matrix-calculator/releases) on your Android device.
2. Open the downloaded `.apk` file and allow installing apps from your browser/file manager if prompted.
3. Launch **Matrix Calculator** — all matrix computations execute natively in Rust via JNI (`libmatrix_calculator_jni.so`).

### Windows 64-bit Desktop EXE

1. Download [`matrix_calculator.exe`](https://github.com/ShockPlayer15/matrix-calculator/raw/v0.1.2/dist/matrix_calculator.exe) from [GitHub Releases](https://github.com/ShockPlayer15/matrix-calculator/releases).
2. Double-click `matrix_calculator.exe` to open the native desktop GUI window (no installer, browser, or external DLLs required).

## CLI Usage

Run from PowerShell, Command Prompt, or any terminal:

```bash
# Launch the native desktop GUI (default)
matrix_calculator

# Start interactive terminal REPL mode
matrix_calculator cli

# One-shot matrix calculations
matrix_calculator add "1 2; 3 4" "5 6; 7 8"
matrix_calculator sub "5 6; 7 8" "1 2; 3 4"
matrix_calculator mul "1 2 3; 4 5 6" "7 8; 9 10; 11 12"
matrix_calculator scale 2.5 "[1, -2; 3, 4]"
matrix_calculator transpose "1 2 3; 4 5 6"

# Optional built-in local Web UI server
matrix_calculator web --port 8080

# Show full CLI help
matrix_calculator --help
```

## Building from Source

```bash
# Run unit, CLI, HTTP, and headless GUI tests
cargo test

# Build optimized native desktop release binary
cargo build --release

# Build the signed Android APK (requires Android SDK 35 + NDK r28 + Android Rust targets)
bash android/build-apk.sh
```

### Cross-Compiling for 64-bit Windows from Linux

Requires the `x86_64-pc-windows-gnu` Rust target and MinGW-w64 (`gcc-mingw-w64-x86-64-win32`):

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```
