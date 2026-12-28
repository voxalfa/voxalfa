use std::{
    io::{self, Read},
    process::ExitCode,
};

use clap::Parser;
use voxalfa_formatter::{Formatter, Injection};
use voxalfa_linker::{Linker, TokenizerOutput};

use crate::{
    error::Result,
    reporter::CliReporter,
    utils::fs::{parse_file, read_file, write_file},
};

#[derive(Parser)]
pub struct LinkParams {
    /// File path
    file: String,
    /// Output path
    #[clap(short, long)]
    output: Option<String>,
    /// Tokenized lyrics in JSON format (reads from stdin when omitted)
    #[clap(short, long)]
    tokens: Option<String>,
    /// Only annotate lyric slots, without linking
    #[clap(short, long)]
    annotate: bool,
}

pub fn execute(params: LinkParams) -> Result<ExitCode> {
    let file = read_file(params.file.into())?;
    let output_path = params.output.as_ref().unwrap_or(&file.path);
    let output = parse_file(&file.content)?;
    let mut cli_reporter = CliReporter::new(1);

    if output.has_syntax_error() {
        cli_reporter.register_diagnostics(&file, output.diagnostics);
        return Ok(cli_reporter.finalize());
    }

    if params.annotate {
        let content = Formatter::new(&output).inject(Injection::slots())?;
        write_file(output_path, content)?;
        return Ok(cli_reporter.finalize());
    }

    let json = match params.tokens {
        Some(path) => read_file(path.into())?.content,
        None => read_stdin()?,
    };

    let tokenizer_output = TokenizerOutput::from_json(&json)?;
    let injection = Injection::slots().metadata("verses", tokenizer_output.verses.len());
    let content = Formatter::new(&output).inject(injection)?;
    let result = Linker::new(&content, &tokenizer_output).link();

    match result {
        Ok((linked, errors)) => {
            write_file(output_path, linked)?;

            if !errors.is_empty() {
                for error in &errors {
                    eprintln!("warning: {error}");
                }

                let total = tokenizer_output.verses.len();

                eprintln!("warning: linked {}/{} verses", total - errors.len(), total);
            }
        }
        Err(error) => {
            if let Some(partial) = error.partial() {
                print!("{partial}");
            }

            cli_reporter.finalize();

            return Err(error.into());
        }
    }

    Ok(cli_reporter.finalize())
}

fn read_stdin() -> Result<String> {
    let mut buffer = String::new();

    io::stdin().read_to_string(&mut buffer)?;

    Ok(buffer)
}
