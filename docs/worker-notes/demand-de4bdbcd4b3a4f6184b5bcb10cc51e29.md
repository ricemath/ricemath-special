Fix reported generator typing errors without changing numerical behavior.
Inspect the indexed generator and existing lint configuration.
Run type checks, focused Rust tests, and the declared gate.
Reproduced all seven Pyright errors; corrected oracle return and row/bound container annotations.
Focused zeta tests pass; refining numerical protocol to satisfy both Ruff and Pyright without requiring oracle packages in the lint environment.
Regenerated all 48 f64 and 47 f32 rows in memory; exact match with existing data, no data files written.
Complete: Pyright zero errors, Ruff clean, all three focused zeta tests pass, and tools/gate.sh ends GATE GREEN; all 95 generated data rows remain identical.
