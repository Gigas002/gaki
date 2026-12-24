# Decisions

Why gaki is the way it is. One entry per decision: dependencies above all
(ARCHITECTURE.md §10.2), but also layouts, formats and trade-offs a newcomer would
question. Newest last. When a decision is reversed, add a new entry and point the old one
to it; don't delete history.

Format:

```markdown
## <YYYY-MM-DD> <short title>

**Decision**: <what>. **Why**: <the reason, the constraint>. **Alternatives**: <what else
was considered, and why not>. **Cost**: <weight, binary size, lock-in>, if any.
```

---

## 2026-12-05 The target architecture, from the rust template

### Layers and crate rules

**Decision** (the user, through the QA selector): gaki follows the rust template's layers
(ARCHITECTURE.md §1.1): the frontends share their use cases through `gaki-app`, over
`libgaki`, because several frontends would otherwise each carry a copy; the look is the
design system `gaki-tui-ui`. The crate rules are [CRATES.md](../crates/README.md), checked by the
template's `scripts/check_crates.py`; the crates stay at the repository root and keep
their names. **Why**: the frontends only read input and draw, so behaviour is the same
everywhere and tested without a UI; the compiler enforces the boundaries.
**Alternatives**: moving every crate into `crates/` (path churn for CI and packaging), a
use-case crate in every repository (busywork for one frontend). **Cost**: the refactor in
ARCHITECTURE.md §0.

### UI: design system, screens as state + view model + view

**Decision** (the user): the UI's look lives in its own design system crate (tokens, atoms,
molecules; plain values, no domain), and each screen is state, a pure view model and a pure
view; widgets are props and render (ARCHITECTURE.md §4.1). **Why**: what a screen says is
tested without a terminal, its layout from a view model built by hand; the look is set in
one place. **Alternatives**: a design-system module inside the frontend (nothing stops
domain types leaking in), draw functions reading state directly (every test through the
screen).

### Fakes at ports, no mock library

**Decision**: what tests can't use for real (time, input, a terminal, a service) sits behind
a port with a hand-written fake (ARCHITECTURE.md §7.7). **Why**: mocks pin how code works
inside and break on every refactor; fakes are asserted on results.

### Questions through the QA selector, up front

**Decision** (the user): agents ask every open question before a job, in the question
selector, each option with its pros and cons, the recommended one first (AGENTS.md rule
9); a point enters the docs only once agreed there (rule 12). **Why**: the user decides
what matters once, with the trade-offs in view, instead of finding a guess in the code.

### Dependabot: one grouped pull request

**Decision** (the user): dependabot groups every Cargo update, majors included, into one
weekly pull request, and every GitHub Actions update into another. **Why**: one pull
request a week to review, and the lockfile moves as a whole. **Alternatives**: majors in
pull requests of their own (more pull requests). **Cost**: a major that breaks the build
holds the whole group until it's fixed in that pull request.

## 2026-12-06 A changelog from here on

**Decision**: `CHANGELOG.md` (Keep a Changelog) starts with the refactor, under
`## [Unreleased]`; 0.1.0's changes are not written back into it. **Why**: ARCHITECTURE.md
§12 asks every user-visible change for a line, and gaki had no changelog; 0.1.0's notes are
its release on GitHub. **Alternatives**: rebuilding 0.1.0's entries from `git log` (a
guess at what users noticed).

## 2026-12-06 TLS stays on ring despite rustls' deprecation

**Decision**: rustls 0.23.48 deprecates `crypto::ring::default_provider` because ring has
no post-quantum key exchange; `gaki_steam_vent::install_crypto_provider` keeps it, allowing
the warning at that one call. **Why**: the bundled provider with post-quantum key exchange
is AWS-LC, a C library that needs cmake and is the slowest crate in the build, which gaki
avoided on purpose (the comments on `reqwest` and `rustls` in `Cargo.toml`).
**Alternatives**: AWS-LC (slow build, C toolchain), a third-party pure-Rust provider (less
audited). **Cost**: the connections use classical X25519 key exchange. Unlike a download
tool, gaki sends Steam refresh tokens, which last months, so recorded traffic decrypted by
a future quantum computer would expose a token that may still be valid. Revisit when ring
gains ML-KEM or rustls 0.24 ships, or sooner if the user prefers AWS-LC. Reversed on
2026-12-07 ("TLS switches from ring to AWS-LC").

## 2026-12-06 Logging set-up in gaki-cli, the relay in libgaki

**Decision**: the subscriber set-up for the CLI and the daemon (`init_cli_logging`,
`init_daemon_logging`, the relay layers and filters, the `--log` check) moves from
`libgaki::infra::logging::cli` to `gaki-cli/src/logger/`; `tracing-subscriber` joins
gaki-cli's row in CRATES.md and leaves libgaki. libgaki keeps the relay
(`infra::logging::relay`): a launched game's output and a forwarded request's output go
through it from deep inside libgaki, and its writers are plain `io::Write` types that
gaki-cli hands to its layers. **Why**: setting up logging is a binary's job (CRATES.md:
libgaki never sets up logging), and CRATES.md lists `tracing-subscriber` for gaki-tui only,
though gaki-cli needs it too. **Alternatives**: the relay in gaki-cli too (libgaki would
need a port for every child process it starts).

## 2026-12-06 Web fetches in libgaki

**Decision**: gaki-tui's GETs (artwork, ProtonDB's summary) go through
`libgaki::web::fetch::Fetcher` and `libgaki::web::protondb`; gaki-tui drops `reqwest` and
`serde_json`, and gaki-cli reaches chat events through `libgaki`'s social use cases
instead of `gaki-steam-vent`. **Why**: CRATES.md restricts both libraries and the protocol
crate to the layers below the frontends. **Alternatives**: gaki-app (CRATES.md doesn't
allow it `reqwest`; a fetch is IO, libgaki's job).

## 2026-12-06 The theme's tokens and file shape in gaki-tui-ui

**Decision**: `gaki-tui-ui::tokens` holds the palette, the styles, the widget looks and
`Theme`, and also the shape of a theme file's changes (`ThemeFile`, serde types) with
`Theme::from_file`; gaki-tui reads the file's text with `toml` (`settings::theme`) and
keeps the installed theme and an accessor per style (`ui::theme::dim()`, …), which draw
through the design system's atoms and molecules. **Why**: what a theme may change is part
of the theme, and moving the shape alone keeps every message about a broken theme file
exactly as it was; `toml` stays in the frontend (CRATES.md). The accessors keep the 500
call sites as they were. **Alternatives**: the file's shape in gaki-tui (it would repeat
every palette and style name), passing the theme down every draw call (no gain while one
theme is in effect per process).

## 2026-12-06 The TUI's clock in the Browser

**Decision**: the library loop owns the `Clock` (`app::clock`) and hands it to the
`Browser` (`Browser::set_clock`; the system's by default), which reads it where its
screens need the time (the installs overlay's refresh); the marquee and the art's idle
wait take the time from the loop. **Why**: no screen reads the system clock, so tests
move a `ManualClock` instead of sleeping (ARCHITECTURE.md §7.7), and `Browser::new`
keeps its one argument for its many callers. **Alternatives**: passing `now` into every
key handler (most never need it).

## 2026-12-06 View models name styles with `Tone`

**Decision**: a view model says how a piece of text reads with `gaki_tui_ui::tokens::Tone`
(one variant per named style, plus `Plain`), in `atoms::text::Seg`; the view draws it in
the theme's style of that name (`Styles::of`). **Why**: view models stay plain values,
compared in tests without a theme, and the look stays in the tokens (ARCHITECTURE.md
§4.1). **Alternatives**: `ratatui::style::Style` in view models (ties them to the active
theme, so a test can't say "dimmed"); a struct per screen naming each part (much more code
for the many list overlays).

## 2026-12-06 Screen keys in the screen

**Decision**: each overlay's keys move from `app::keys::overlays` to its screen's
`key(...)`; the dispatcher keeps only the order in which open overlays take a key.
`screens::common` and `screens::own` are the shared keymap lookups. The screens' state
methods (open, close, scroll) move with them out of `app::browser`; the fields stay on
the `Browser`, which the screens share. **Why**: a screen's state and keys sit together
(ARCHITECTURE.md §4.1) without changing which overlay takes a key first.

## 2026-12-06 Workspace lints, crate by crate

**Decision**: `missing_docs` warns and `unsafe_code` is denied in `[workspace.lints]`;
each crate inherits them once its public items are documented, so the gates pass at
every step. `unsafe_code` is allowed at its sites only: the proxy variables set before
the runtime starts (`libgaki::core::net`), `setsid` between fork and exec
(`libgaki::core::utils`), and the tests that point `XDG_CACHE_HOME` at a temp dir.
`gaki_steam_vent::EResult` allows `missing_docs`: its variants mirror Steam's EResult
table, a name and number each, which a doc line per code would only repeat. **Why**: the
template's rules (ARCHITECTURE.md), as in the other repositories. **Alternatives**: one
commit for every crate (too large to review); documenting each EResult code.

## 2026-12-07 Tests wait on events, not time

**Decision**: no test sleeps to wait or asserts on measured time (ARCHITECTURE.md §7.2).
The async tests whose tasks must run first (steam-vent's connection and message filter,
the launch summary) run on tokio's paused clock (`start_paused`), where a sleep returns
only once the runtime is idle. The launch pipeline times its stages with
`tokio::time::Instant`, the real clock in a running program, so the summary's test
checks an exact 10 ms stage on the paused one. Tests waiting for a thread wait for what
it leaves behind: the job's result (`job::wait`), the relay's pumps letting go of the
sink, the daemon's socket (or its exit). The rate tracker's test gives `sample_at` its
instants. Two tests keep a lower bound on real time, which a slow machine can only
satisfy sooner: `wait_until` gives up no earlier than its timeout, and a short
`Retry-After` is slept once. **Why**: a test that measures time or sleeps to wait fails
on a loaded machine. **Alternatives**: a `Clock` port in libgaki's pipeline (tokio's
clock already is one, and the pipeline runs on tokio); pausing the clock for the
`Retry-After` test (it talks to a local HTTP server, and a paused clock would fire the
client's timeouts while it waits).

## 2026-12-07 The TUI's cache follows a set config directory

**Decision**: gaki-tui's cache directory is under libgaki's `data_dir()`, which is the
cache directory unless a config directory was set with `set_config_dir`. The binary never
sets one, so nothing moves for users; the tests set one and their cache goes with it.
**Why**: the tests pointed `XDG_CACHE_HOME` at their directory with `std::env::set_var`,
which is unsound while other test threads read the environment; it was the last `unsafe`
in gaki-tui's tests (the allowed sites in "Workspace lints, crate by crate" are now
libgaki's two).

## 2026-12-07 Version 0.2.0 after the architecture refactor's audit

**Decision**: the audit ends with the version bump docs/agents/AUDIT.md §7 asks for:
0.1.0 → 0.2.0, a minor bump, since the refactor changed libgaki's API (its operations moved
to gaki-app). No tag and no release: that waits for the owner.
**Why**: the unreleased changes are breaking for libgaki's users, and before 1.0 a breaking
change bumps the minor version (RELEASE.md).

## 2026-12-07 TLS switches from ring to AWS-LC

**Decision** (the user): TLS moves off `ring` to rustls's default `aws-lc-rs` provider
(`reqwest` feature `rustls`, `rustls = "0.23"` with default features including
`prefer-post-quantum`), reversing the 2026-12-06 entry. `install_crypto_provider` and its
call sites are removed because `reqwest` and `rustls` now select `aws-lc-rs` automatically.
**Why**: `rustls` 0.23.48 deprecates `ring` because it lacks post-quantum key exchange,
and gaki transmits long-lived Steam refresh tokens; using rustls's default provider avoids
carrying a deprecated provider and the manual provider-installation plumbing.
**Alternatives**: keeping `ring` (`#[allow(deprecated)]`, classical X25519 only); keeping
`reqwest`'s `rustls-no-provider` with an explicit `aws_lc_rs` install (keeps `quinn`'s
uncompiled optional entries out of `Cargo.lock`, at the cost of keeping
`install_crypto_provider` across every HTTP/TLS call site).
**Cost**: clean builds compile `aws-lc-sys` (C library, needs cmake and a C toolchain) and
take longer; `.cargo/config.toml` sets `AWS_LC_SYS_USE_SYSTEM = "0"` (overridable) so
`aws-lc-sys` builds its bundled static copy instead of auto-detecting a cohabiting system
`/usr/lib/aws-lc/libcrypto.so` that collides with OpenSSL's `/usr/lib/libcrypto.so` when
`libdbus-sys` puts `-L/usr/lib` ahead of it. `reqwest`'s `rustls` feature also leaves
uncompiled optional `quinn`/`ring` entries in `Cargo.lock` via `quinn?/rustls-aws-lc-rs`
(never built unless `http3` is enabled).

## 2026-12-21 Quick gate per commit, all gates before a push

**Decision**: every commit passes `scripts/gates.sh quick` (formatting, clippy and tests at
the default level); the full `scripts/gates.sh` runs once, before a push and before an
agent reports a job done (AGENTS.md rule 1, ARCHITECTURE.md §11). **Why**: the full run
builds clippy and the tests three times, too slow for small commits; the quick gate still
keeps each commit building and passing its tests, so commits can be cherry-picked and
bisected. **Alternatives**: the full gates on every commit (slow, and it pushes towards
bigger commits); only `cargo check` and fmt per commit (a commit with a failing test can
land). **Cost**: a failure at another feature level, in the docs or in `cargo deny` shows
up at the end of a job instead of at the commit that caused it.

## 2026-12-21 `cargo update` at the start of every job

**Decision**: every job starts with `cargo update`; a changed `Cargo.lock` passes the quick
gate and is committed on its own, `chore: bump deps`, before any other change (AGENTS.md
rule 7, WORKFLOW.md phase 0). **Why**: the work is built and tested against current
dependencies, and the bump can be cherry-picked or reverted apart from the work.
**Alternatives**: updating once before a push (the work was tested against stale
dependencies; a break shows up late); folding the lock into the first change (unrelated
churn in that commit). **Cost**: one more commit in most jobs.

## 2026-12-21 Manual upgrades weighed, never silent

**Decision**: after `cargo update`, agents check what it could not apply (new majors) and
new APIs of updated crates; each that would improve the project goes to the user in the QA
selector with its pros, cons and price, and is done only if picked (AGENTS.md rule 7,
WORKFLOW.md phase 0). **Why**: a major upgrade can remove code or speed things up, but it
can also break an interface or raise the MSRV; the user decides with the trade-off in
front of them. **Alternatives**: waiting for dependabot's weekly pull request (no
assessment of what the upgrade buys); upgrading majors without asking (surprise breakage).
**Cost**: one more question in jobs where an upgrade is worth it.

## 2026-12-21 Smallest commits, one changelog commit per job

**Decision**: each commit is the smallest change that stands on its own (builds, passes the
quick gate, carries its tests and the docs it makes true); CHANGELOG lines are written
together in one `docs: update changelog` commit before a push (AGENTS.md rule 2,
WORKFLOW.md § Commits). **Why**: small commits can be cherry-picked onto other branches and
reverted alone; a CHANGELOG line in each commit makes nearly every cherry-pick conflict on
`CHANGELOG.md`. **Alternatives**: the changelog line in each commit (complete commits, but
conflicting cherry-picks); tests, code and docs in separate commits (a fix could be picked
without its regression test, and a test-only commit fails on its own). **Cost**: a
cherry-picked change needs its changelog line picked or written by hand.

## 2026-12-21 The user picks the branch

**Decision**: agents always ask, in the QA selector, which branch a change goes into (a new
branch, the current one, or another), even when nothing else is open (AGENTS.md rule 9).
**Why**: where a change lands (a pull request, a release branch, straight onto the default
branch) is the user's decision, and a wrong guess means moving commits around.
**Alternatives**: always a new `feat/`/`fix/` branch (wrong when the user works on one
branch, or wants the change on an existing one). **Cost**: one question in every job.

## 2026-12-21 Skills in `.agents/skills`, linked for Claude Code

**Decision**: the skills live in `.agents/skills/`, which Codex and Antigravity read; the
symbolic link `.claude/skills` points there for Claude Code, which reads only
`.claude/skills/`. **Why**: one copy of each skill for every agent; the vendor-neutral path
is read by two of the three without help. **Alternatives**: a copy per agent (they drift
apart); `.claude/skills` as the real directory and `.agents/skills` as the link (the same,
with the link on the side of the agents that read the shared path). **Cost**: a Windows
clone without symbolic links enabled (`core.symlinks`) gets a text file instead of the
link, and Claude Code finds no skills there.

## 2026-12-21 One `AGENTS.md` for every coding agent

**Decision**: `AGENTS.md` holds the instructions for every agent, with a table of what
each one reads, where its skills are and which tool is its QA selector (Claude Code
`AskUserQuestion`, Codex `request_user_input`, Antigravity `ask_question`), and how to
ask without one. `CLAUDE.md` only imports it (`@AGENTS.md`), because Claude Code reads
`AGENTS.md` itself only when there is no `CLAUDE.md`. **Why**: Codex, Antigravity and most
other agents read `AGENTS.md`; one file means no two agents follow different rules
(AGENTS.md rule 12). Procedures stay in `docs/agents/` and the skills, so `AGENTS.md`
stays short, well under Codex's 32 KiB and Antigravity's 24 KB per-file limits.
**Alternatives**: a file per agent (`CLAUDE.md`, `GEMINI.md`, ...) with copied rules
(they drift apart); a symbolic link `CLAUDE.md` → `AGENTS.md` (no place for lines only
Claude Code needs, and Claude Code's editing tools refuse to write through it).

## 2026-12-21 Crates in `crates/`

**Decision**: the crates sit in `crates/`, each in the folder of its name, as in the
template; they were at the repository root. **Why**: the user asked for it: the root keeps
the workspace, docs and scripts apart from the crates, and the layout matches the
template's other projects. **Alternatives**: the crates at the root (the old layout).

## 2026-12-21 `libgaki` is `gaki-core`

**Decision**: the domain crate is `gaki-core` (folder `crates/gaki-core`, Rust path
`gaki_core`), the template's name for it, instead of `libgaki`. **Why**: the user chose
the template's names for this project. `libgaki` was never on crates.io, so nothing is
left behind. **Alternatives**: keep `libgaki` (no rename for dependents, but unlike the
template).

## 2026-12-21 crates.io publishing off for now

**Decision**: `deploy.yml`'s crates.io job is commented out; a tag makes the GitHub
release only. **Why**: the user stopped crates.io publishing until they decide what
happens there to the renamed crates. **Alternatives**: keep publishing (it would publish
the new names before that decision).

## 2026-12-21 The crate rules in `crates/README.md`

**Decision**: the crate rules (the graph, what each crate may depend on, who owns what)
moved from `docs/CRATES.md` to `crates/README.md`, where the template keeps them.
**Why**: the user asked for a README at the `crates/` level, as in the way* projects; the
rules are what that README says, so one file holds them. **Alternatives**: keep
`docs/CRATES.md` and add a short `crates/README.md` pointing to it (two files to keep in
step).

## 2026-12-22 Requirements name the major only

**Decision** (the user): dependency requirements in the `Cargo.toml` files name the major
only: `"1.2.3"` and `"1.2"` become `"1"`; before 1.0 the minor (`"0.32"`); `0.0.z`
requirements and those with an operator (`=`, `~`, ranges) are unchanged. **Why**: the
user's choice: an update within a major changes only `Cargo.lock`, which keeps the exact
versions; the manifests change for a new major. **Alternatives**: full `x.y.z`
requirements (every update edits the manifests). **Cost**: the manifests no longer state
the lowest version the code works with; a minimal-versions resolution could pick a release
without an API the code uses.

## 2026-12-24 Sessions and stats as crates of their own

### `gaki-steam-session` and `gaki-steam-stats`

**Decision** (the user): signing in, token storage and reconnecting move from gaki-core into
`gaki-steam-session`; reading achievements and stats into `gaki-steam-stats`. gaki-core uses
both and keeps what is gaki's: where its files are, the old `session.json`, offline mode. A
program names itself with an `App` (keyring service, device name, the login command its
messages name), so another one signs in on its own and never touches gaki's login.
**Why**: other programs, cheevo first, need a Steam session and a game's achievements
without gaki's config, library and installs. **Alternatives**: depending on gaki-core (its
paths, keyring items and dependencies come along), a copy in each program (two token stores
to keep safe). **Cost**: two crates more to build and document.

### Stats are read-only here

**Decision** (the user): `gaki-steam-stats` reads schemas, permissions, unlocks and values,
and has no way to set any. **Why**: gaki never sets achievements or stats
([STEAM-RULES.md](STEAM-RULES.md)); a crate that can't is easier to trust than a rule.
**Alternatives**: a write behind a feature (one flag away from breaking the rule).

### The schema's nesting is checked before it is parsed

**Decision**: `Schema::parse` walks the binary KeyValues once without recursing and refuses
more than 32 levels. **Why**: `steam-vdf-parser` recurses once per level, and a run of zero
bytes opens a level every two; the thread with a 16 MiB stack that gaki-core parsed on still
overflowed, which aborts the process. **Alternatives**: a larger stack (moves the limit), a
parser of our own (more code than the check).
