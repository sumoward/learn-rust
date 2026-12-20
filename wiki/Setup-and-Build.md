# Setup and Build

1. Install stable Rust with [rustup](https://rustup.rs/).
2. Clone the repository and open a shell at its root.
3. Run the CSV and JSON samples:

   ```sh
   cargo run -- data/sample.csv --threshold-km 25 --top 5
   cargo run -- data/sample.json --format json
   ```

   The `--` separates Cargo options from arguments to the analyser.
   Use `cargo run -- --help` to list its options. The CSV contains 15
   records; the JSON is a smaller example, not a second copy.

To check a change locally, run the same commands as CI:

```sh
rustup component add rustfmt clippy
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked
cargo test --locked
```

Try `cargo test cancellation_totals_can_exceed_u32` to run a single
regression test by name. `--locked` makes Cargo fail rather than silently
change the versions in `Cargo.lock`.
