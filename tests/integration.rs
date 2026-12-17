//! Integration tests: exercise the public library API the way the CLI does,
//! including the bundled sample data.

use ghost_bus_analyser::{analyse, format_report, parse_auto, parse_csv};

#[test]
fn sample_csv_produces_ranked_report() {
    let csv = include_str!("../data/sample.csv");
    let records = parse_csv(csv).expect("sample CSV should parse");
    assert!(records.len() >= 10);

    let report = analyse(&records, 50.0);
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
