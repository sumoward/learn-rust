//! CLI shell: argument parsing and I/O only. All logic lives in lib.rs.

use clap::{Parser, ValueEnum};
use ghost_bus_analyser::{analyse, format_report, parse_auto};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Clone, ValueEnum)]
enum OutputFormat {
    Text,
    Json,
}

/// Analyse Dublin Bus FOI trip logs and flag lost-kilometre breaches.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    /// CSV or JSON file of trip records (date, route, scheduled_km, operated_km[, cancelled_trips])
    input: PathBuf,

    /// A day counts as a breach when lost km exceeds this threshold
    #[arg(long, default_value_t = 50.0, allow_negative_numbers = true)]
    threshold_km: f64,

    /// How many worst breach days to list in text output
    #[arg(long, default_value_t = 10)]
    top: usize,

    /// Output format
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,
}

fn main() -> ExitCode {
    let args = Args::parse();

    // `?` cannot be used in main returning ExitCode, so match explicitly
    // and turn errors into a clean message + non-zero exit, no panic.
    let text = match fs::read_to_string(&args.input) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: cannot read {}: {e}", args.input.display());
            return ExitCode::FAILURE;
        }
    };
    let records = match parse_auto(&text) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    let report = match analyse(&records, args.threshold_km) {
        Ok(report) => report,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut stdout = io::stdout().lock();
    let written = match args.format {
        OutputFormat::Text => write!(stdout, "{}", format_report(&report, args.top)),
        OutputFormat::Json => match serde_json::to_string_pretty(&report) {
            Ok(json) => writeln!(stdout, "{json}"),
            Err(e) => {
                eprintln!("error: cannot serialise report: {e}");
                return ExitCode::FAILURE;
            }
        },
    };
    match written.and_then(|()| stdout.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: cannot write report: {e}");
            ExitCode::FAILURE
        }
    }
}
