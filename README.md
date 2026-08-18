# tauri-plugin-system-ui

A [Tauri v2](https://v2.tauri.app) plugin for controlling native system UI elements on Android and iOS.

## Features

| Feature | Android | iOS |
|---------|---------|-----|
| Status Bar Style (light/dark) | ✅ | ✅ |
| Status Bar Visibility | ✅ | ✅ |
| Navigation Bar Style | ✅ | No-op |
| Home Indicator Auto-Hide | No-op | ✅ |
| Edge-to-Edge Mode | ✅ | ✅ |
| Immersive Mode | ✅ | ✅ |
| Screen Orientation Lock | ✅ | ✅ |

## Installation

### Rust (src-tauri/Cargo.toml)

```toml
[dependencies]
tauri-plugin-system-ui = { git = "https://github.com/niceplugin/tauri-plugin-system-ui" }
```

### JavaScript

```bash
npm install tauri-plugin-system-ui
```

### Register the plugin (src-tauri/src/lib.rs)

```rust
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_system_ui::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### Add permissions (src-tauri/capabilities/default.json)

```json
{
  "permissions": ["system-ui:default"]
}
```

## Usage

### TypeScript API (recommended)

```typescript
import { SystemUI } from "tauri-plugin-system-ui";

// Status Bar
await SystemUI.setStatusBarStyle("light");   // white icons (for dark backgrounds)
await SystemUI.setStatusBarStyle("dark");    // dark icons (for light backgrounds)
await SystemUI.setStatusBarVisible(false);   // hide
await SystemUI.setStatusBarVisible(true);    // show

// Navigation Bar (Android only, no-op on iOS)
await SystemUI.setNavigationBarStyle("light");
await SystemUI.setNavigationBarStyle("dark");

// Home Indicator (iOS only, no-op on Android)
await SystemUI.setHomeIndicatorAutoHidden(true);
await SystemUI.setHomeIndicatorAutoHidden(false);

// Edge-to-Edge
await SystemUI.setEdgeToEdge(true);   // content extends behind system bars
await SystemUI.setEdgeToEdge(false);  // default safe-area layout

// Immersive Mode (hides all system bars, swipe to reveal)
await SystemUI.setImmersiveMode(true);
await SystemUI.setImmersiveMode(false);

// Screen Orientation
await SystemUI.setOrientation("portrait");
await SystemUI.setOrientation("landscape");
await SystemUI.setOrientation("auto");
```

### Raw invoke API

```javascript
await window.__TAURI__.invoke('plugin:system-ui|set_status_bar_style', { style: 'dark' });
await window.__TAURI__.invoke('plugin:system-ui|set_status_bar_visible', { visible: false });
await window.__TAURI__.invoke('plugin:system-ui|set_navigation_bar_style', { style: 'light' });
await window.__TAURI__.invoke('plugin:system-ui|set_home_indicator_auto_hidden', { hidden: true });
await window.__TAURI__.invoke('plugin:system-ui|set_edge_to_edge', { enabled: true });
await window.__TAURI__.invoke('plugin:system-ui|set_immersive_mode', { enabled: true });
await window.__TAURI__.invoke('plugin:system-ui|set_orientation', { orientation: 'portrait' });
```

## API Reference

### Types

```typescript
type BarStyle = "light" | "dark";
type Orientation = "portrait" | "landscape" | "auto";
```

### Methods

| Method | Parameters | Returns | Description |
|--------|-----------|---------|-------------|
| `setStatusBarStyle` | `style: BarStyle` | `Promise<boolean>` | Set status bar content color |
| `setStatusBarVisible` | `visible: boolean` | `Promise<boolean>` | Show or hide status bar |
| `setNavigationBarStyle` | `style: BarStyle` | `Promise<boolean>` | Set navigation bar icon color |
| `setHomeIndicatorAutoHidden` | `hidden: boolean` | `Promise<boolean>` | Auto-hide home indicator (iOS) |
| `setEdgeToEdge` | `enabled: boolean` | `Promise<boolean>` | Extend content behind system bars |
| `setImmersiveMode` | `enabled: boolean` | `Promise<boolean>` | Hide all system bars |
| `setOrientation` | `orientation: Orientation` | `Promise<boolean>` | Lock screen orientation |

## Platform Details

### Android

- Uses `WindowInsetsControllerCompat` for status/navigation bar control
- Uses `WindowCompat.setDecorFitsSystemWindows()` for edge-to-edge
- Immersive mode uses `BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE`
- Orientation uses `Activity.requestedOrientation`

### iOS

- Overrides `preferredStatusBarStyle` and `prefersStatusBarHidden`
- Uses `prefersHomeIndicatorAutoHidden` for home indicator
- Uses `edgesForExtendedLayout` for edge-to-edge
- Orientation uses `UIWindowScene.requestGeometryUpdate` (iOS 16+) with fallback

## Supported Platforms

- **Android**: Full support (minSdk 24)
- **iOS**: Full support (iOS 13+)
- **Desktop**: Returns "unsupported platform" error

## License

MIT
