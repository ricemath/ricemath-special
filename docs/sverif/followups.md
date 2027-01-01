# Remaining verification work

Independent recheck: 2027-01-01. Grade B. The current statement results, executed
commands and closing evidence are in [report.md](report.md), under Independent
final recheck. This replaces the earlier repair narrative; it does not change
the frozen checklist or authorize implementation repairs.

| Finding | Disposition and evidence |
|---|---|
| F1 | repaired and closed: `report_has_no_unexplained_numerical_skips` and the API/binding and documentation inventory checks pass. Residual claims are assigned below. |
| F2 | repaired and closed: unignored `binomial_invalid_n_names_n` passes. |
| F3 | partly repaired; open grade B: `adjacent_sweeps_are_fresh` and C `all_44_c_symbols_replay_independent_fresh_rows` pass. Reflection, derivative and 44-symbol C numeric gaps are closed. The universal D3 edge/rounding coverage and D5.17 endpoint-pair coverage cannot be closed by this finite sample; supply independently referenced edge classifications and a per-binding validation/rounding matrix. Fresh X remains absent despite the now-available scipy import. |
| F4 | historical environment issue repaired; current verification open grade B: `tools/gate.sh` must run in the factory, exit 0 and end with GATE GREEN. This session explicitly prohibits the full gate; its historical pass cannot certify the changed head. |
| F5 | repaired and closed: `closure::scoped_item_docs_state_units_precision_and_spec` passes for 44 scoped items, with caller-type witnesses. Unread source records remain explicit. |
| F6 | partly repaired; open grade B: `closure::support_items_have_executable_examples` and VERSION/Float doctests pass. Supply a complete mapping from each scoped Rust and binding support item to its applicable executed documented example; these two doctests do not establish all of D6.3. |
| F7 | repaired and closed: `closure::binding_documents_explain_infinite_log_erfc` and `readme_states_scope_and_f32_rule` pass; all five named pages state the exception. |
| F8 | partly repaired; open grade B: `replay_rejects_subtle_factor_mutations_in_both_types` and `all_fresh_replays_reject_subtle_factors` pass for all 21/44 functions in both types. Finish the assertion/property-level nonvacuity and tolerance audit; per-function factor rejection does not prove every assertion. |
| F9 / D1.14 | repaired and closed: `python3 -I tools/sverif/upstream_inventory.py --check` verifies 730 callables; the Rust inventory test confirms versions, uniqueness and scoped mappings. Neither remains an explicit undecided classification, as permitted by D1.14. |

Source limits: no handbook/DLMF text was read during this recheck. The provenance
record has unchecked DLMF terms and no supplied permitted handbook text; retain
that limit rather than asserting a read source. Independent oracle values use
the permitted pinned packages. No missing-input request is required to report
these limits accurately. No implementation correction is authorized here.
