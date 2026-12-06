# The crates

Every crate of gaki, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first. The
template's `scripts/check_crates.py` (the `crates` gate) checks every manifest against the
table and the diagram below. The layers and why they exist are in
[ARCHITECTURE.md](ARCHITECTURE.md) §1 and §14; what the code doesn't follow yet is in its
§0, "Migration pending".

The crates sit at the repository root, each in the folder of its name (planned ones
included), not in `crates/`.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph l0 [Frontends: binaries]
        gaki_cli[gaki-cli]
        gaki_tui[gaki-tui]
    end
    subgraph l1 [Design system: no domain logic]
        gaki_tui_ui[gaki-tui-ui: planned]
    end
    subgraph l2 [Use cases]
        gaki_app[gaki-app: planned]
    end
    subgraph l3 [Domain and its IO]
        libgaki[libgaki]
    end
    subgraph l4 [Protocol libraries]
        gaki_steam_vent_proto[gaki-steam-vent-proto]
        gaki_steam_vent_crypto[gaki-steam-vent-crypto]
        gaki_steam_vent[gaki-steam-vent]
        gaki_steam_cdn[gaki-steam-cdn]
    end

    gaki_steam_vent --> gaki_steam_vent_crypto
    gaki_steam_vent --> gaki_steam_vent_proto
    gaki_steam_cdn --> gaki_steam_vent
    gaki_steam_cdn --> gaki_steam_vent_proto
    libgaki --> gaki_steam_cdn
    libgaki --> gaki_steam_vent
    libgaki --> gaki_steam_vent_proto
    gaki_app --> libgaki
    gaki_cli --> gaki_app
    gaki_cli --> libgaki
    gaki_tui --> gaki_app
    gaki_tui --> libgaki
    gaki_tui --> gaki_tui_ui
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `gaki-steam-vent-proto` |  |  |  |
| `gaki-steam-vent-crypto` |  |  |  |
| `gaki-steam-vent` | `gaki-steam-vent-crypto`, `gaki-steam-vent-proto` |  | `reqwest`, `serde_json` |
| `gaki-steam-cdn` | `gaki-steam-vent`, `gaki-steam-vent-proto` |  | `reqwest` |
| `libgaki` | `gaki-steam-cdn`, `gaki-steam-vent`, `gaki-steam-vent-proto` |  | `reqwest`, `serde_json`, `toml` |
| `gaki-app` | `libgaki` |  | `serde_json`, `toml` |
| `gaki-tui-ui` |  |  | `ratatui` |
| `gaki-cli` | `gaki-app`, `libgaki` |  | `clap`, `serde_json`, `tracing-subscriber` |
| `gaki-tui` | `gaki-app`, `gaki-tui-ui`, `libgaki` |  | `clap`, `image`, `ratatui`, `toml`, `tracing-subscriber` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: those its tests
  may add (`[dev-dependencies]`). Anything else is an error.
- **Restricted dependencies** are the libraries that decide a terminal, a toolkit, a
  display protocol, a command line, a file format or a backend. Each may appear only in the
  crates that list it; every other library is free to use by the rules of ARCHITECTURE.md
  §10. The restricted libraries:
  <!-- restricted:begin -->
  `clap`, `crossterm`, `dirs`, `image`, `ratatui`, `reqwest`, `serde_json`, `toml`, `tracing-subscriber`
  <!-- restricted:end -->
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Crate | Layer | Owns | Never |
| ----- | ----- | ---- | ----- |
| `gaki-steam-vent-proto` | Protocol library | Steam client protobuf messages | gaki's config or rules |
| `gaki-steam-vent-crypto` | Protocol library | Steam login cryptography: password RSA, Steam Guard TOTP, machine IDs | gaki's config or rules |
| `gaki-steam-vent` | Protocol library | Steam CM network client: discovery, login, session, RPC | gaki's config or rules |
| `gaki-steam-cdn` | Protocol library | Steam content delivery: servers, depot keys, manifests, chunks | gaki's config or rules |
| `libgaki` | Domain and its IO | Steam session and protocol, library, install, cloud, launch pipeline, Proton discovery, the config model (§16) | logging setup, a frontend's output |
| `gaki-app` (planned) | Use cases | The use cases gaki-cli and gaki-tui share: what each does with libgaki beyond reading input and showing results (§16.1), so neither copies the other | drawing, argument parsing |
| `gaki-tui-ui` (planned) | Design system | The terminal's look: `tokens/` (the theme), `atoms/`, `molecules/`, from plain values | domain types; it never depends on a workspace crate |
| `gaki-cli` | Frontend | Argument parsing, output formatting, the session daemon | Steam protocol code, shared logic |
| `gaki-tui` | Frontend | The terminal UI: the loop, keymap, screens (state, view model, view) and widgets | network or Steam code, shared logic |

**Headless first**: everything gaki does runs without a UI, so every frontend and the
tests share it and behave the same; a frontend only reads input and draws.
