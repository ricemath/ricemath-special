6 mutants not caught before this row, 2 killed by this row, 4 listed as equivalent.

The private-helper test
`gamma_ratio::threshold_exact_tests::threshold_ratio_obeys_integer_recurrence`
uses the exact identities `Gamma(11) / Gamma(10) = 10` and
`Gamma(10) / Gamma(11) = 1/10`, with a four-epsilon relative bound.
Both argument orders put one argument exactly at the Stirling threshold.
The public function uses its direct-gamma path for these arguments, so this
check belongs in the module's test section. No production expression was changed.

| Location | Mutation | Reason for equivalence |
|---|---|---|
| `src/incomplete_gamma.rs:169`, `gamma_pq`, `ONE.copysign(x) < ZERO` | `<` to `<=` | For the sealed `f32` and `f64` implementations, `ONE.copysign(x)` is exactly +1 or -1, so equality with zero is impossible. |
| `src/polygamma.rs:94`, `digamma_core`, `x < ZERO` | `<` to `<=` | The public caller rejects both signed zeros through `is_pole`, and the recursive reflection argument `1 - x` is positive, so zero cannot reach this comparison. |
| `src/polygamma.rs:157`, `trigamma_core`, `x < ZERO` | `<` to `<=` | The public caller rejects both signed zeros through `is_pole`, and the recursive reflection argument `1 - x` is positive, so zero cannot reach this comparison. |
| `src/polygamma.rs:222`, `polygamma`, `x < ZERO` | `<` to `<=` | Orders 0 and 1 delegate before this check, and all other accepted orders reject both signed zeros through `is_pole` before this comparison. |

| Location | Mutation | Killing check |
|---|---|---|
| `src/gamma_ratio.rs:58:10`, `exp_ln_gamma_ratio`, `a < xs` | `<` to `<=` | The exact reciprocal recurrence checks the helper at `(10, 11)` against `1/10`. |
| `src/gamma_ratio.rs:58:20`, `exp_ln_gamma_ratio`, `b < xs` | `<` to `<=` | The exact forward recurrence checks the helper at `(11, 10)` against `10`. |

`tests/mutants_13_polygamma_gamma_ratio.rs` checks the observable signed-zero
contracts for both floating types: the polygamma functions report `NoValue`
at either zero; incomplete gamma rejects negative zero as `InvalidInput` for
`x`, while positive zero returns the exact tail endpoints. These checks support
the equivalence arguments; they do not claim to distinguish equivalent code.

## Timeout review

Locations below refer to the production lines, which this row leaves unchanged.
An integer overflow panic in a debug build is not an iteration limit.

| Location | Mutation | Explicit iteration limit and termination |
|---|---|---|
| `src/polygamma.rs:231`, `polygamma`, `x + steps < target` | `+` to `-` | None: for an input below the target, subtracting an increasing counter keeps the loop condition true until counter overflow. |
| `src/polygamma.rs:234`, `polygamma`, `steps += 1` | `+=` to `*=` | None: the counter stays zero, so an initially true condition remains true forever. |
| `src/polygamma.rs:234`, `polygamma`, `steps += 1` | `+=` to `-=` | None: decrementing the counter cannot progress toward the target and instead reaches integer overflow. |
| `src/polygamma.rs:290`, `zeta_sum`, `q + n < 10 + s` | `+` to `-` | None: subtracting the counter prevents progress toward the target unless the independent nonfinite-sum or zero-term return fires. |
| `src/polygamma.rs:294`, `zeta_sum`, nonfinite-sum or zero-term return | `\|\|` to `&&` | None: the conjunction suppresses either early exit by itself, leaving a counter that may overflow or stagnate after floating-point rounding for a very large target. |
| `src/polygamma.rs:297`, `zeta_sum`, `n += 1` | `+=` to `*=` | None: the counter stays zero and a nonzero finite first term prevents the early return until sum overflow, which can take impractically many iterations or never occur after rounding stagnation. |

The real polygamma recurrence has `n <= 64` and a target at most 74, so its
increasing counter crosses the target promptly. The real `zeta_sum` also has no
explicit iteration cap; its loop condition and independent early returns govern
termination. These observations are code inspection, not a claim that all six
timeout mutations ran to completion.

## Validation

The initial broad sweep confirmed both threshold mutations as `MISSED` before
the strengthened assertion. The broad command enumerates 623 mutations and
cannot complete twice within this task's session budget. Its initial pass was
interrupted; the six supplied comparison mutations are checked separately.
A complete broad rerun is still needed to establish whether there are additional
missed mutations outside the supplied six. No full-sweep success is claimed.

The final filtered cargo-mutants run confirms the two threshold mutations are
caught, with four misses matching the four equivalence entries and no timeouts.
Each was also tested manually in an isolated copy: the reciprocal case
failed with `0.0999999999999999` and the forward case with
`10.00000000000001`. These are observed failing results, not reference values;
the references are the exact recurrence identities above.

Reproduce the six-case verification with cargo-mutants 27.1.0:

```sh
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-special \
  -f src/polygamma.rs -f src/gamma_ratio.rs -f src/incomplete_gamma.rs \
  --no-shuffle -j 2 \
  -F '(:58:(10|20):|:169:27:|:94:10:|:157:10:|:222:10:).*replace < with <=' \
  -o target/mutants-polygamma-gamma-ratio-final
```

Two jobs honor the repository CPU limit. The four equivalent misses make this
command exit 2; its result is six tested, two caught, four missed, zero timeouts.

The new tests pass in ordinary and no_std Rust runs (0.00 seconds each).
The gate passed every check through XLL compilation and lint, then failed at
its final Wine harness because wineserver cannot create its socket directory
under read-only `/run/user/1000/wine`. Redirecting `XDG_RUNTIME_DIR` and `TMPDIR`
did not change that path. `GATE GREEN` was not reached.
Earlier environment failures were resolved by writable caches under `target/`
and routing the read-only `git archive` call to `/usr/bin/git`, whose piped
archive is valid; the Git shim's piped archive was invalid. The gate script
and protected files were not changed.
