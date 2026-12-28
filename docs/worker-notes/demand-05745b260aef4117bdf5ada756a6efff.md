Plan: remove casts (checked order helper), float_cmp, neg_cmp lints in examples/validation_report.rs.
Keep indexing_slicing (macro closures use a[0] on fixed-layout rows) and too_many_lines (entries() is one flat table) with honest reasons; baseline 6 -> 2.
Will run cargo clippy --example validation_report and the example's unit tests only (not the gate).
