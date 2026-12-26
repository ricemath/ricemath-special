Start: resolving 14 conflicted files merging dev-001; inspect markers, keep both sides.
gen_capi.py resolved; next lib.rs, gen_csharp.py, then generated files
lib.rs, gen_capi.py resolved; next gen_csharp.py + generated
regenerated capi header, csharp, matlab; README markers remain, then java, R
java resolved; regen csharp; then R, CHANGELOG
R, CHANGELOG done; verifying: markers, gen --check, cargo check capi
final: all 14 files resolved, no markers; gen_capi --check, gen_mex --check, cargo check, capi zeta_complex test pass
