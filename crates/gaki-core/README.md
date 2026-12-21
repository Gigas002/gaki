# gaki-core

gaki's domain and its IO: the Steam session and what gaki asks Steam for, the local
library, installs, Steam Cloud saves, the launch pipeline, Proton discovery and the
configuration model. It prints nothing and parses no command line; `gaki-app` builds the
use cases on it.

May depend on: `gaki-steam-cdn`, `gaki-steam-vent`, `gaki-steam-vent-proto`; restricted
libraries: `reqwest`, `serde_json`, `toml` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `auth` | The signed-in account; its secrets in a `SecretStore` (the OS keyring by default) |
| `config` | `config.toml`, `profiles/<name>.toml`, `games.toml`: loading, checking, editing in place |
| `settings` | One launch's settings, resolved from the defaults, the files and the command line |
| `core` | Where gaki's files are, the caches, the shared types and helpers |
| `compat` | Proton runtimes, and the games gaki has running |
| `infra` | Launch logs, the output relay, and the runners (Proton and Wine builds) |
| `launch` | The launch pipeline: its context, validators, stages and reports |
| `library` | The local library: installs, the backlog, collections, cloud saves, prefixes, moves |
| `steam_client` | The CM connection and the Steam calls: library, PICS, content, store, social, market |
| `web` | Steam's web endpoints: the store, reviews, news, sign-in, the CM list |

Features (each listed in [docs/FEATURES.md](../../docs/FEATURES.md)): `authentication`,
`library`, `install`, `cloud`, `collections` (the default), `versioning`, `depot`,
`workshop`, `social`, `inventory`, `market`, `store`. Without any, the crate still covers
the configuration, profiles, Proton discovery, the local library scan and the launch
pipeline.

## Tests

Unit tests beside each module, in their own temp directories; the integration tests in
`tests/` cover the launch pipeline (preflight, stage failures, the summary), DLL
providers and overrides, graphics evidence in Wine logs, runner discovery and the
examples. None reaches Steam.
