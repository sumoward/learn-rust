# learn-rust — Ghost-bus log analyser

A small, finished Rust CLI built as a learning project: it parses Dublin Bus
FOI-style trip logs (CSV or JSON), flags days where lost kilometres breach a
threshold, and emits a ranked report of the worst-performing routes.

This is part of a one-sample-app-per-day series across my `learn-*` repos.
The use case is real — I have spent about a year pursuing Dublin Bus
Route 14 "ghost buses" through FOI requests — so the sample data is shaped
like the extracts that campaign produces (route, scheduled km, operated km,
cancelled trips). The bundled sample data is illustrative, not official.

## Run it

Install stable Rust with [rustup](https://rustup.rs/), then run these from
the repository root:

```bash
cargo run -- data/sample.csv
cargo run -- data/sample.csv --threshold-km 25 --top 5
cargo run -- data/sample.json --format json
```

For the same checks as [CI](.github/workflows/ci.yml):

```bash
rustup component add rustfmt clippy
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked
cargo test --locked
```

## Terminal demo

```text
$ cargo run -- data/sample.csv
Ghost-bus report: 15 records, 576.4 lost km, 48 cancelled trips
Breach threshold: > 50.0 lost km in a day (4 breaches)

Routes ranked by lost % (worst first):
1. Route 14      13.5% lost  (344.6/2560.0 km over 5 days, 4 breach days, 29 cancelled)
2. Route 46A      4.2% lost  (133.2/3200.0 km over 5 days, 0 breach days, 11 cancelled)
3. Route 15       3.4% lost  (98.6/2900.0 km over 5 days, 0 breach days, 8 cancelled)

Worst breach days (top 4):
- 2026-11-04 route 14: 113.8 km lost (22.2% of 512.0 km), 9 cancelled
- 2026-11-02 route 14: 80.5 km lost (15.7% of 512.0 km), 7 cancelled
- 2026-11-06 route 14: 70.3 km lost (13.7% of 512.0 km), 6 cancelled
- 2026-11-03 route 14: 57.0 km lost (11.1% of 512.0 km), 5 cancelled
```

## Input format

UTF-8 CSV with a header row, or a UTF-8 JSON array of objects. Each row
represents one day for one route; the analyser counts rows, so pre-aggregate
or deduplicate the data if it contains multiple rows for the same route and date.

```csv
date,route,scheduled_km,operated_km,cancelled_trips
2026-11-02,14,512.0,431.5,7
```

Use `YYYY-MM-DD` dates and text route IDs (including quoted route IDs in JSON,
e.g. `"14"`). The analyser uses dates and route IDs as labels without calendar
validation. Omit the `cancelled_trips` column or JSON key to default to zero.
Format is auto-detected from the first non-whitespace character after an optional
UTF-8 byte order mark. The tool reads the whole file into memory.

Distances and `--threshold-km` must be finite and non-negative. A breach is
strictly greater than the threshold (default: 50 km). If operated distance
exceeds scheduled distance, that row counts as zero lost km; it does not cancel
out losses on other days. Routes rank by total lost km divided by total
scheduled km, not by an average of the daily percentages. A route with zero
scheduled km reports 0% lost. `--top` affects only the text list of breach
details (0 hides it); JSON always includes every breach. The JSON fixture is a
smaller extract of the CSV sample.

## What this demonstrates (Rust)

- **Ownership/borrowing** — `analyse(&[TripRecord], …)` borrows the input;
  aggregation keys borrow route strings (`BTreeMap<&str, …>`) instead of
  cloning them.
- **Error types** — one `AnalyseError` enum with `Display`,
  `std::error::Error` and `From` impls so `?` propagates and converts
  csv/serde errors.
- **Derive macros** — `clap` (CLI), `serde` (CSV/JSON in, JSON report out).
- **Iterators** — filter/map/sum chains and `sort_by` with `f64::total_cmp`
  for an explicit float ordering.
- **Lib/bin split** — logic in `src/lib.rs`, I/O shell in `src/main.rs`,
  unit tests beside the code plus integration tests in `tests/`.

Start with the [wiki learning notes](wiki/Learning-Notes.md) for a guided
walkthrough for JavaScript, Java, Python and Ruby developers, or see the
[AI lessons learned](wiki/AI-Lessons-Learned.md) and [extension ideas](wiki/Ideas.md).

## Community

[Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) ·
[Security](SECURITY.md) · [Accessibility](ACCESSIBILITY.md) · MIT licensed.
