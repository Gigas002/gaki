# gaki-tui

The terminal UI: the library browser, its overlays, the sign-in screens and the chat. It
reads keys, runs the use cases in `gaki-app` on a worker thread, and draws with the
design system in `gaki-tui-ui`.

May depend on: `gaki-app`, `gaki-tui-ui`, `gaki-core`; restricted libraries: `clap`,
`image`, `ratatui`, `toml`, `tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `settings` | The arguments, resolved with the config into one `Settings` |
| `config`, `keymap` | `tui/config.toml`; `tui/keybinds.toml` |
| `app` | The state, the run loops, the client and the worker, the TUI's view of Steam |
| `screens` | Each screen and overlay as state and keys (`mod.rs`), `view_model/` and `view/`; the library's widgets |
| `ui` | The frame: which screens draw, and the theme in effect |
| `utils` | Errors, events, paths, images, HTTP, opening the browser |

Features: `art` (game art in the detail pane), and gaki-core's, each forwarding to gaki-core
and `gaki-app`.

## Tests

Unit tests beside each module: every view model and view on a test terminal. The
integration tests in `tests/` drive whole views, the keymap, themes and the worker on a
test terminal; none reaches Steam.
