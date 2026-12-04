<!-- docs-nav:top -->
<p><a href="https://xarif.gitlab.io/docker/practical/"><b>← Back to gallery and documentation</b></a></p>
<!-- /docs-nav -->

# How PractiCal works

This page explains how PractiCal is built and why. It is for admins who want to understand what they run, and for
developers who are about to change the code. You do not need it to use or deploy PractiCal.

## Two programs, one database

PractiCal runs next to RustiCal. Both programs work on the same database file:

```
calendar apps ──CalDAV/CardDAV──► rustical serve  (:4000) ─┐
                                                           ├─► /var/lib/rustical/db.sqlite3 (WAL)
browser ───────HTTPS────────────► practical serve (:4001) ─┘
```

[RustiCal](https://github.com/lennart-k/rustical) is the CalDAV/CardDAV server. It syncs calendars and contacts
with phones and desktop apps. It has a minimal web frontend and no admin API.

PractiCal is the web UI. It never asks RustiCal for data over HTTP. Instead, it opens **RustiCal's own SQLite
file** through RustiCal's store crates. (A **crate** is a Rust library. PractiCal uses RustiCal's code for reading
and writing its tables, pinned to the RustiCal release.) PractiCal keeps its own data in `practical_*` tables in
the same file. So one backup covers everything.

### Sharing the file safely

Both programs run in one pod, as the same user. The database runs in SQLite's **WAL mode** (write-ahead log), which
lets readers work while another process writes. SQLite makes the writers take turns.

At start, PractiCal waits until RustiCal answers on `/ping`. RustiCal migrates the database schema when it starts.
PractiCal never runs RustiCal's migrations itself.

### Live updates and the change history

PractiCal watches the database for changes with `PRAGMA data_version`, a counter that SQLite raises on every write
from another connection. When a phone changes an event, open browser tabs learn about it within seconds through
server-sent events, a one-way push channel from server to browser.

Every change also lands in the change history, together with the device that made it.

## One image, both programs

The image contains two programs:

- PractiCal at `/practical`. It is the entrypoint.
- RustiCal's binary at `/usr/local/bin/rustical`, from the xarif fork
  ([xarif-de/rustical](https://github.com/xarif-de/rustical): upstream release plus a few patches). It is copied
  from the fork's image, at the same version as the crates.

The pod's two containers run `rustical serve` and `practical serve` from this image. So the server and the UI
always come from one release.

The image is based on Alpine Linux and runs as uid 1000. Both programs are static musl binaries. It is published as
`registry.gitlab.com/xarif/images/practical` for linux/amd64:

- `vX.Y.Z`, `vX.Y`, `vX` and `latest` are releases.
- `main` and `main-<sha8>` are untested build versions.

## The RustiCal version contract

PractiCal reads and writes RustiCal's tables. So it must be built against exactly the RustiCal release whose binary
runs next to it. Two places name that release:

- **The crates**: five `rustical_*` crates in `build/Cargo.toml` pin **one** git tag. They carry RustiCal's
  expectations about the schema. `build.rs` refuses a mix of tags, and it exports the tag as `RUSTICAL_TAG`.
- **The binary**: `build/Dockerfile` copies RustiCal's binary from
  `registry.gitlab.com/xarif/images/rustical:<the same tag>` (linux/amd64 and linux/arm64). This binary is the
  server that migrates the schema. Its tags are `v<upstream>-xarif.<n>`; a fork migration cannot be undone, so
  there is no way back to an older release once a newer one ran: fix forward.

Three guards keep the two at one release:

1. `build.rs` compares the Dockerfile's tag with the crates' tag on every local build. (The Docker build context has
   no Dockerfile, so this check runs only locally.)
2. The image test `rustical-binary-is-the-crates-release` compares `rustical --version` with
   `practical --version`.
3. One Renovate group in `renovate.json` moves all six pins in one pull request. It matches by dependency name; for
   a git dependency, the package name is the repository URL.

If you run RustiCal from its own image instead of the one in this image, check it with
`practical check-rustical-image <ref>` ([commands.md](commands.md)). It compares a RustiCal image reference with the
crates' tag.

## Inside PractiCal

PractiCal is written in Rust with the web framework axum and the template engine askama. The server renders the
pages as HTML. The JavaScript in the browser is plain, without a framework. The only library is Leaflet for the map
dialog, and it loads only when you open the map.

PractiCal does not use htmx, although the fleet's browser-UI stack is axum + askama + htmx. Checked 2026-12-04: the
pattern htmx offers, server-rendered HTML fragments swapped into the page plus server-sent events, is already in place.
Only seven places fetch such a fragment (calendar, tasks, contacts, settings), and each is woven into work htmx does not
do: slide and month-flip animations, prefetching, dropping a stale answer, keeping the scroll position. The request
layer (`js/req.js`: retries, CSRF, offline notice, unsaved work kept over a lost session) and the live stream's resync
after a hidden tab would have to be rebuilt on top of htmx. Most of the JavaScript (editors, colour tools, drag and
drop, popovers, history view) is client-side behaviour htmx does not replace. htmx would add about 12 kB (brotli) to
every page and change little.

At build time, PractiCal's own CSS and JavaScript are minified. All assets are then precompressed (gzip and
brotli) and embedded into the binary.

To go deeper:

- [repo-overview.md](repo-overview.md) gives an overview of the repository.
- The [API documentation](https://xarif.gitlab.io/docker/practical/api/practical/index.html) describes every module, the caches and the background loops. To build it
  locally, run `mise run doc`.
- [performance-2026-10.md](performance-2026-10.md) has measurements and known limits.

<!-- docs-nav:bottom -->
---

### Documentation

| Guide | What's inside |
| --- | --- |
| [Features](features.md) | everything PractiCal does, view by view |
| [Deployment](deployment.md) | production setup: image tags, pod hardening, network, backups |
| [Configuration](configuration.md) | all `PRACTICAL__*` variables, login and SSO, push, holidays, RustiCal settings |
| [Commands](commands.md) | `practical` subcommands, user and group administration with RustiCal's CLI |
| [How it works](architecture.md) | two programs on one database, the image, the RustiCal version contract |
| [Contributing](../CONTRIBUTING.md) | local development, tests and gates, CI and releases |
| [API documentation](https://xarif.gitlab.io/docker/practical/api/practical/index.html) | the Rust code: request flow, every module, invariants, caches (built from `main`) |
| [Repo overview](repo-overview.md) | how the repo is organised: everything outside the Rust API doc |
| [Performance](performance-2026-10.md) | measurements, release policy, known limits |
| [Licensing](licensing.md) | AGPL-3.0, RustiCal, third-party assets |

<p><a href="https://xarif.gitlab.io/docker/practical/"><b>← Back to gallery and documentation</b></a></p>
<!-- /docs-nav -->
