# Build Log

## 2026-12-17 — Day 1

- Verified live repo: scaffold only (10 standard files), head `882d832`,
  default branch `master`. No sample app yet, safe to build.
- Installed Rust stable via rustup (minimal profile) — no toolchain was
  present on the build machine.
- Built `ghost-bus-analyser`: `src/lib.rs` (parse CSV/JSON, aggregate by
  route, flag breaches, format report), `src/main.rs` (clap CLI),
  sample data in `data/`. CI workflow is ready at `docs/github-actions-ci.yml` but could not be pushed to `.github/workflows/` — the GitHub App lacks the workflows permission (403 on tree creation); move it into place from a signed-in session to enable CI.
- Tests: 5 unit + 3 integration, all passing. Demo run on sample data
  ranks Route 14 worst (13.5% lost, 4 breach days).
- Community standards: README rewritten, `ACCESSIBILITY.md` added (the one
  missing file); existing LICENSE/CONTRIBUTING/SECURITY/CODE_OF_CONDUCT and
  templates left untouched.
- Wiki sources updated in `wiki/` (Home, Ideas, AI-Lessons-Learned,
  Build-Log). Publishing to the GitHub wiki UI needs a browser session;
  sources are the canonical copy until then.
- About description/topics and default-branch rename (master → main) are
  not exposed by the connector; flagged for the community-standards job /
  manual pass.
