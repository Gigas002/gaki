# gaki-steam-cdn

Steam's content delivery network: finds the content servers, reads an app's depots,
fetches and decrypts depot manifests, and downloads a depot's files chunk by chunk. It is
the download engine behind gaki-core's installs, updates and verification.

May depend on: `gaki-steam-vent`, `gaki-steam-vent-proto`; restricted libraries: `reqwest`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cdn` | [`CDNClient`](src/cdn/mod.rs): the server pool, depot keys, manifests, chunk downloads |
| `cdn::manifest` | [`DepotManifest`](src/cdn/manifest/mod.rs) and its file entries |
| `cdn::paths` | Placing a manifest's entries inside the install directory, never outside |
| `crypto`, `utils` | AES for manifests and chunks; base64; LZMA, Zstandard and zip chunk containers |
| `web_api` | The content service's server list |

## Origin

Based on [steam-cdn](https://github.com/OccamyLab/steam-cdn) by OccamyLab (Apache-2.0), by
way of [aurelia-steam-cdn](https://github.com/Drackrath/aurelia-steam-cdn), the fork
Aurelia's author made of it. gaki adopted that fork into its workspace (PLAN.md step 7.4) to
keep its dependencies current, and every source file says it was modified. Apache-2.0's text
is in [LICENSE-APACHE](LICENSE-APACHE). Compared to upstream steam-cdn it:

- reads Steam's VSZ (Zstandard) chunk containers as well as VZ (LZMA) and zip;
- downloads chunks in parallel (`CONCURRENCY` per depot) over a pool of content servers,
  with failover, retries and backoff;
- reuses a chunk already on disk only when its SHA-1 matches;
- creates directories, empty files and symlinks from depot entries, and sets the
  executable bit;
- reports typed disk-full, offline and cancelled errors, and progress;
- keeps every manifest entry inside the install directory: absolute and `..` paths are
  refused, symlinks pointing outside are skipped, and nothing is written through a link
  (gaki's addition, step 7.5; upstream trusts the manifest).

## Tests

Unit tests beside each module, no network: the AES format, chunk decoding (VZ, VSZ, zip),
base64, appinfo depot parsing, the server pool and entry placement.
