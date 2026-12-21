# gaki-tui-ui

gaki-tui's design system: the look, from plain values. It knows no game, account or
Steam type, so a screen hands it text and numbers and it draws them.

May depend on: no workspace crate; restricted libraries: `ratatui`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `tokens` | The palette, the named styles, the widget looks: a `Theme`, its defaults (Steam's dark look) and a theme file's overrides |
| `atoms` | One element each: a panel, the selection marker, a centred overlay area, the cleared area an overlay is drawn on, the empty-list row, toned text and its word wrap |
| `molecules` | Built from atoms: a confirm, a list panel, a pick list, a prompt, a text panel |

Everything takes the `Theme` to draw with; the frontend decides which one is in effect.

## Tests

Unit tests beside each module, on a test terminal.
