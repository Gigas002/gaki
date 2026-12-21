# gaki-cli

`gaki-cli` is gaki's command-line client: log in, manage your library, install
and update games, sync Steam Cloud saves, and launch titles natively or through
Proton, from a terminal. `gaki-cli --help` lists every command, and
`gaki-cli <command> --help` explains one.

Some commands need a Cargo feature that default builds leave out (`store`,
`social`, `market`, ...). [FEATURES.md](FEATURES.md) says which, and
`gaki-cli --help` lists only the commands your build has.

`steam status` and `doctor` color their states (green in place, yellow
worth a look, red wrong) when they print to a terminal; set `NO_COLOR` to
turn that off. Piped output is always plain.

## Commands

A game can be named by its app id, or by the `name` alias its
[`games.toml`](CONFIG.md#gamestoml) entry gives it.

### Account

```bash
gaki-cli login                        # sign in (prompts for the password and Steam Guard)
gaki-cli login --qr --timeout 120     # scan a QR code with the Steam Mobile app; give up after 120 s
gaki-cli logout                       # revoke the token at Steam and clear the stored session
gaki-cli account                      # show account details
```

### Library

```bash
gaki-cli list                         # your library, with playtime and last-played date
gaki-cli list --sort playtime         # most played first (also: recent, name)
gaki-cli list --installed             # only installed games
gaki-cli list --search elden          # filter by name
gaki-cli list --online                # add an ONLINE column (needs-connection heuristic)
gaki-cli list --check-updates         # compare installed manifests with Steam's
gaki-cli info 690830                  # details: description, release, reviews, tags, DLC
gaki-cli info 690830 --extended       # + requirements, Metacritic, genres, categories
gaki-cli info 690830 --country DE     # quote the price for a region
gaki-cli dlc 690830                   # a game's DLC, with ownership and install status
gaki-cli drm 690830                   # verify DRM and ownership tickets headlessly
gaki-cli achievements 620             # your achievements for a game (unlock state, rarity)
gaki-cli image 1245620                # fetch cover art to the cache (prints the path)
gaki-cli image 1245620 -o cover.jpg   # save artwork to a file
gaki-cli image 1245620 --list --probe # every store asset URL, HEAD-checked
gaki-cli depots 1245620               # list depots
gaki-cli launch-options 1245620       # Steam launch configs (exe, args, platform)
gaki-cli libraries                    # library folders (Steam's and gaki's layout), games, free space; * marks steam_library
gaki-cli libraries use 2              # install into library 2 from now on (or give a folder)
```

### Sharing the library with the Steam client

```bash
gaki-cli steam status                       # where Steam's library, caches and logs are
gaki-cli steam relocate --dry-run           # what would move
gaki-cli steam relocate                     # Steam's library into steam_library, in its layout
gaki-cli steam relocate --layout steam      # ... as steam_library/steamapps
gaki-cli steam relocate --undo              # everything back into Steam's folder
```

`steam relocate` moves the Steam client's library into `steam_library`, so
gaki and Steam install, update and launch the same games, and moves its
caches to `$XDG_CACHE_HOME/steam` and its logs to `$XDG_STATE_HOME/steam`.
Each leaves a symlink in Steam's folder, which keeps only the client and its
`config/`.

The library takes `--layout gaki` (the default unless `steam_library` already
has Steam's layout) or `--layout steam`:

- **gaki**: the games directly in `steam_library`, the records (appmanifests,
  `compatdata/` prefixes, `workshop/`) in gaki's records directory
  (`$XDG_STATE_HOME/gaki/libraries/<escaped path>/`). Steam's `steamapps`
  links to the records, whose `common` links back to `steam_library`.
  Folders in `steam_library` that aren't Steam's games stay as they are.
  It needs a `steam_library` path of only letters, digits, `_` and `/`:
  the records directory's name escapes anything else with a `\`, which
  Steam reads as a folder separator. Otherwise the default is Steam's
  layout, and `--layout gaki` is refused.
- **steam**: `steam_library/steamapps/`, which Steam's `steamapps` links to.

Running it again with the other layout converts the library; running it
after `steam_library` changed moves the library there. It follows the links
any earlier run left, including `sruman steam relocate`'s, so a library moved
that way moves on to `steam_library`. Before changing anything it lists what
will move and asks (`-y` doesn't); it stops when a game or file would land on
another, when Steam runs, or when a process uses a file that would move. A
run cut short is finished by running it again. `--undo` puts everything back:
from a gaki-layout library it takes only the games the records name.

### One prefix for Steam's games (experimental)

```bash
gaki-cli steam relocate --prefix proton_cachyos -n   # what would change
gaki-cli steam relocate --prefix proton_cachyos      # Steam's games share that profile's prefix
gaki-cli steam relocate --replace-prefixes           # ... also games with their own (steam_prefix set)
gaki-cli steam relocate --own-prefixes               # every game its own prefix again
gaki-cli steam status                                # which prefix each game has
```

Needs `experimental = true`. The Steam client makes a Proton prefix for
every Windows game (`compatdata/<app id>`). With `--prefix <profile>`, or
`steam_prefix = "<profile>"` in `config.toml`, `steam relocate` makes Steam
use the prefix of a `proton` profile instead, the one gaki's own launches
use:

- the game's `compatdata/<app id>` becomes a symlink to the profile's
  prefix;
- the game's compatibility tool in Steam becomes the profile's Proton build
  (Steam's name for it, from the build's `compatibilitytool.vdf`, or
  `proton_experimental`). Proton converts a prefix to the build that runs it,
  so games on different builds would convert the shared prefix back and
  forth. A build Steam has no name for is refused.

Per game, the game's `profile` in `games.toml` wins when it's a `proton`
profile, the same as for gaki's own launches: one with a `prefix` shares
that prefix instead, one without keeps the game's own prefix (and gives a
shared one back).

It covers the installed games Steam runs through Proton: those with a
compatibility tool set, and those whose install has Windows executables and
no Linux ones. A game's own prefix may hold its saves, so it's left alone
(and listed) unless `--replace-prefixes` moves it into
`$XDG_STATE_HOME/gaki/shared-prefix/prefixes/`; nothing is deleted. gaki
remembers the games it linked and the tool each had; only those are ever
unlinked. `--own-prefixes`, a game's profile without a `prefix`, and
`--undo` give a game its own prefix back (the one moved aside, if any) and
its tool. A game installed later gets its own prefix on its first launch:
run `steam relocate` again. Steam must not be running; a copy of
`config.vdf` is kept as `config.vdf.gaki-backup` before it changes.

`steam status` lists each game Steam runs through Proton with its prefix
(its own, none yet, or shared and with which profile) and its tool.

What was checked with the Steam client: launching keeps the link and runs
the game in the shared prefix with the profile's build; uninstalling a game
deletes a real `compatdata/<app id>` but leaves a link, and the shared
prefix, alone; the tools survive Steam quitting. gaki's own `uninstall
--delete-prefix` and `move` also treat the link as a link. Games in one
prefix share its registry, its installed redistributables and its
`wineserver`, so two games running at once must use the same build (they
do, from the tool above), and a game that breaks a prefix breaks it for all.

### Moving a library to another machine

```bash
gaki-cli library export library.toml          # the installed games, as [[game]] entries
gaki-cli library export library.toml --all    # every game in the library
gaki-cli library export                       # print it instead
gaki-cli library import library.toml --dry-run  # what would be installed and skipped
gaki-cli library import library.toml          # install what isn't installed yet
gaki-cli library import library.toml --library /mnt/games/SteamLibrary
```

An entry holds the `app_id`, the `name`, the installed `platform` and a beta
`branch`; only `app_id` is required
([`examples/library.toml`](../examples/library.toml)). `import` skips games
that are installed or not in this account's library. It queues the rest in
the install backlog and installs them one at a time, so `install pause` and
`install stop` work on each. If the import stops, `install resume --all`
installs the remaining games. Installs use the default branch. When an entry
was on a beta branch, `import` prints the `set-branch` and `update` commands
that switch it.

### Store

```bash
gaki-cli search "no man's sky"        # find app ids by title
gaki-cli price 690830 --compare US,DE,JP  # a game's price and discount across regions
gaki-cli deals                        # discounted top sellers in your region
gaki-cli similar 275850               # games Steam considers similar
gaki-cli players 730                  # current player count
gaki-cli events                       # store-wide sales and events running now
gaki-cli news 275850                  # recent announcements
gaki-cli reviews 275850 --type negative  # user reviews, paged with --cursor
gaki-cli review 275850                # your review of it
gaki-cli review 275850 --up           # write one in $VISUAL/$EDITOR (-m TEXT or -F FILE instead)
gaki-cli review 275850 --down -e      # change your verdict and edit the text
gaki-cli review 275850 --private --no-comments  # change only its settings
gaki-cli wishlist                     # your wishlist with prices (or a friend's: `wishlist <user>`)
gaki-cli wishlist add 1245620         # add an item (`wishlist remove` takes it out)
```

`review` asks before it posts, unless `-y`. A new review needs `--up` or
`--down`, and is public, paid for and open to comments unless `--private`,
`--free` or `--no-comments` say otherwise; a change keeps whatever you don't
name, the text too unless `-m`, `-F` or `-e` gives a new one. Changes go
over the CM; Steam has no CM method that creates a review, so a new one
goes through the store's own form ([STEAM-RULES.md](STEAM-RULES.md) §2.8).

### Install and maintain

```bash
gaki-cli install 1245620              # download and install a game
gaki-cli install 1245620 --library /mnt/games/SteamLibrary  # onto a specific library
gaki-cli install list                 # running installs and the backlog
gaki-cli install pause 1245620        # pause an install, keeping its partial files
gaki-cli install resume 1245620       # resume a paused or interrupted install
gaki-cli install resume --all         # resume every backlog entry, one at a time
gaki-cli install stop 1245620         # cancel a running install; it stays in the backlog
gaki-cli install forget 1245620       # drop a backlog entry (--delete-files removes its files)
gaki-cli update 1245620               # download the latest manifest
gaki-cli verify 1245620               # verify installed files
gaki-cli uninstall 1245620            # remove a game and its shader cache (--delete-prefix also wipes its prefix)
gaki-cli move 1245620 /mnt/games/SteamLibrary    # move an install to another library
gaki-cli relink 1245620 /mnt/games/SteamLibrary  # point Steam at already-moved files
gaki-cli import 1245620 /mnt/games/SteamLibrary  # register files already on disk
gaki-cli available 1245620            # installed and present on disk? (and its shader cache's size)
gaki-cli shaders 1245620              # fetch Steam's pre-built shaders and compile them (--download-only skips compiling)
gaki-cli duplicates                   # games installed in several libraries at once
gaki-cli enable 2001                  # enable an installed DLC
gaki-cli disable 2001                 # disable it
```

Each running install, update or verify holds a lock on
`$XDG_STATE_HOME/gaki/installs/<app_id>.lock`, which the OS releases when its
process exits (crashes included). So `gaki-cli` and `gaki-tui` never run the
same game's download twice. `install list` shows a game another gaki
process is downloading as `running elsewhere`, and `install resume`,
`forget` and `stop` refuse it there; stop it from the process that runs it.

A game installed in two libraries reports an update forever. `duplicates`
prints the copies to delete and removes nothing itself.

After an install or update, gaki fetches Steam's pre-built shaders for the
game and compiles them (`shaders` does it on demand; `shader_precache =
false` turns the automatic run off; see
[Shader pre-caching](CONFIG.md#shader-pre-caching)). A failure there is a
warning; it never fails the install.

### Versions and branches

```bash
gaki-cli branches 1245620             # beta branches
gaki-cli set-branch 1245620 beta      # switch branch
gaki-cli manifests 1245620            # each depot's current manifest per branch
gaki-cli downgrade 1245620 --depot 1245621 --manifest 8593343465227540543  # install an older build and pin it
gaki-cli pin 1245620                  # hold the current install (updates skip it)
gaki-cli unpin 1245620                # release the pin
```

Steam doesn't list older manifest ids. SteamDB does:
`https://steamdb.info/depot/<depot_id>/manifests/` (`manifests` prints the
link for each depot). gaki never fetches SteamDB itself; the links are only
for you to follow.

### Depot browser (`depot` feature)

```bash
gaki-cli depots files 1245620 1245621                 # every file of the public manifest
gaki-cli depots files 1245620 1245621 -f '*.exe'      # only paths matching a glob
gaki-cli depots files 1245620 1245621 -b beta         # the beta branch's current manifest
gaki-cli depots files 1245620 1245621 -m 8593343465227540543  # a specific (older) manifest
gaki-cli depots download 1245620 1245621 Game/bin/game.exe    # save ./game.exe
gaki-cli depots download 1245620 1245621 Game/bin/game.exe -o ~/old -m 8593343465227540543
```

`files` lists a manifest's entries with their size: `/` marks a directory,
`*` an executable and `->` a symlink's target. You need access to the depot (its decryption key), so
in practice you must own the game.

`download` fetches one regular file into the output directory (default: the
current one) under its own name, so `Game/bin/game.exe` becomes `game.exe`.
It refuses an existing file unless you pass `--force`. The file is written
next to its target first, checked against the manifest's SHA-1, and only then
moved into place, so a failed download leaves nothing behind. Paths that
climb out with `..` are refused, the same check an install makes.

### Launch

```bash
gaki-cli play 1245620                 # launch a game and wait for it to exit
gaki-cli play 1245620 --proton experimental  # force a Proton build for this launch
gaki-cli play 1245620 --platform linux       # run the native build (or `windows` through Proton)
gaki-cli play 1245620 --steam         # bridge to the host Steam client (Steamworks, DRM)
gaki-cli play 1245620 --no-update     # skip the pre-launch update
gaki-cli launch-targets 1245620       # the installed builds and Steam modes, with their `play` flags
gaki-cli running                      # games gaki is running
gaki-cli stop 1245620                 # stop a game (--force kills a hung one)
```

How a game runs (its runner, prefix, environment, wrappers and Steam
integration) comes from its profile; see [CONFIG.md](CONFIG.md). `play`
flags override it for one launch.

`play` (and gaki-tui's play) first asks Steam whether the signed-in account
owns the game or has it through Steam Family, and refuses it otherwise.
Installed games of other accounts on this
machine are listed, as not owned, but don't launch. Offline, gaki's cached
library for the account decides, and Family-Shared games need Steam online.

### Proton

```bash
gaki-cli proton list                  # official Proton builds, and what's installed
gaki-cli proton install "Proton 9.0"  # install an official build through Steam
gaki-cli proton default "Proton 9.0"  # the build a Windows launch uses when its profile names none
gaki-cli proton uninstall "Proton 9.0"
gaki-cli config protons               # every runtime gaki detects, custom builds included
```

gaki installs only official builds. Install custom ones (GE-Proton,
proton-cachyos, ...) with your package manager and point a profile's
`proton.build` at them.

### Steam Cloud

```bash
gaki-cli cloud list 1245620           # a game's Cloud files
gaki-cli cloud sync 1245620           # sync down, then up
gaki-cli cloud sync 1245620 --down    # only download
gaki-cli cloud sync 1245620 --resolve cloud  # settle diverged saves by taking the cloud's copy
```

### Collections

Edit collections locally, offline, and sync them with Steam when you choose.

```bash
gaki-cli collections list             # every collection, with game counts
gaki-cli collections create "RPGs"    # a new static collection
gaki-cli collections add "RPGs" 570 730
gaki-cli collections remove "RPGs" 730
gaki-cli collections show "RPGs"
gaki-cli collections rename "RPGs" "Role-playing"
gaki-cli collections delete "Role-playing"  # favourite and hidden can't be deleted
gaki-cli collections add favorite 570 # the built-in ids work even before a pull
gaki-cli list --collection "RPGs"     # filter the library to one collection
gaki-cli collections pull             # fetch Steam's collections and merge them in
gaki-cli collections push --yes       # upload local collections to your account
gaki-cli collections sync --yes       # pull, then push
```

### Steam Workshop

```bash
gaki-cli workshop browse 1245620      # discover items (search, sort, paginate)
gaki-cli workshop info 1234567890     # item or collection metadata
gaki-cli workshop install 1234567890  # download an item (collections expand to members)
gaki-cli workshop subscribe 1234567890 --install  # subscribe, then download
gaki-cli workshop status 1245620      # installed vs subscribed, with update detection
gaki-cli workshop list 1245620        # the items you're subscribed to
gaki-cli workshop uninstall 1234567890  # remove an installed item
gaki-cli workshop unsubscribe 1234567890
gaki-cli workshop rate 1234567890 up  # thumbs up (or down)
gaki-cli workshop comments 1234567890 # read an item's comments
gaki-cli workshop comment 1234567890 "Nice mod!"
```

### Friends and chat

```bash
gaki-cli friends list                         # name, status, current game
gaki-cli friends search "AI Jungle Wulf"      # a SteamID64, profile URL, friend name or `me`
gaki-cli friends add 76561197960287930        # send a friend request
gaki-cli friends remove 76561197960287930     # remove a friend or cancel a request
gaki-cli user me                              # your profile as Steam sees it
gaki-cli chat send 76561198042323314 "hi!"    # send a direct message
gaki-cli chat history 76561198042323314       # recent messages with a friend
gaki-cli chat open 76561198042323314          # live chat (type to send, Ctrl-D quits)
```

Steam's rules forbid bots: a script that sends or answers messages for you
is automation under the Subscriber Agreement
([STEAM-RULES.md](STEAM-RULES.md#your-part)).

### Inventory and market

Read-only, by design: you can look, but never buy, sell or trade. gaki will
never move real money or items.

```bash
gaki-cli inventory 753 --context 6            # your Steam cards, gems and backgrounds
gaki-cli wallet                               # your Steam Wallet balance
gaki-cli market price 440 "Mann Co. Supply Crate Key"  # an item's price (no login needed)
gaki-cli market search "Sticker" --app-id 730 # search the Community Market
gaki-cli market listings                      # your listings and buy orders
```

With `reauth_sensitive` on, the inventory, wallet and listings ask for a fresh
sign-in first ([CONFIG.md](CONFIG.md#session-and-security)).

Steam limits these pages hard, so gaki goes easy on them. A price or search
result is reused for 5 minutes, and your inventory, wallet and listings for
1 minute. Requests are sent at least 3 seconds apart, so a burst of
commands waits its turn. The answers are kept in memory only. Commands
that run through the session daemon share them; with `--no-daemon`, each
command starts empty. Scripts that poll the market are the kind of
automation Steam's rules forbid ([STEAM-RULES.md](STEAM-RULES.md)).

### Configuration

```bash
gaki-cli config show                  # the resolved configuration
gaki-cli config check                 # validate config.toml, the profiles and games.toml
gaki-cli doctor                       # can this machine run it: library, Protons, wrappers, sruman, steam, login
gaki-cli config get default_profile   # one config.toml key, as written (nothing when unset)
gaki-cli config set default_profile proton  # set a config.toml key
gaki-cli config unset default_profile # back to its default
gaki-cli config proxy socks5://127.0.0.1:1080  # proxy for web, CDN and Proton lookups (not the CM)
gaki-cli config info-cache-ttl 3600   # how long `info` results are cached (0 turns it off)
gaki-cli config experimental true     # unlock `login --openid` and `login --web-token`
gaki-cli config presence online       # appear online for chat (default: offline)
gaki-cli config install-resume auto   # resume interrupted installs when the daemon starts
gaki-cli config game 292030 --profile proton-cachyos  # one game's games.toml entry
gaki-cli config game 292030 --wrapper mangohud --wrapper ~/bin/wrap.sh
gaki-cli config game 292030 --steam none
gaki-cli config game 292030 --arg -skipIntro --arg -dx11  # replaces the arguments
gaki-cli config game 292030 -e DXVK_HUD=fps -u PROTON_LOG  # set/unset variables
gaki-cli config game 292030 --shader-cache off   # or a directory; --no-shader-cache unsets
gaki-cli config game 292030 --no-args --no-env   # drop the arguments and variables
gaki-cli config clear-games           # remove every games.toml entry (asks first)
gaki-cli profiles list
gaki-cli profiles show proton
gaki-cli profiles new proton-shared --prefix ~/prefixes/shared --proton experimental
gaki-cli profiles new linux -r native -w gamemoderun
gaki-cli profiles set proton-shared -e DXVK_HUD=fps --dll winhttp=n,b --debug
gaki-cli profiles set proton-shared --no-prefix -u DXVK_HUD   # --no-* removes a setting
gaki-cli profiles delete proton-shared   # asks first; its prefix stays
```

`profiles new` and `profiles set` take the same flags: `--prefix`,
`--proton`, `--steam`, `--wrapper`, `--runner-arg`, `--debug`, `--env`,
`--unset-env`, `--dll`, `--unset-dll` and `--shader-cache`, each with a
`--no-*` that removes it; `set -r` switches the runner. An edit keeps the
file's comments, and one that would give the profile a new error is
refused. gaki edits only `proton` and `native` profiles; lootrs' and
sruman's are theirs. `delete` refuses a profile that `default_profile` or a
game names, unless `--force`.

[CONFIG.md](CONFIG.md) covers every file and key.

### Cleaning up

```bash
gaki-cli clean                        # list caches and leftovers with sizes, then ask
gaki-cli clean --dry-run              # only list
gaki-cli clean --logs --locks --yes   # just these kinds, without asking
gaki-cli clean --all-shaders          # also the installed games' shader caches
```

`clean` finds the cover art and artwork cache (`--images`), the `info`
cache and store name tables (`--info`), the cached library (`--library`),
gaki-tui's cache (`--tui`), launch logs other than each game's newest
(`--logs`; one without a summary is kept for a day, in case its game is
still running), install lock files no process holds (`--locks`), and the
shader caches of games that are no longer installed (`--shaders`). With no
kind flag it takes them all; `--all-shaders` adds the installed games'
shader caches, which rebuild on the next launch. A shader cache counts only
when it has the folders gaki or Mesa make, so a numbered folder of your
own under `shader_cache` is left alone. Cache directories are emptied
rather than removed, so a running daemon or TUI keeps working. It never
touches the config, the session, the install backlog, installed games,
Cloud saves, prefixes or partial downloads (`install forget
--delete-files` handles those).

## Exit codes

gaki-cli is made for people at a terminal, not for scripts: it has no
machine-readable output. A program that wants gaki's features should build on
`gaki-core` instead, as gaki-tui does. Errors still end with a typed exit code:

| Exit code | Meaning                                                                               |
| --------- | ------------------------------------------------------------------------------------- |
| 75        | Steam is throttling this client                                                       |
| 77        | Not signed in, or a sensitive view needs a fresh sign-in                              |
| 80        | QR login declined in the app, or Steam dropped the session                            |
| 81        | QR code scanned, but not approved before it expired                                   |
| 82        | No QR approval within `--timeout` (default 600 s)                                     |
| 83        | Cancelled, e.g. an install stopped with `install stop`                                |
| 85        | No space or quota left, including `install`'s check before it starts                  |
| 86        | No network route or DNS, or Steam is unreachable and gaki is using its cached library |
| 1         | Anything else: bad input, not found, access denied, network timeout, ...              |

## The session daemon

The first command that needs Steam starts a session daemon, and later commands
reuse its connection instead of logging on again. It serves one config
directory, and exits after 30 minutes with nothing to do
(`daemon_idle_timeout`). Long installs run inside it, so they survive the
command that started them.

```bash
gaki-cli daemon list                  # running daemons
gaki-cli daemon stop <pid>
gaki-cli kill                         # kill every running gaki-cli process, the daemon included
```

| Flag              | Effect                                    |
| ----------------- | ----------------------------------------- |
| `--no-daemon`     | Run the command in this process           |
| `--no-spawn`      | Use a running daemon, but never start one |
| `--socket <PATH>` | Talk to the daemon at this socket         |

[CONFIG.md](CONFIG.md#the-session-daemon) has the socket's location and its
security.

### Running the daemon under systemd

The daemon needs no service manager, but
[`examples/gaki-daemon.service`](../examples/gaki-daemon.service) runs it as
a systemd user service, started with the desktop session and logging to the
journal:

```bash
cp examples/gaki-daemon.service ~/.config/systemd/user/
# fix ExecStart if gaki-cli isn't /usr/bin/gaki-cli (cargo install: %h/.cargo/bin/gaki-cli)
systemctl --user daemon-reload
systemctl --user enable --now gaki-daemon.service
journalctl --user -u gaki-daemon       # its logs; add -v to ExecStart for more
```

Commands find it on the usual socket, so nothing else changes. Things to know:

- It starts with `graphical-session.target`. `play` launches games from the
  daemon, so the daemon needs the desktop's `DISPLAY` / `WAYLAND_DISPLAY`,
  and the keyring holding the token usually unlocks with the desktop login.
  Your desktop must import its environment into the systemd user manager
  (most do; check with `systemctl --user show-environment`).
- Set `daemon_idle_timeout = 0`. Otherwise the daemon exits after 30 idle
  minutes and the next command starts one outside systemd.
- After upgrading gaki-cli, run `systemctl --user restart gaki-daemon`. The
  daemon exits when its binary changes, and the next command would otherwise
  start one outside systemd.
- systemd restarts it after a crash. `gaki-cli daemon stop` and `gaki-cli
  kill` stop it for good, like `systemctl --user stop gaki-daemon`.
- Stopping the service also stops the games launched through it.

## Logs

Logs go to stderr. By default only warnings and errors show. `-v` adds
progress and debug logs and a launched game's own output, and `-vv`/`-vvv`
unmute the Steam networking stack, which helps when a command seems stuck.
Commands run through the daemon show the same logs at your `-v` level, and a
verbose `play` also shows the daemon's own activity, prefixed `[daemon]`.
`--log <FILTER>` (e.g. `--log debug,gaki_steam_vent=info`) overrides the level.

Each launch's output is saved under `~/.local/state/gaki/logs/`; `gaki-cli
clean --logs` deletes all but each game's newest.
