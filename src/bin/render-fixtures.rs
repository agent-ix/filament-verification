// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Renders the retained evidence packet from fixture inputs (FR-003).

use std::path::Path;
use std::process::ExitCode;

use filament_verification::fixtures::{read_bounded_json, render_fixture_packet};

fn main() -> ExitCode {
    match run() {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let arguments = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [portfolio_path, results_path] = arguments.as_slice() else {
        return Err("usage: render-fixtures <current-portfolio> <current-results>".into());
    };
    let portfolio = read_bounded_json(Path::new(portfolio_path))?;
    let results = read_bounded_json(Path::new(results_path))?;
    Ok(serde_json::to_string_pretty(&render_fixture_packet(
        &portfolio, &results,
    )?)?)
}
