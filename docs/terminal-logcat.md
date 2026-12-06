# Terminal and Logcat (13)

Implemented in `apps/macos` (`Features/Terminal`, `Features/Logcat`).

## Terminal

- Native per-device terminal session, command history, favorites, templates.
- Copy/paste, output search, export, font-size adjustment, clear screen.
- Command cancellation; selected device prominently displayed; warnings for arbitrary commands.

## Logcat

- Start/stop, pause/resume; filters by priority/tag/PID/package.
- Text/regex search with highlighting; export/save filtered output.
- Multiple device sessions; disconnect handling; bounded memory; redaction in exports.
