# Static musl binary (built on Debian, see the builder) on a minimal Alpine, WITH RustiCal's own binary next to it: the
# pod's two containers (rustical, practical) both run this image, so the CalDAV
# server and the UI built on its crates are always the same release. Runs as uid
# 1000 — both processes open the SAME WAL-mode SQLite file and its -wal/-shm siblings.

# renovate: datasource=docker packageName=rust
FROM rust:1.100-bookworm@sha256:49b7b30d7c9511319995d1d5f6ad7a1859588064d6d8cb67dac487c548d71d86 AS builder
# Debian, not rust:alpine: Alpine ships the musl-HOSTED rustc, built without jemalloc, ThinLTO and PGO
# (base/dagger-modules docs/rust-functions.md "Static musl binaries"): the e2e build of this crate took
# 1003-1216 s there vs 382-392 s here (runner, cold, 2026-11-27). The binary is still static musl for the
# Alpine runtime: musl-tools gives musl-gcc for the C dependencies (bundled SQLite, aws-lc-rs), the target
# follows the host (uname -m below); perl/make/cc come with the image; zstd for xarif-cargo's archive tier.
# Package mirror (base/dagger-modules docs/ci.md): in CI apt fetches through the artifact-proxy gateway; the
# original sources are restored right after. Locally the arg is unset.
ARG XARIF_DEBIAN_MIRROR
RUN if [ -n "${XARIF_DEBIAN_MIRROR:-}" ]; then cp -a /etc/apt /tmp/apt.orig && \
      for f in /etc/apt/sources.list.d/*.sources /etc/apt/sources.list; do [ -f "$f" ] && sed -i \
        -e "s#https*://deb.debian.org/debian-security#$XARIF_DEBIAN_MIRROR/security#" \
        -e "s#https*://deb.debian.org/debian#$XARIF_DEBIAN_MIRROR#" "$f"; done; fi; \
    apt-get update && apt-get install -y --no-install-recommends musl-tools zstd \
 && rm -rf /var/lib/apt/lists/* \
 && if [ -n "${XARIF_DEBIAN_MIRROR:-}" ]; then rm -rf /etc/apt && mv /tmp/apt.orig /etc/apt; fi
ENV CC_x86_64_unknown_linux_musl=musl-gcc CC_aarch64_unknown_linux_musl=musl-gcc
# rustup (the musl target below) through the package gateway in CI; unset locally
ARG RUSTUP_DIST_SERVER
WORKDIR /src

# Package mirror (base/dagger-modules docs/ci.md): in CI crates come through the
# artifact-proxy gateway, which falls back to crates.io itself; locally the arg is
# unset and nothing changes. Builder stage only — the file names a cluster-internal
# address and never reaches the runtime image.
ARG XARIF_CARGO_REGISTRY
RUN if [ -n "$XARIF_CARGO_REGISTRY" ]; then mkdir -p "${CARGO_HOME:-$HOME/.cargo}" && \
      printf '[source.crates-io]\nreplace-with = "xarif"\n[source.xarif]\nregistry = "%s"\n' \
        "$XARIF_CARGO_REGISTRY" >> "${CARGO_HOME:-$HOME/.cargo}/config.toml"; fi

# Shared Rust build cache (base/dagger-modules docs/rust-functions.md "xarif-cargo"): in CI `ci` passes the xarif-cargo
# script (a download lock shared by concurrent builds; the mr-boxington store restores unchanged crates despite the
# `touch` below; a Storage Box archive brings the cache back after an evicted mount or a node reboot). Locally the
# args are unset and the fallback is plain cargo with the same target dir.
ARG XARIF_CARGO XARIF_CI_CACHE XARIF_GENERIC_MIRROR
RUN if [ -n "$XARIF_CARGO" ]; then printf '%s\n' "$XARIF_CARGO"; \
    else printf '#!/bin/sh\nexport CARGO_TARGET_DIR=/mbx/target\ncase "$1" in --archive) exit 0;; --run) shift; exec "$@";; nextest) shift 2; exec cargo test "$@";; esac\nexec cargo "$@"\n'; fi > /usr/local/bin/xarif-cargo \
 && chmod 755 /usr/local/bin/xarif-cargo

# e2e (every build) or dist (release tags: dagger-ci.yaml release-build-args); see the profiles in Cargo.toml. e2e
# since 2026-10-09: it is `release` plus incremental compilation, and a `main` image is a test artefact that is never
# deployed (CONTRIBUTING.md). `mise run pipeline` after a one-line change: 33.9 s vs 2m41s on release, both warm;
# the first build on a profile is cold once (4m39s).
ARG CARGO_PROFILE=e2e
# Cached build (base/dagger-modules docs/rust-functions.md): registry + the target dir (/mbx/target, xarif-cargo) in
# BuildKit cache mounts, so only changed crates rebuild (a dummy-main.rs layer rebuilt every dependency on each
# Cargo.lock bump); arm64 8 CPUs, release, 2026-10-02: cold 290 s, a CSS change 115 s. The binary is copied out in the
# same RUN (a cache mount is no layer). `touch`: cargo judges path crates by mtime, and a tree older than the cache got
# the previous binary (ai/panelist 2026-10-01). CARGO_INCREMENTAL=1: xarif-cargo defaults to 0, but incremental is
# what makes the e2e profile fast (above); its state stays in the mount.
COPY Cargo.toml Cargo.lock build.rs askama.toml ./
COPY src ./src
COPY assets ./assets
COPY locales ./locales
COPY templates ./templates
# The tests gate the image (CI, `mise run pipeline`, `mise run image`): same step, AFTER the release build, same
# target dir (dev profile output beside the build profile's). Not a stage: dagger v0.21.10 evaluates stages one after another anyway. Not
# beside the build: the two compiles' memory would add up, and in the CI dind (12 GiB, shared by up to two CI jobs
# since 2026-10-28) an OOM wipes the whole engine cache. CARGO_BUILD_JOBS=2 bounds the cold test compile (at 4 its
# own memory reached the release build's peak: no margin; 2 only slows a cold run). Measured at 4 jobs 2026-10-07,
# local engine (12 CPUs), a one-line
# change: step 172 s (release 146 + tests 26) vs 150-157 s without, cgroup peak 2.14 GB with and without; both
# targets cold: release 336 s + tests 133 s, peak 3.59 GB in the release build, 5.03 GB in the tests incl. >= 1.46 GB
# page cache the build left (tests' own anon <= 3.57 GB). No `-D warnings` (e2e/cargo.sh adds it locally): a
# toolchain bump with a new lint must not fail CI. No debuginfo: CI needs the verdict and the panic message (overrides
# xarif-cargo's automatic line-tables-only). nextest with one retry = fleet standard (base/dagger-modules
# docs/rust-functions.md "Tests with nextest"; a retried pass is reported FLAKY); no doctests here, so no `test --doc`.
COPY tests ./tests
# the_image_license_is_the_repository_license compares ./LICENSE with ../LICENSE, which is outside this build
# context: the same copy stands in, so that one test is vacuous here and stays real in `mise run test`.
COPY LICENSE ./
COPY LICENSE /
RUN --mount=type=cache,id=cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=cargo-git,target=/usr/local/cargo/git \
    --mount=type=cache,id=practical-mbx,target=/mbx,sharing=locked \
    find . -type f -exec touch {} + \
 && t="$(uname -m)-unknown-linux-musl" && rustup target add "$t" \
 && export XARIF_CACHE_KEY=practical \
 && CARGO_INCREMENTAL=1 xarif-cargo build --profile "$CARGO_PROFILE" --locked --target "$t" \
 && cp "/mbx/target/$t/$CARGO_PROFILE/practical" /practical \
 && CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 NEXTEST_RETRIES=1 xarif-cargo nextest run --locked --target "$t" \
 && xarif-cargo --archive

# renovate: datasource=docker packageName=alpine
FROM alpine:3.24@sha256:f59abe656b692d901e184be3445e084786602108599d2a51d229c0f5a48c71bf
# Not `scratch` like rustical's image: the shared dagger test harness runs every
# step through `sh -c`, and a shell also makes `kubectl exec` diagnostics possible.
# HTTPS trust (OIDC, holidays, Web Push): the base image's ca-certificates-bundle is all rustls-native-certs reads;
# `apk add ca-certificates` (dropped 2026-10-06) added 242 files + 0.25 MB, start CPU and RSS the same without it.
LABEL org.opencontainers.image.source="https://gitlab.com/xarif/docker/practical"
LABEL org.opencontainers.image.description="RustiCal (xarif fork, modified: github.com/xarif-de/rustical, /usr/local/bin/rustical) plus its web UI PractiCal: groups, collections, app tokens, calendar, contacts, tasks and change history on RustiCal's own SQLite store"
LABEL org.opencontainers.image.licenses="AGPL-3.0-or-later"
COPY --from=builder /practical /practical
# RustiCal itself from the xarif fork's image (static binary, AGPL-3.0-or-later, modified:
# upstream release + patches; source https://github.com/xarif-de/rustical at the same tag,
# XARIF.md there). linux/amd64 + linux/arm64. The tag MUST equal the rustical_* crates' tag
# in Cargo.toml — build.rs and the image test check it, and one Renovate group
# (renovate.json) moves both. Run as `/usr/local/bin/rustical serve`.
COPY --from=registry.gitlab.com/xarif/images/rustical:v0.19.2-xarif.2@sha256:38aa82b8649f24bc2513c1c0424ba9005bdc1dd3157e90b8bc65fd93df185970 /usr/local/bin/rustical /usr/local/bin/rustical
# the SQLite path RustiCal's image sets (its Dockerfile); PractiCal reads PRACTICAL__* only
ENV RUSTICAL_DATA_STORE__SQLITE__DB_URL=/var/lib/rustical/db.sqlite3
# PractiCal's allocator (mimalloc, Cargo.toml): return freed memory at once and commit arena memory
# on use — with mimalloc's defaults the process held 66-103 MB instead of ~37 MB (measured 2026-10-06).
# RustiCal's binary does not contain mimalloc: these do nothing for it.
ENV MIMALLOC_PURGE_DELAY=0 MIMALLOC_ARENA_EAGER_COMMIT=0
# AGPL-3.0 §4: the license travels with the programs (one text covers both)
COPY LICENSE /usr/share/licenses/practical/LICENSE
USER 1000:1000
EXPOSE 4001
ENTRYPOINT ["/practical"]
CMD ["serve"]
