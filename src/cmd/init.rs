//! `agree init`: create agree.toml.

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};

use anyhow::{Context, bail};

use crate::config;

/// Writes the default agree.toml in the current directory, refusing to
/// overwrite an existing one so a user's settings are never clobbered.
pub fn init(out: &mut impl Write) -> anyhow::Result<()> {
    let mut file = match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(config::FILE)
    {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => bail!("{} already exists", config::FILE),
        result => result.with_context(|| format!("creating {}", config::FILE))?,
    };
    file.write_all(config::TEMPLATE.as_bytes())?;
    writeln!(out, "Created {}", config::FILE)?;
    Ok(())
}
