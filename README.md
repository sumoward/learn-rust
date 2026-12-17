# learn-rust — Ghost-bus log analyser

A small, finished Rust CLI built as a learning project: it parses Dublin Bus
FOI-style trip logs (CSV or JSON), flags days where lost kilometres breach a
threshold, and emits a ranked report of the worst-performing routes.

This is Day 1 of a one-sample-app-per-day series across my `learn-*` repos.
The use case is real — I have spent about a year pursuing Dublin Bus
Route 14 "ghost buses" through FOI requests — so the sample data is shaped
like the extracts that campaign produces (route, scheduled km, operated km,
cancelled trips). The bundled sample data is illustrative, not official.

## Run it

```bash
cargo run -- data/sample.csv
cargo run -- data/sample.csv --threshold-km 25 --top 5
cargo run -- data/sample.json --format json
cargo test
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

CSV with a header row, or a JSON array of objects:

```csv
date,route,scheduled_km,operated_km,cancelled_trips
2026-11-02,14,512.0,431.5,7
```

`cancelled_trips` is optional. Format is auto-detected from the first
non-whitespace character.

## What this demonstrates (Rust)

- **Ownership/borrowing** — `analyse(&[TripRecord], …)` borrows the input;
  aggregation keys borrow route strings (`BTreeMap<&str, …>`) instead of
  cloning them.
- **Error types** — one `AnalyseError` enum with `Display`,
  `std::error::Error` and `From` impls so `?` composes csv/serde errors.
- **Derive macros** — `clap` (CLI), `serde` (CSV/JSON in, JSON report out).
- **Iterators** — filter/map/sum chains and `sort_by` with `partial_cmp`
  (f64 has no total `Ord`).
- **Lib/bin split** — logic in `src/lib.rs`, I/O shell in `src/main.rs`,
  unit tests beside the code plus integration tests in `tests/`.

See the wiki for extension ideas and AI lessons learned. Wiki page sources
live in [`wiki/`](wiki/) in this repo.

## Community

[Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) ·
[Security](SECURITY.md) · [Accessibility](ACCESSIBILITY.md) · MIT licensed.
