// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Records the Engineering Assurance revision.
//!
//! The public Contracts package provides the E02 and current shared-reference
//! structural types.

use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!(
        "cargo:rustc-env=ENGINEERING_ASSURANCE_REVISION={}",
        engineering_assurance_revision()?
    );
    Ok(())
}

fn engineering_assurance_revision() -> Result<String, Box<dyn Error>> {
    let manifest = fs::read_to_string("Cargo.toml")?;
    let manifest = manifest.parse::<toml::Table>()?;
    let revision = manifest
        .get("dependencies")
        .and_then(toml::Value::as_table)
        .and_then(|dependencies| dependencies.get("engineering-assurance"))
        .and_then(toml::Value::as_table)
        .and_then(|dependency| dependency.get("rev"))
        .and_then(toml::Value::as_str)
        .ok_or("Engineering Assurance dependency must declare a revision")?;
    if revision.len() != 40
        || !revision
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
    {
        return Err("Engineering Assurance dependency revision is not a full commit".into());
    }
    Ok(revision.to_owned())
}
