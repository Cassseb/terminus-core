//! Terminus: who this core is.
//!
//! Terminus is built on herdr-core (Apache-2.0, Herdr, Inc.). Everything that
//! names the program on disk, on the local channel or on the release server
//! comes from here, so a Terminus core never meets a Herdr one on the same
//! machine. Keep the rest of the code as upstream wrote it: this file is what
//! a merge from upstream should leave alone.

/// Folder under the state, config and runtime homes, and the prefix of the
/// Windows pipes and of the install folder (`%LOCALAPPDATA%\Programs\...`).
pub const DIR: &str = "terminus-core";

/// The core's own executable, and the short command installed beside it.
pub const BIN: &str = "terminus-core";
pub const CLI: &str = "tm";
pub const BIN_EXE: &str = "terminus-core.exe";
pub const CLI_EXE: &str = "tm.exe";

/// What `tm --help` says it is.
pub const ABOUT: &str = "terminus-core: a terminal runtime for coding agents (built on herdr-core)";

/// macOS bundle that carries the core (privacy permissions follow it).
pub const MAC_APP: &str = "Terminus Core.app";

/// Where releases come from: `core/latest.json` and the archives it lists.
/// `HERDR_RELEASES_URL` still overrides it (tests, mirrors).
pub const RELEASES: &str = "https://raw.githubusercontent.com/Cassseb/terminus-updates/main";
