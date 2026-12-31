# Native desktop side buttons

Also dismiss CPU, memory and disk panels on outside mouse presses even without an activation change.

## Plan thực thi
[Plan](../plans/2026-12-31-desktop-buttons.md)

On Windows 10, enable a configurable global Ctrl + Back (left) and Ctrl + Forward (right) shortcut in Smooth. Queue one existing desktop wheel action per press on the UI thread. Keep the taskbar stationary, respect desktop boundaries and retain the existing fallback. Pass ordinary clicks, other modifier combinations and scrolling through unchanged. Consume the matching release even if Ctrl is released first. If hook setup fails, leave normal mouse input available.

Test routing, release order, repeated presses and disabled behavior. Build locally and pause only the active SwitchDesktop.ahk during the trial. Keep the script and its startup settings available for rollback.
