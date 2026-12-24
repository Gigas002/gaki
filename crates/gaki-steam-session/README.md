# gaki-steam-session

A Steam session for any program: signing in with a password (and Steam Guard) or a QR code,
keeping the tokens in the OS keyring, signing in again with them, and noticing and replacing
a dropped connection. It is how gaki signs in, without anything of gaki's: an `App` says
which program it is, and the caller where its files go. Each program has its own login; two
of them on one account don't sign each other out.

May depend on: `gaki-steam-vent`, `gaki-steam-vent-proto`; restricted libraries: `reqwest`,
`toml` ([crates/README.md](../README.md)).

| Module | What |
| ------ | ---- |
| `account` | [`AccountStore`](src/account/mod.rs): the account file (who is signed in, no secrets) and its tokens; [`SessionState`](src/account/mod.rs) |
| `secrets` | [`SecretStore`](src/secrets/mod.rs), the port for tokens: the `Keyring` (Secret Service), or `Memory` |
| `connect` | [`Connector`](src/connect/mod.rs): finding a server, resuming with the stored token; `probe`, `revoke`, `is_closed_connection` |
| `login` | `Connector::login` and `Connector::login_qr`, and what Steam Guard asks for |
| `error` | [`Error`](src/error/mod.rs) |

Tokens are never written to a file, and are redacted in `Debug`.
