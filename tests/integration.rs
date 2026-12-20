//! Integration tests: exercise the public library API the way the CLI does,
//! including the bundled sample data.

use ghost_bus_analyser::{analyse, format_report, parse_auto, parse_csv, AnalyseError};
use std::process::{Command, Output};

#[test]
fn sample_csv_produces_ranked_report() {
    let csv = include_str!("../data/sample.csv");
    let records = parse_csv(csv).expect("sample CSV should parse");
    assert!(records.len() >= 10);

    let report = analyse(&records, 50.0).expect("sample records should analyse");
    // Route 14 is the worst performer in the sample data by design.
    assert_eq!(report.routes[0].route, "14");
    assert!(!report.breaches.is_empty());
    // Breaches are worst-first.
    assert!(report.breaches[0].lost_km() >= report.breaches[report.breaches.len() - 1].lost_km());

    let text = format_report(&report, 5);
    assert!(text.contains("Ghost-bus report"));
    assert!(text.contains("Route 14"));
}

#[test]
fn sample_json_matches_csv_shape() {
    let json = include_str!("../data/sample.json");
    let records = parse_auto(json).expect("sample JSON should parse");
    assert!(records.iter().all(|r| r.scheduled_km > 0.0));
}

#[test]
fn malformed_input_errors_instead_of_panicking() {
    assert!(parse_csv("not,a,valid\nheader,row,here\n").is_err());
    assert!(parse_auto("[{\"route\": 14}]").is_err());
}

#[test]
fn auto_detection_accepts_bom_and_reports_whitespace_only_as_empty() {
    for sample in [
        include_str!("../data/sample.csv"),
        include_str!("../data/sample.json"),
    ] {
        assert_eq!(
            parse_auto(&format!("\u{feff}{sample}")).unwrap(),
            parse_auto(sample).unwrap()
        );
    }
    assert!(matches!(parse_auto(" \t\r\n"), Err(AnalyseError::Empty)));
}

#[test]
fn rejects_invalid_distances_and_overflowing_totals() {
    let header = "date,route,scheduled_km,operated_km\n";
    for (scheduled, operated, field) in [
        ("NaN", "0", "scheduled_km"),
        ("100", "inf", "operated_km"),
        ("100", "-1", "operated_km"),
    ] {
        let records =
            parse_csv(&format!("{header}2026-11-01,14,{scheduled},{operated}\n")).unwrap();
        assert!(matches!(
            analyse(&records, 50.0),
            Err(AnalyseError::InvalidDistance { record: 1, field: invalid }) if invalid == field
        ));
    }
    for second_route in ["14", "15"] {
        let records = parse_csv(&format!(
            "{header}2026-11-01,14,1e308,0\n2026-11-02,{second_route},1e308,0\n"
        ))
        .unwrap();
        assert!(matches!(
            analyse(&records, 50.0),
            Err(AnalyseError::TotalsOverflow)
        ));
    }
}

#[test]
fn cancellation_totals_can_exceed_u32_and_threshold_is_strict() {
    let csv = "date,route,scheduled_km,operated_km,cancelled_trips\n\
               2026-11-01,14,100,50,4294967295\n\
               2026-11-02,14,100,49,1\n";
    let records = parse_csv(csv).unwrap();
    let report = analyse(&records, 50.0).unwrap();
    assert_eq!(report.total_cancelled_trips, 4_294_967_296);
    assert_eq!(report.routes[0].cancelled_trips, 4_294_967_296);
    assert_eq!(report.breaches.len(), 1);
    assert_eq!(report.breaches[0].date, "2026-11-02");
}

#[test]
fn report_escapes_control_characters_from_input() {
    let records = parse_auto(
        r#"[{"date":"first\nline","route":"\u001b[2J","scheduled_km":100,"operated_km":0}]"#,
    )
    .unwrap();
    let report = analyse(&records, 50.0).unwrap();
    let text = format_report(&report, 1);
    assert!(!text.contains('\u{1b}'));
    assert!(text.contains(r"first\nline"));
    assert_eq!(text.matches(r"\u{1b}[2J").count(), 2);
}

fn run_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ghost-bus-analyser"))
        .args(args)
        .output()
        .expect("CLI should run")
}

#[test]
fn cli_rejects_non_finite_and_negative_thresholds() {
    for threshold in ["NaN", "inf", "-1"] {
        let output = run_cli(&["data/sample.csv", "--threshold-km", threshold]);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("finite, non-negative"));
    }
}

#[test]
fn cli_top_zero_hides_text_details_but_not_json_breaches() {
    let text = run_cli(&["data/sample.csv", "--top", "0"]);
    assert!(text.status.success());
    assert!(String::from_utf8_lossy(&text.stdout).contains("(4 breaches)"));
    assert!(!String::from_utf8_lossy(&text.stdout).contains("Worst breach days"));

    let json = run_cli(&["data/sample.csv", "--top", "0", "--format", "json"]);
    assert!(json.status.success());
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(report["breaches"].as_array().unwrap().len(), 4);
}

#[cfg(target_os = "linux")]
#[test]
fn cli_reports_stdout_write_failures_without_panicking() {
    let full = std::fs::File::options()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-bus-analyser"))
        .arg("data/sample.csv")
        .stdout(full)
        .stderr(std::process::Stdio::piped())
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("error: cannot write report: "));
}
