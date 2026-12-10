---
title: The system
---

# The system: taskbar, sounds, tray and notifications

Status: 2026-12-10, against ProAnima Brand 2.13 (area `system`, rules `sys-*`).

What Signal Lab tells the operating system about its work, and what it leaves out on
purpose. The code is `src/lib/system.tsx` (`SystemSignals`, mounted once in the shell).

## What it does {#does}

| Rule | In Signal Lab |
|---|---|
| `sys-overlay` (progress) | While an experiment runs, the taskbar button of the desktop app shows a moving bar (`setProgressBar`, indeterminate: a run has no known length). |
| `sys-overlay` (state), `sys-state-when` | A run that ends while the window is not in front puts its mark on the taskbar button: `error` for a failure, `live` for a pass, which goes after 3 s. Back in front, the mark goes. The marks are the brand's `icons/status/overlay/<state>.svg` (copied to `src/brand/status/`), drawn by the webview and handed to the shell as raw pixels, so the shell needs no image decoder (Tauri's `image-ico` would add four crates). |
| `sys-snd-voice`, `sys-snd-classes` | The same moment plays the brand's `success` or `error` (`src/brand/pa-sound.js`, the brand's recipes, rendered in the webview: nothing to download). They are signals: the outcome of what ran without a look. A run watched in the window makes no sound. |
| `sys-snd-visible` | Each sound repeats what the timeline and the console show; with the sound off nothing is lost. |
| `sys-snd-rate` | `pa-sound.js` plays one signal at most every 2 s. |
| Setting | `sound.signals` (the studio's key), on by default, in Settings → General: *Sound signals*. Signal Lab has no interface sounds, so `sound.effects` is not offered. |

## What it does not do, and why {#not}

- **No tray icon (`sys-tray`, `sys-state`).** Signal Lab is a window you work in; it does
  not run in the background when the window is closed (closing it ends its jobs), so a
  tray icon would only repeat the taskbar button. The brand's marks for Signal Lab are
  there (`icons/products/tray/signal-lab/`) if that changes: a tray needs Tauri's
  `tray-icon` feature, a new dependency to weigh (`sec-dep-new`).
- **No system notifications (`sys-ntf-*`).** The one moment that would deserve one, a
  long run ending while you look elsewhere, is already said by the taskbar mark and the
  signal. A notification needs `tauri-plugin-notification`, a new dependency, the
  permission flow of `sys-ntf-permission` and the `notifications` setting; that is a
  decision, not a detail.
- **No number on the button (`sys-badge`).** Nothing in Signal Lab waits for a person.
- **The server's page** (a web console, `sys-tab`) does not yet show the run's state in
  its tab's title and icon (`dist/web/pa-status.js`).
- Phone rules (`sys-haptic`, `sys-edge-*`) do not apply to a desktop app.
