//! Core logic for the ghost-bus log analyser.
//!
//! The library is deliberately separated from the CLI (`main.rs`) so the
//! parsing and ranking logic can be unit-tested without spawning a process —
//! the standard Rust lib/bin split.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// One scheduled trip from an FOI extract.
///
/// `#[derive(Deserialize)]` lets both the `csv` and `serde_json` crates build
/// this struct directly; field names must match the CSV header / JSON keys.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct TripRecord {
    pub date: String,
    pub route: String,
    pub scheduled_km: f64,
    pub operated_km: f64,
    #[serde(default)]
    pub cancelled_trips: u32,
}

impl TripRecord {
    /// Kilometres scheduled but not operated. Never negative: data errors
    /// where operated > scheduled are clamped to zero rather than hiding
    /// real losses elsewhere in an aggregate.
    pub fn lost_km(&self) -> f64 {
        (self.scheduled_km - self.operated_km).max(0.0)
    }

    pub fn lost_pct(&self) -> f64 {
        if self.scheduled_km <= 0.0 {
            0.0
        } else {
            self.lost_km() / self.scheduled_km * 100.0
        }
    }
}

/// Parsing and analysis errors. The `From` implementations let `?` convert
/// parser errors to this type.
#[derive(Debug)]
pub enum AnalyseError {
    Csv(csv::Error),
    Json(serde_json::Error),
    Empty,
    InvalidThreshold,
    InvalidDistance { record: usize, field: &'static str },
    TotalsOverflow,
}

impl fmt::Display for AnalyseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AnalyseError::Csv(e) => write!(f, "CSV parse error: {e}"),
            AnalyseError::Json(e) => write!(f, "JSON parse error: {e}"),
            AnalyseError::Empty => write!(f, "no trip records found in input"),
            AnalyseError::InvalidThreshold => {
                write!(f, "threshold must be a finite, non-negative number")
            }
            AnalyseError::InvalidDistance { record, field } => {
                write!(
                    f,
                    "record {record}: {field} must be finite and non-negative"
                )
            }
            AnalyseError::TotalsOverflow => write!(f, "trip totals exceed the numeric range"),
        }
    }
}

impl std::error::Error for AnalyseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Csv(e) => Some(e),
            Self::Json(e) => Some(e),
            _ => None,
        }
    }
}

impl From<csv::Error> for AnalyseError {
    fn from(e: csv::Error) -> Self {
        AnalyseError::Csv(e)
    }
}

impl From<serde_json::Error> for AnalyseError {
    fn from(e: serde_json::Error) -> Self {
        AnalyseError::Json(e)
    }
}

/// Parse CSV text with a header row: date,route,scheduled_km,operated_km[,cancelled_trips]
pub fn parse_csv(text: &str) -> Result<Vec<TripRecord>, AnalyseError> {
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    let mut records = Vec::new();
    for result in reader.deserialize() {
        records.push(result?);
    }
    if records.is_empty() {
        return Err(AnalyseError::Empty);
    }
    Ok(records)
}

/// Parse a JSON array of trip records.
pub fn parse_json(text: &str) -> Result<Vec<TripRecord>, AnalyseError> {
    let records: Vec<TripRecord> = serde_json::from_str(text)?;
    if records.is_empty() {
        return Err(AnalyseError::Empty);
    }
    Ok(records)
}

/// Detect format from the first non-whitespace character.
pub fn parse_auto(text: &str) -> Result<Vec<TripRecord>, AnalyseError> {
    let text = text.trim_start_matches('\u{feff}');
    match text.trim_start().chars().next() {
        Some('[') | Some('{') => parse_json(text),
        Some(_) => parse_csv(text),
        None => Err(AnalyseError::Empty),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RouteSummary {
    pub route: String,
    pub days: usize,
    pub scheduled_km: f64,
    pub operated_km: f64,
    pub lost_km: f64,
    pub lost_pct: f64,
    pub cancelled_trips: u64,
    /// Days where lost_km exceeded the breach threshold.
    pub breach_days: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub threshold_km: f64,
    pub total_records: usize,
    pub total_lost_km: f64,
    pub total_cancelled_trips: u64,
    /// Routes ranked worst-first by lost percentage.
    pub routes: Vec<RouteSummary>,
    /// Individual records breaching the threshold, worst first.
    pub breaches: Vec<TripRecord>,
}

/// Aggregate records by route and flag breaches.
///
/// Takes a slice (`&[TripRecord]`) — borrowing, not owning — so the caller
/// keeps its data and no clone of the whole input is needed.
///
/// Returns an error for invalid distances or threshold, or if totals overflow.
pub fn analyse(records: &[TripRecord], threshold_km: f64) -> Result<Report, AnalyseError> {
    if !threshold_km.is_finite() || threshold_km < 0.0 {
        return Err(AnalyseError::InvalidThreshold);
    }

    // BTreeMap keeps routes in deterministic (sorted) order before ranking.
    let mut by_route: BTreeMap<&str, RouteSummary> = BTreeMap::new();
    let mut total_cancelled_trips = 0_u64;
    for (i, r) in records.iter().enumerate() {
        for (field, km) in [
            ("scheduled_km", r.scheduled_km),
            ("operated_km", r.operated_km),
        ] {
            if !km.is_finite() || km < 0.0 {
                return Err(AnalyseError::InvalidDistance {
                    record: i + 1,
                    field,
                });
            }
        }
        total_cancelled_trips = total_cancelled_trips
            .checked_add(u64::from(r.cancelled_trips))
            .ok_or(AnalyseError::TotalsOverflow)?;

        let entry = by_route
            .entry(r.route.as_str())
            .or_insert_with(|| RouteSummary {
                route: r.route.clone(),
                days: 0,
                scheduled_km: 0.0,
                operated_km: 0.0,
                lost_km: 0.0,
                lost_pct: 0.0,
                cancelled_trips: 0,
                breach_days: 0,
            });
        entry.days += 1;
        entry.scheduled_km += r.scheduled_km;
        entry.operated_km += r.operated_km;
        let lost_km = r.lost_km();
        entry.lost_km += lost_km;
        entry.cancelled_trips += u64::from(r.cancelled_trips);
        if lost_km > threshold_km {
            entry.breach_days += 1;
        }
    }

    let mut routes: Vec<RouteSummary> = by_route.into_values().collect();
    for route in &mut routes {
        if !route.scheduled_km.is_finite()
            || !route.operated_km.is_finite()
            || !route.lost_km.is_finite()
        {
            return Err(AnalyseError::TotalsOverflow);
        }
        route.lost_pct = if route.scheduled_km > 0.0 {
            route.lost_km / route.scheduled_km * 100.0
        } else {
            0.0
        };
    }
    routes.sort_by(|a, b| b.lost_pct.total_cmp(&a.lost_pct));

    let total_lost_km: f64 = records.iter().map(|r| r.lost_km()).sum();
    if !total_lost_km.is_finite() {
        return Err(AnalyseError::TotalsOverflow);
    }

    let mut breaches: Vec<TripRecord> = records
        .iter()
        .filter(|r| r.lost_km() > threshold_km)
        .cloned()
        .collect();
    breaches.sort_by(|a, b| b.lost_km().total_cmp(&a.lost_km()));

    Ok(Report {
        threshold_km,
        total_records: records.len(),
        total_lost_km,
        total_cancelled_trips,
        routes,
        breaches,
    })
}

/// Human-readable ranked report (also the README terminal demo).
pub fn format_report(report: &Report, top: usize) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "Ghost-bus report: {} records, {:.1} lost km, {} cancelled trips\n",
        report.total_records, report.total_lost_km, report.total_cancelled_trips
    ));
    out.push_str(&format!(
        "Breach threshold: > {:.1} lost km in a day ({} breaches)\n\n",
        report.threshold_km,
        report.breaches.len()
    ));
    out.push_str("Routes ranked by lost % (worst first):\n");
    for (i, r) in report.routes.iter().enumerate() {
        out.push_str(&format!(
            "{}. Route {:<6} {:>5.1}% lost  ({:.1}/{:.1} km over {} days, {} breach days, {} cancelled)\n",
            i + 1,
            r.route.escape_debug().to_string(),
            r.lost_pct,
            r.lost_km,
            r.scheduled_km,
            r.days,
            r.breach_days,
            r.cancelled_trips
        ));
    }
    if top > 0 && !report.breaches.is_empty() {
        out.push_str(&format!(
            "\nWorst breach days (top {}):\n",
            top.min(report.breaches.len())
        ));
        for b in report.breaches.iter().take(top) {
            out.push_str(&format!(
                "- {} route {}: {:.1} km lost ({:.1}% of {:.1} km), {} cancelled\n",
                b.date.escape_debug(),
                b.route.escape_debug(),
                b.lost_km(),
                b.lost_pct(),
                b.scheduled_km,
                b.cancelled_trips
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(route: &str, scheduled: f64, operated: f64) -> TripRecord {
        TripRecord {
            date: "2026-11-01".into(),
            route: route.into(),
            scheduled_km: scheduled,
            operated_km: operated,
            cancelled_trips: 0,
        }
    }

    #[test]
    fn lost_km_clamps_negative() {
        assert_eq!(rec("14", 100.0, 110.0).lost_km(), 0.0);
        assert_eq!(rec("14", 100.0, 80.0).lost_km(), 20.0);
    }

    #[test]
    fn parse_csv_with_header() {
        let csv = "date,route,scheduled_km,operated_km,cancelled_trips\n2026-11-01,14,500,420,6\n";
        let records = parse_csv(csv).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].route, "14");
        assert_eq!(records[0].cancelled_trips, 6);
    }

    #[test]
    fn parse_json_and_auto_detect() {
        let json = r#"[{"date":"2026-11-01","route":"14","scheduled_km":500,"operated_km":420}]"#;
        let records = parse_auto(json).unwrap();
        assert_eq!(records[0].cancelled_trips, 0); // serde default
    }

    #[test]
    fn empty_input_is_an_error() {
        assert!(matches!(
            parse_csv("date,route,scheduled_km,operated_km\n"),
            Err(AnalyseError::Empty)
        ));
        assert!(matches!(parse_json("[]"), Err(AnalyseError::Empty)));
    }

    #[test]
    fn analyse_ranks_worst_route_first_and_flags_breaches() {
        let records = vec![
            rec("14", 500.0, 400.0),
            rec("46A", 500.0, 490.0),
            rec("14", 500.0, 480.0),
        ];
        let report = analyse(&records, 50.0).unwrap();
        assert_eq!(report.routes[0].route, "14");
        assert_eq!(report.routes[0].breach_days, 1);
        assert_eq!(report.breaches.len(), 1);
        assert_eq!(report.total_lost_km, 130.0);
    }
}
