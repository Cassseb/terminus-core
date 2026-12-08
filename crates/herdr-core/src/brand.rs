//! Terminus: who this core is.
//!
//! Terminus is built on herdr-core (Apache-2.0, Herdr, Inc.). Everything that
//! names the program on disk, on the local channel or on the release server
//! comes from here, so a Terminus core never meets a Herdr one on the same
//! machine. Keep the rest of the code as upstream wrote it: this file is what
//! a merge from upstream should leave alone.
//!
//! upstream's tests are kept as they are: their harness starts every core with
//! `HC_TEST_ISOLATED=1` and expects upstream's names (`herdr-core` folders,
//! `hc`). With that variable, or `TERMINUS_UPSTREAM_NAMES=1` for tests that run
//! in-process, the names below are upstream's. Our own smoke tests check the
//! Terminus names, which are what everyone else gets. A core started by one
//! that uses upstream's names gets `TERMINUS_UPSTREAM_NAMES` (see
//! `platform::core_environment`), so client and server always agree.

use std::fmt;
use std::sync::OnceLock;

pub fn upstream_names() -> bool {
    static UPSTREAM: OnceLock<bool> = OnceLock::new();
    *UPSTREAM.get_or_init(|| {
        std::env::var_os("HC_TEST_ISOLATED").is_some() || std::env::var_os("TERMINUS_UPSTREAM_NAMES").is_some()
    })
}

fn pick(terminus: &'static str, herdr: &'static str) -> &'static str {
    if upstream_names() { herdr } else { terminus }
}

/// Folder under the state, config and runtime homes, and the prefix of the
/// Windows pipes and of the install folder (`%LOCALAPPDATA%\Programs\...`).
pub fn dir() -> &'static str {
    pick("terminus-core", "herdr-core")
}

/// The core's own executable, and the short command installed beside it.
pub fn bin() -> &'static str {
    pick("terminus-core", "herdr-core")
}
pub fn cli() -> &'static str {
    pick("tm", "hc")
}
pub fn bin_exe() -> &'static str {
    pick("terminus-core.exe", "herdr-core.exe")
}
pub fn cli_exe() -> &'static str {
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
pub fn about() -> &'static str {
    pick(
        "terminus-core: a terminal runtime for coding agents (built on herdr-core)",
        "herdr-core: a terminal runtime for coding agents",
    )
}

/// Where releases come from: `core/latest.json` and the archives it lists.
/// `HERDR_RELEASES_URL` still overrides it (tests, mirrors).
pub const RELEASES: &str = "https://raw.githubusercontent.com/Cassseb/terminus-updates/main";
