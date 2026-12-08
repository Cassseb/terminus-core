# Terminus

This is **terminus-core**, part of Terminus. It is a modified version of
[herdr-core](https://github.com/herdrdev/herdr-core) by Herdr, Inc., used under
the Apache License, Version 2.0 (see `LICENSE`). Terminus is not affiliated with
or endorsed by Herdr, Inc., and does not use the Herdr name or marks for its
product.

## What we changed

The changes are kept small and in few places so that upstream releases can be
merged in. Each changed file is listed here; `git log` has the details.

| File | Change |
|---|---|
| `crates/herdr-core/src/brand.rs` | new: the program's names, folders, local channel and release server; upstream's names while upstream's tests run (`HC_TEST_ISOLATED`, `TERMINUS_UPSTREAM_NAMES`), so their tests stay unchanged |
| `crates/herdr-core/src/lib.rs` | declares `brand` |
| `crates/herdr-core/src/paths.rs` | state and config folders from `brand` |
| `crates/herdr-core/src/platform/windows.rs` | pipe prefix, install folder and file names from `brand` |
| `crates/herdr-core/src/platform/unix.rs` | runtime folder, staging name and install names from `brand` |
| `crates/herdr-core/src/platform/mod.rs` | the default release server from `brand`; a core keeps the names of whoever starts it (`TERMINUS_UPSTREAM_NAMES`) |
| `crates/herdr-core/src/releases.rs` | release server, archive and executable names from `brand` |
| `crates/herdr-core/src/cli.rs`, `cli/update.rs`, `cli/run.rs` | the command is `tm`; version strings read `tm <version>` |
| `.github/workflows/terminus.yml` | new: our CI |
| `.github/dependabot.yml` | removed: dependency updates come from upstream merges |
| `TERMINUS-NOTICE.md` | new: this file |

Third-party notices for what the core includes stay in `THIRD-PARTY-NOTICES`
and `distribution/windows/`, as upstream ships them.
