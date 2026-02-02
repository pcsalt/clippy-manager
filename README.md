# Clippy Manager

A lightweight, cross-platform clipboard manager built with Tauri, React, and TypeScript.

## Features

- System tray integration
- Clipboard history tracking
- Global hotkey (Cmd+Shift+V) for quick access
- Auto-paste on release
- Search through clipboard history
- Keyboard navigation
- Cross-platform support (macOS, Windows, Linux)
- Dark/Light theme support
- Lightweight (~10MB binary)

## Permissions Required

### macOS

The app requires the following permissions:

1. **Accessibility Permission** (required for auto-paste feature)
   - Go to **System Settings > Privacy & Security > Accessibility**
   - Add and enable **Clippy Manager**
   - This allows the app to simulate keyboard input (Cmd+V) for auto-paste

2. **Input Monitoring** (may be required)
   - Go to **System Settings > Privacy & Security > Input Monitoring**
   - Add and enable **Clippy Manager**
   - This allows the app to register global keyboard shortcuts

### Windows

- No special permissions required

### Linux

- May require running with appropriate permissions for global shortcuts
- Some desktop environments may need additional configuration for system tray

## Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Cmd/Ctrl + Shift + V` | Show clipboard history (hold and press V to cycle, release to paste) |
| `Enter` | Copy selected item and close |
| `Esc` | Hide window (cancel) |
| `Arrow Up/Down` | Navigate through history |
| `Cmd/Ctrl + Delete` | Delete selected item |

## Usage

1. **Copy text** as usual (Cmd+C)
2. **Press Cmd+Shift+V** to open clipboard history
3. **Keep holding Cmd+Shift** and press **V** again to cycle through items
4. **Release Cmd+Shift** to paste the selected item
5. Or press **Esc** to cancel

## Development

### Prerequisites

- [Node.js](https://nodejs.org/) (v22 or later)
- [Rust](https://www.rust-lang.org/tools/install)
- Platform-specific dependencies:
  - **macOS**: Xcode Command Line Tools
  - **Windows**: Microsoft Visual Studio C++ Build Tools
  - **Linux**: `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`

### Setup

```bash
# Install dependencies
npm install

# Run in development mode
npm run tauri:dev

# Build for production
npm run tauri:build
```

## Building

### macOS

```bash
npm run tauri:build
```

Output: `src-tauri/target/release/bundle/dmg/`

### Windows

```bash
npm run tauri:build
```

Output: `src-tauri/target/release/bundle/msi/`

### Linux

```bash
npm run tauri:build
```

Output: `src-tauri/target/release/bundle/appimage/`

## GitHub Releases

This project uses GitHub Actions for automated releases. To create a new release:

1. Update the version in `package.json` and `src-tauri/tauri.conf.json`
2. Create a new tag: `git tag v0.1.0`
3. Push the tag: `git push origin v0.1.0`
4. GitHub Actions will build for all platforms and create a draft release

## Tech Stack

- **Frontend**: React 19, TypeScript, Vite
- **Backend**: Rust, Tauri 2
- **Storage**: In-memory (SQLite support via plugin)

## Troubleshooting

### Global shortcut not working (macOS)

1. Check that Accessibility permission is granted
2. Try restarting the app after granting permission
3. Some apps may override Cmd+Shift+V - close them and try again

### Auto-paste not working

1. Ensure Accessibility permission is granted
2. The app needs permission to simulate keyboard input

## License

MIT
