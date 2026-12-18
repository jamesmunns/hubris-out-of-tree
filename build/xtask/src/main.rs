// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `cargo xtask` for this project, which runs Hubris's own `xtask`.
//!
//! A project can add subcommands of its own by flattening
//! `xtask::cli::Xtask` into its own `clap` enum, and the upstream option onto
//! hubris' `cli::run` as so:
//!
//! ```rust,skip
//! #[derive(Debug, Parser)]
//! enum Xtask {
//!     #[clap(flatten)]
//!     Hubris(xtask::cli::Xtask),
//!
//!     /// Runs `xtask dist`, and flashes the image over USB
//!     Rpflash { /* ... */ },
//! }
//!
//! fn main() -> Result<()> {
//!     match Xtask::parse() {
//!         Xtask::Hubris(cmd) => xtask::cli::run(cmd),
//!         Xtask::Rpflash { .. } => { /* project-specific */ }
//!     }
//! }
//! ```

use std::path::Path;

use anyhow::{Result, bail};
use clap::Parser;
use xtask::cli;

fn main() -> Result<()> {
    // Check the current dir is at the base of the project before calling
    // `cli::run()`.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    if root.canonicalize()? != std::env::current_dir()?.canonicalize()? {
        bail!("`cargo xtask` must be run from {}", root.display());
    }

    cli::run(cli::Xtask::parse())
}
