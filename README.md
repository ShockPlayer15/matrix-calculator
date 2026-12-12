# Matrix Calculator

A native desktop GUI and CLI matrix calculator written in Rust, supporting matrix addition, subtraction, multiplication, scalar multiplication, and transposition.

## Features

- **Native Desktop GUI (`eframe` / `egui`)**:
  - Operations: `A + B`, `A − B`, `A × B`, `k · A`, and `Aᵀ`
  - Dynamic `1×1` to `8×8` grids with row/column steppers and mathematical square brackets
  - `Identity`, `Random`, `Zero`, and `Paste...` helpers (`"1 2; 3 4"`, CSV, or multi-line input)
  - `Swap A ⇄ B`, live dimension compatibility badge, and one-click dimension matching
  - Hover/click cell inspector showing step-by-step arithmetic formulas
  - `Send → A`, `Send → B`, `Copy` to clipboard, Light/Dark theme toggle, and calculation history
- **Interactive Terminal REPL (`cli`)**: Prompt-driven calculator with dimension validation, row retry, and `ans` reuse.
- **One-Shot CLI Commands**: Scriptable calculations directly from PowerShell, CMD, or bash.
- **Optional Local Web UI (`web`)**: Zero-dependency built-in HTTP/1.1 server and browser UI.

## Windows Quick Start

1. Download `matrix_calculator.exe` from the [GitHub Releases](https://github.com/ShockPlayer15/matrix-calculator/releases) page.
2. Double-click `matrix_calculator.exe` to open the native Matrix Calculator desktop window — no installer, browser, or external DLLs required.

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
# Run unit and integration tests
cargo test

# Build optimized native release binary
cargo build --release
```

### Cross-Compiling for 64-bit Windows from Linux

Requires the `x86_64-pc-windows-gnu` Rust target and MinGW-w64 (`gcc-mingw-w64-x86-64-win32`):

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```
