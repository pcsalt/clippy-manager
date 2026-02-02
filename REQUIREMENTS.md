# Clippy Manager - Requirements Document

## Overview
A lightweight, cross-platform clipboard manager.

## Core Features

### 1. Clipboard History
- Track clipboard history automatically when user copies text (Cmd+C)
- Store multiple clipboard entries
- Avoid duplicate entries (move existing to top if copied again)

### 2. System Tray Integration
- App runs in system tray
- Left-click on tray icon toggles window visibility
- Right-click shows menu with "Show Clippy" and "Quit" options
- Close button hides window to tray (does not quit app)

### 3. Cross-Platform Support
- macOS, Windows, Linux
- Installable via GitHub releases

## Global Hotkey Behavior (Critical)

The hotkey interaction should work as follows:

### Expected Flow:

```
1. User is in any application (e.g., text editor)
2. User presses and HOLDS Cmd+Shift
3. User presses V (while holding Cmd+Shift)
   → Overlay appears showing first clipboard item
   → Focus stays on the original application (overlay does NOT steal focus)

4. User releases V (while STILL holding Cmd+Shift)
   → Overlay remains visible
   → User can see the current clipboard content

5. User presses V again (while still holding Cmd+Shift)
   → Overlay cycles to the next clipboard item
   → Shows item 2 of N

6. User releases V (while still holding Cmd+Shift)
   → Overlay remains visible
   → User can see the new selection

7. User can repeat steps 5-6 to cycle through all items

8. User releases Cmd+Shift (the modifier keys)
   → Selected content is pasted into the original application
   → Overlay hides automatically
```

### Cancel Flow:
- Press Esc at any time → Hide overlay without pasting

### Key Points:
- Overlay must NOT steal focus from the original application
- Overlay must remain visible as long as Cmd+Shift are held
- Releasing V alone should NOT trigger paste
- Only releasing Cmd+Shift should trigger paste
- The paste should go to the application that was focused before the overlay appeared

## UI Requirements

### Overlay Mode (Hotkey triggered)
- Small, centered overlay (not a full window)
- Dark, semi-transparent background
- Shows only the currently selected item (not a list)
- Displays counter: "1 / 5" showing position in history
- No window decorations (no title bar, no close button)
- Always on top
- Does not appear in taskbar/dock

### Display Format:
```
┌────────────────────────────────┐
│  CLIPBOARD            1 / 5   │
│  ─────────────────────────────│
│  The copied text content...   │
└────────────────────────────────┘
```

## Permissions Required

### macOS
1. **Accessibility Permission** - Required for:
   - Simulating Cmd+V paste action
   - Auto-paste feature

2. **Input Monitoring Permission** - Required for:
   - Detecting when modifier keys (Cmd+Shift) are released
   - Global keyboard state monitoring

## Technical Challenges

### Modifier Key Detection
The main challenge is detecting when Cmd+Shift are released (not just when V is released):
- Global shortcuts only fire events for the full combination (Cmd+Shift+V)
- Need to poll keyboard state to detect when modifiers are released
- Requires Input Monitoring permission on macOS

### Focus Management
- Overlay window must not steal focus
- Paste action must target the previously focused application
- Window should be shown without calling `set_focus()`

## Current Issues to Fix

1. **Overlay blinks/disappears** - The modifier key release detection is not working correctly
2. **Focus stealing** - Need to ensure overlay doesn't take focus
3. **Paste timing** - Paste should only happen when Cmd+Shift are released, not when V is released

## Tech Stack
- **Frontend**: React, TypeScript, Vite
- **Backend**: Rust, Tauri 2
- **Key Detection**: `device_query` crate for polling keyboard state
- **Keyboard Simulation**: `enigo` crate for simulating Cmd+V paste
