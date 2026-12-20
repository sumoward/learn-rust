# Learning Notes

Work through the source with these ten short lessons. Try each exercise
on a scratch branch.

1. **Cargo gives you a library and a binary.** Unlike putting everything
   in a Python or Ruby script, this project separates importable logic in
   `src/lib.rs` from command-line I/O in `src/main.rs`. Run
   `cargo test --lib` and `cargo test --test integration` to see the split.
2. **Structs say what a record contains.** A JavaScript object may gain
   keys at runtime; `TripRecord` declares its fields up front. Change
   a JSON route ID from `"14"` to `14` in a copy of the sample and run it.
   Serde reports the type mismatch instead of coercing the number.
3. **Assignment can move a value.** In Java or Python, assigning another
   variable to an object usually means another reference to it. Rust moves
   the owned `Vec<TripRecord>` in `let moved = records;`. Try using
   `records.len()` after that; then replace the assignment with
   `let borrowed = &records;` and use both names.
4. **Borrow instead of copying.** `analyse(&records, 50.0)` receives
   a shared slice, `&[TripRecord]`. It can read the elements, not mutate
   them, and the caller can still use the vector afterward. Try analysing
   the same vector at two thresholds without cloning it.
5. **Borrow locally; own what you return.** The map's `&str` keys refer
   to route strings owned by the input. The report deliberately clones the
   route name once per summary and clones only breach records. Try changing
   the report to store a reference: the compiler will ask how long the
   referenced data must live.
6. **`Option` models absence.** `chars().next()` returns `Some(char)`
   or `None`, unlike JavaScript's `undefined` or Ruby's `nil` being
   returned where you expected a value. Trace the `None` case with an empty
   input file. Find `checked_add`, where `None` instead means overflow.
7. **`Result` models failure.** Instead of throwing, the parser returns
   `Ok(records)` or `Err(error)`. `result?` returns early on the error
   path and unwraps the success value. Follow a malformed CSV row through
   the parser's `?` and the CLI's `match`. Why is no report printed?
8. **Traits specify behavior.** A trait is interface-like (think Java),
   but an `impl` can be separate from the type declaration. `Display`
   gives `AnalyseError` a human-readable format, and `From<csv::Error>`
   lets `?` convert a CSV error. Find where `{e}` invokes `Display`.
   Compare that manual impl with Serde's generated `Deserialize` impl.
9. **Iterators compose without intermediate arrays.** Rust's `filter`
   and `map` are lazy, like Python generator expressions, Ruby's
   `Enumerator::Lazy`, or Java streams. In the breach pipeline, `collect`
   consumes the iterator and builds a vector; `cloned` comes after
   `filter` so only matching records are copied. Explain what would change
   if those two calls were swapped.
10. **Types aren't domain validation.** `f64` admits NaN even though
    the analyser does not. And valid `u32` fields can overflow a `u32`
    sum. Run the numeric regression tests, then add a record exactly on a
    threshold of your choice and test that it is not reported as a breach.
