# Topics and Structure

Read in this order to follow one record from file to report:

| Where | What to look for |
| --- | --- |
| `src/main.rs` — `Args`, `main` | Clap derives the argument parser. The binary reads a path, chooses text or JSON output and maps errors to exit status. |
| `src/lib.rs` — `TripRecord`, `parse_auto` | Serde deserializes an owned struct from CSV or JSON. The format sniff uses the first non-whitespace character. |
| `src/lib.rs` — `analyse` | A borrowed slice goes in. Validate distances, group by route, compute lost percentages and rank breaches. The resulting report owns its route summaries and breach records. |
| `src/lib.rs` — `format_report` | Text output gets a limited breach list; JSON serializes the whole report. |
| `src/lib.rs` — `mod tests`, and `tests/integration.rs` | Unit tests live next to the code; integration tests use the library's public API and launch the binary. |
| `data/sample.csv`, `data/sample.json` | Small, illustrative FOI-style fixtures. |

Continue with [Learning notes](Learning-Notes) to work through the Rust idioms.
