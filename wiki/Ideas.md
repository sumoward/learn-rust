# Ideas

Extension ideas found while building:

1. **Real FOI schema adapter** — map the actual NTA/Dublin Bus extract
   columns onto `TripRecord` so campaign data drops straight in.
2. **Streaming reader** — current parser loads the whole file; switch to
   `csv::Reader` over a `BufReader` iterator for multi-year extracts
   without holding everything in memory (borrowing makes this interesting:
   records would be owned one at a time).
3. **Weekday/weekend split** — group breaches by day type; ghost buses may
   cluster on particular rosters.
4. **Contract-threshold mode** — flag against a percentage-of-scheduled
   threshold (how PSO contracts usually phrase it), not just absolute km.
5. **Markdown/HTML report** — emit a shareable table for TDs/media, ranked
   with the worst days highlighted.
6. **Property tests** — `proptest` to prove totals always equal the sum of
   parts and ranking is stable.
7. **Parallel parsing with rayon** — overkill at this size, but a good
   excuse to learn fearless concurrency on per-route aggregation.
