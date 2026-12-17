# AI Lessons Learned

What the AI got wrong, and what Rust taught:

1. **No toolchain installed.** The build machine had no `cargo`/`rustc`.
   Lesson: verify the toolchain before writing code; installing via
   rustup (minimal profile) took seconds and unblocked real test runs —
   never ship Rust that has not been compiled.
2. **f64 has no `Ord`.** The first instinct, `sort_by(|a, b| b.lost_pct.cmp(&a.lost_pct))`,
   does not compile: floats are only `PartialOrd` (NaN). The idiomatic fix
   is `partial_cmp(...).unwrap_or(Ordering::Equal)`. Rust forces you to
   decide what NaN means instead of silently mis-sorting.
3. **Borrowed map keys.** Aggregating into `BTreeMap<&str, RouteSummary>`
   avoids cloning every route string, but the summary struct still owns its
   own `route: String` for the report — mixing borrowed keys with owned
   values is normal, and the borrow checker keeps the lifetimes honest.
4. **Error enum boilerplate is the point.** Writing `Display`, `Error` and
   two `From` impls by hand (instead of reaching for `anyhow`/`thiserror`)
   shows exactly what those crates generate. For a learning repo, hand-rolled
   first, crate second.
5. **`main` returning `ExitCode`** instead of `Result` gives clean stderr
   messages with no `Debug`-formatted error dump — better CLI manners, at
   the cost of explicit `match` instead of `?`.
6. **Clamping vs. trusting data.** `lost_km()` clamps negatives to zero so
   one bad row (operated > scheduled) cannot mask real losses in totals —
   a domain decision the type system will not make for you.
7. **Serde defaults.** `#[serde(default)]` on `cancelled_trips` lets older
   extracts without that column still parse — schema evolution for free.
