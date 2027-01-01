# LOCK IN

Native desktop rewrite of the old OBS todo / pomodoro / tracker dashboard.
Two skins: the 1998 Valve-site `classic` look (default) and a flat dark `mono`
skin with sidebar navigation, cards and Inter. No web view, no Python server,
no GTK/WebKit shell.

- Rust + `eframe`/`egui` (OpenGL), one binary.
- SQLite via `rusqlite`, same `todo.db` schema as the Python version.
- Render on demand: 0% idle CPU; timer wakes four times a second only while running.
- Timer keeps running while the window is hidden; system notifications on phase end.

## Build

```sh
cargo build --release -p lockin
./target/release/lockin
```

Database resolution, first match wins:

1. `--db PATH`
2. `$LOCKIN_DB`
3. `~/projects/obs-todo/todo.db` if present
4. `$XDG_DATA_HOME/lockin/todo.db`

## Shortcuts

| key | action |
|---|---|
| `Ctrl+1..5` | tasks / tracker / timer / summary / log |
| `Space` | start / pause timer |
| `Ctrl+W` | hide to background |
| `Ctrl+Q` | quit |
| `Ctrl+T` | toggle interface (`classic` / `mono`) |
| right click task | state menu |

## Interfaces

Switch live from **Settings → Interface**, the command palette
("toggle interface", `Ctrl+K`) or `Ctrl+T`. The choice is stored as
`ui_theme = classic | mono` in the existing settings table; `classic` is the
default and keeps its 1998 layout, colours, fonts and spacing. The classic
settings view gains only the toggle row; in `mono` the toggle is the segmented
control in Settings → Appearance.

The `mono` skin follows [issue #3](https://github.com/dosedaf/lock-tf-in/issues/3):
refined 4.4 Focus hero bento layout on **Tonal 02 Mono** — pure black canvas,
flat `#030304` borderless/shadowless cards separated by gaps and faint
hairlines, Inter (Regular/Medium/SemiBold/Bold, OFL-1.1), 50px borderless icon
rail with a glowing active tick, Focus hero with ring and today light, blurred
procedural cover card with editable quote + inline day note, borderless Tasks,
two-up Tracker with dashed Add group, single-column Summary (stats, full-width
heatmap, top categories, hidden export popover), single-column Log with modal
entry/import, and single-column Settings. Focus/Timer settings live behind the
card gear in a modal. Original mono mock: `design/mono-skin-mock.html` (review
only, not part of the build).

Closing the window hides it; launching the binary again raises the running instance.
No autostart is installed.

## Layout

```
crates/core   domain + SQLite + pomodoro state machine + PNG cards + tracker/summary
crates/app    native egui UI, theme, views, mono skin (mono.rs legacy, monov2.rs)
assets        ceramic.gif, arrow.gif, Liberation Sans, Inter, icon
packaging     desktop entry for installing later
```

The original `server.py`, `desktop/lockin-app.py` and the systemd unit are still
in the repo as the fallback reference. They are not used by the native app.
