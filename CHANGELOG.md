# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.1] - 2026-12-24

### Added

- `gaki-steam-session`: signing in to Steam, token storage and reconnecting as a crate of its
  own, for any program.
- `gaki-steam-stats`: a game's achievements and stats, read-only, with who may set them.

### Changed

- `gaki-core` signs in and reads achievements through the two new crates;
  `revoke_refresh_token` takes a `SecretString`, `is_closed_connection_text` is
  `gaki_steam_session::is_closed_connection`, and `web::cm_list` is gone.
- The keyring store (`zbus-secret-service-keyring-store` 2) comes from crates.io instead of a
  fork, with the same code.

### Fixed

- An achievement whose unlock time Steam doesn't know shows as unlocked, not locked.
- A malformed achievement schema can no longer crash gaki by overflowing the stack.

## [0.3.0] - 2026-12-22

### Changed

- The crates moved into `crates/`, each in the folder of its name.
- **Breaking**: `libgaki` is now `gaki-core` (Rust path `gaki_core`); depend
  on `gaki-core` instead.
- Tags no longer publish to crates.io for now: a release is on GitHub only.
- lzma-rust2 0.27 (VZ chunk decoding unchanged; its fixes are in the multi-threaded
  encoders) and itertools 0.16.

## [0.2.0] - 2026-12-08

### Changed

- Dependencies updated to their latest compatible versions; dependabot groups its updates
  into one weekly pull request.
- TLS uses rustls's default `aws-lc-rs` crypto provider (with post-quantum key exchange)
  instead of `ring`, and `install_crypto_provider` is removed from `gaki-steam-vent` and
  `libgaki` (DECISIONS.md).
- `libgaki`: the use cases (`ops`) are a crate of their own, `gaki-app` (`libgaki::ops::x`
  is `gaki_app::x`); the logging set-up (`infra::logging::cli`) moved into gaki-cli;
  `web::fetch` and `web::protondb` are new.
- Release binaries are built stripped of symbols.

### Fixed

- `gaki-steam-cdn` ships steam-cdn's Apache-2.0 license text (`LICENSE-APACHE`) again, as
  the license asks of a modified copy; it was removed by mistake.
- gaki-tui: the detail pane says "No game selected" in full; the label column cut it short.
- gaki-steam-vent: a failure to create the token store's directory says "error while creating
  directory"; the verb was missing.
- libgaki: a launch no longer panics when the system clock is set before 1970.
- gaki-tui: a downgrade that crashes no longer takes the Versions overlay's next draw down
  with it.

### Security

- gaki-cli: text from Steam (names, chat, reviews) can no longer send escape sequences to the
  terminal: only colours, newlines, tabs and carriage returns get through.
