# gaki-cli

The command-line frontend: parses the arguments, runs the use cases in `gaki-app`, and
formats their results as text. It also runs the session daemon, which keeps one
signed-in Steam connection for the commands that follow. The commands are in the
[README](../../README.md) and `gaki-cli --help`.

May depend on: `gaki-app`, `gaki-core`; restricted libraries: `clap`, `serde_json`,
`tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli` | The clap definitions: every command and flag |
| `commands` | A handler per command group, calling `gaki-app` |
| `output` | Where output goes (the terminal, or the client a daemon serves), tables and colour |
| `daemon` | The session daemon and the commands it forwards |
| `logger` | Logging, over gaki-core's relay |

Features: the same as gaki-core's, each forwarding to gaki-core and `gaki-app`.

## Tests

Unit tests beside each module; the integration tests in `tests/` run the binary on a temp
config and session store (config errors, the login warning, re-authentication, the
session store). None reaches Steam or the real keyring.
