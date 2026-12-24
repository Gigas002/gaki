# gaki-steam-stats

A game's achievements and stats on Steam, read-only: what the game defines, who may set what,
and what an account has unlocked and counted. There is no way to change any of it here.

May depend on: `gaki-steam-vent`, `gaki-steam-vent-proto`; no restricted libraries
([crates/README.md](../README.md)).

| Module | What |
| ------ | ---- |
| `schema` | [`Schema`](src/schema/mod.rs): achievements (names in every language, icons, the stat and bit that hold them), stats (kind, limits, default) and their `Permission`; reads Steam's answer and the client's `UserGameStatsSchema_<appid>.bin` alike |
| `state` | [`UserStats`](src/state/mod.rs): an account's unlocks and stat values |
| `fetch` | `fetch` (schema and state), `read` (the same from an answer already there), `rarities` (localized texts and global percentages), `icon_url` |
| `error` | [`Error`](src/error/mod.rs) |
