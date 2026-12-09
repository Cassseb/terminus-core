//! Terminus: who this core is.
//!
//! Terminus is built on herdr-core (Apache-2.0, Herdr, Inc.). Everything that
//! names the program on disk, on the local channel or on the release server
//! comes from here, so a Terminus core never meets a Herdr one on the same
//! machine. Keep the rest of the code as upstream wrote it: this file is what
//! a merge from upstream should leave alone.
//!
//! upstream's tests are kept as they are: they expect upstream's names
//! (`herdr-core` folders, `hc`) in more than a hundred places, and the core
//! starts itself through many paths (restarts, login shells, ssh), each with
//! its own environment. So the choice is made when building: our CI builds the
//! tests with `--features herdr-core/upstream-names`, and every process a test
//! starts is that same program. Every other build, the one people use, has the
//! Terminus names, which our smoke tests check.

use std::borrow::Cow;
use std::fmt;

// The rule that puts a text for people in our names, the same file as the
// app's (Cassseb/terminus-app, src/brand_names.rs).
#[path = "brand_names.rs"]
mod names;

/// A text for people (the help, the guide for agents, errors) with Herdr's
/// names swapped for ours: Herdr, herdr-app, herdr-core and the `hc` command.
/// Never for what a command prints (a terminal's screen, labels, paths).
pub fn text(s: &str) -> Cow<'_, str> {
    if upstream_names() { Cow::Borrowed(s) } else { Cow::Owned(names::rename(s)) }
}

/// Whether this build uses upstream's names (only for upstream's tests).
pub const fn upstream_names() -> bool {
    cfg!(feature = "upstream-names")
}

const fn pick(terminus: &'static str, herdr: &'static str) -> &'static str {
    if upstream_names() { herdr } else { terminus }
}

/// Folder under the state, config and runtime homes, and the prefix of the
/// Windows pipes and of the install folder (`%LOCALAPPDATA%\Programs\...`).
pub const fn dir() -> &'static str {
    pick("terminus-core", "herdr-core")
}

/// The core's own executable, and the short command installed beside it.
pub const fn bin() -> &'static str {
    pick("terminus-core", "herdr-core")
}
pub const fn cli() -> &'static str {
    pick("tm", "hc")
}
pub const fn bin_exe() -> &'static str {
    pick("terminus-core.exe", "herdr-core.exe")
}
pub const fn cli_exe() -> &'static str {
    pick("tm.exe", "hc.exe")
}

/// `format!("{CLI} {version}")`: the command's name, as text.
pub struct CliName;
impl fmt::Display for CliName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(cli())
    }
}
pub const CLI: CliName = CliName;

/// What `tm --help` says it is.
pub const fn about() -> &'static str {
    pick(
        "terminus-core: a terminal runtime for coding agents (built on herdr-core)",
        "herdr-core: a terminal runtime for coding agents",
    )
}

/// Where releases come from: `core/latest.json` and the archives it lists.
/// `HERDR_RELEASES_URL` still overrides it (tests, mirrors).
pub const RELEASES: &str = "https://raw.githubusercontent.com/Cassseb/terminus-updates/main";
