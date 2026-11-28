# Corex-Aria-img

**Corex-Aria-img** is a lightweight desktop application that provides access to the Perchance AI image generator through a standalone Windows application.

Originally developed with Electron, the application has been migrated to **Tauri 2 and Rust** to reduce application overhead and improve efficiency.

## Features

- Lightweight architecture built with Tauri 2 and Rust.
- Direct access to [Perchance Corex-Aria-img](https://perchance.org/corex-aria-img).
- Automatic removal of unnecessary Perchance interface elements.
- External links open in the system's default browser.
- Single-instance application support.
- Resizable application window.
- Keyboard shortcuts:
  - `F5` – Reload the application.
  - `Ctrl + R` – Reload the application.

## Technologies

| Technology | Purpose |
|---|---|
| Rust | Native application backend |
| Tauri 2 | Desktop application framework |
| JavaScript | Perchance interface customization |
| HTML | Local frontend |
| NSIS | Windows installer generation |

## Project Structure

```text
Corex-Aria-img/
│
├── ressources/
│   └── corex_aria.ico
│
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   └── lib.rs
│   │
│   ├── Cargo.toml
│   ├── Cargo.lock
│   ├── build.rs
│   └── tauri.conf.json
│
├── web/
│   └── index.html
│
├── package.json
├── package-lock.json
└── README.md
```

## Requirements

To build the application from source, you need:

- [Rust](https://www.rust-lang.org/)
- [Node.js](https://nodejs.org/)
- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
- [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)

## Development

Clone the repository:

```bash
git clone https://github.com/glito-corex/Corex-Aria-img.git
cd Corex-Aria-img
```

Install dependencies:

```bash
npm install
```

Start the development application:

```bash
npm run dev
```

## Build

To generate the Windows installer:

```bash
npm run build
```

The generated installer will be located in:

```text
src-tauri/target/release/bundle/nsis/
```

## Electron to Tauri Migration

Corex-Aria-img originally used Electron.

The application has been migrated to Tauri 2, replacing the Electron backend with Rust.

The migration aims to:

- Reduce application size.
- Reduce unnecessary overhead.
- Use a native Rust backend.
- Preserve the existing Perchance integration.
- Maintain the original application functionality.

## Online Service

Corex-Aria-img uses the following external service:

[Perchance – Corex-Aria-img](https://perchance.org/corex-aria-img)

An internet connection is required to use the application.

## License

See the repository for license information.
