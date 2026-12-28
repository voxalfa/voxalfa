use std::process::ExitCode;

use clap::Parser;
use serde_json::{Value, json};
use voxalfa_core::ast::{header::Header, symbols::SymbolRef};

use crate::{
    error::Result,
    reporter::CliReporter,
    utils::fs::{parse_file, read_file},
};

#[derive(Parser)]
pub struct HeaderParams {
    /// Absolute file path or pattern
    file: String,
}

pub fn execute(params: HeaderParams) -> Result<ExitCode> {
    let mut cli_reporter = CliReporter::new(1);

    let file = read_file(params.file.into())?;
    let output = parse_file(&file.content)?;

    if output.has_error() {
        cli_reporter.register_diagnostics(&file, output.diagnostics);
    } else {
        let raw_json = build_header_json(&output.header);
        let formatted = serde_json::to_string_pretty(&raw_json)?;

        println!("{formatted}");
    }

    Ok(cli_reporter.finalize())
}

fn build_header_json(header: &Header) -> Value {
    let mut json = json!({
        "title": header.get_metadata(|m| &m.title),
        "author": header.get_metadata(|m| &m.author).map(|a| collect_strings(a)),
        "composer": header.get_metadata(|m| &m.composer).map(|c| collect_strings(c)),
        "arranger": header.get_metadata(|m| &m.arranger).map(|a| collect_strings(a)),
        "verses": header.get_metadata(|m| &m.verses),
        "meter": header.get_metadata(|m| &m.meter),
        "description": header.get_metadata(|m| &m.description),
        "release": header.get_metadata(|m| &m.release),
        "language": header.get_metadata(|m| &m.language),
        "tags": header.get_metadata(|m| &m.tags).map(|t| collect_strings(t)),
        "key": header.get_params(|p| &p.key).map(|k| k.to_string()),
        "time": header.get_params(|p| &p.time).map(|t| [t.top, t.bottom]),
        "tempo": header.get_params(|p| &p.tempo),
        "voices": header.get_params(|p| &p.voices).map(|v| {
            v.iter().map(|i| i.value.to_string()).collect::<Vec<_>>()
        }),
    });

    if let Some(map) = json.as_object_mut() {
        map.retain(|_, v| !v.is_null());
    }

    json
}

fn collect_strings(items: &[SymbolRef<String>]) -> Vec<&str> {
    items.iter().map(|i| i.value.as_str()).collect()
}
