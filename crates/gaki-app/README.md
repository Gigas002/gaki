# gaki-app

gaki's use cases: what `gaki-cli` and `gaki-tui` do with gaki-core beyond reading input and
showing results. Each module takes typed arguments and returns typed results; nothing here
prints, prompts or parses flags, so the two frontends share the behaviour and differ only
in how they present it.

May depend on: `gaki-core`; restricted libraries: `serde_json`, `toml`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `auth`, `session` | Signing in and out; restoring the stored session, the web session |
| `library`, `info` | The library (owned, installed, Family-Shared); store records, DLC, depots, achievements, artwork |
| `install`, `steam` | Install, update, verify, move, remove; the backlog; pinning; keeping Steam out of the way of file edits |
| `launch`, `proton`, `shaders` | Launch targets and launching; official Proton builds; shader pre-caching |
| `config`, `doctor`, `clean` | Reading and changing the configuration; checking the host; cleaning caches |
| `cloud`, `collections` | Steam Cloud saves; library collections |
| `depot`, `workshop` | The depot browser; the Workshop |
| `social`, `store`, `market` | Friends and chat; the store; the market, inventory and wallet |
| `daemon`, `progress` | Running `gaki-cli` processes; download progress maths |

Features: the same as gaki-core's, each forwarding to it.

## Tests

Unit tests beside each module, with fakes and temp directories; no network.
