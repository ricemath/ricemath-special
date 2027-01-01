# Exact numbers in the Rust sources

An exact number has no measurement in it: an integer, a fraction of two integers in a formula, a number
that a standard defines, a mathematical constant. It is rounded to the float type one time only.

## Rule

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with one constant.
- e. A mathematical constant comes from `core::f64::consts` (or `f32`), or it is one constant with 17 significant digits and its exact formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: it is written as the source prints it, with the mark `cited`.

## Check

`tools/check_exact_numbers.py` (gate step 15) reads the files of `tools/exact_scope.txt` up to a line
`#[cfg(test)]`, without comments, strings and character literals. A decimal literal passes when its value is
an integer or has a power of two as denominator, or when a mark covers it:

- `// cited: <source>` on the line, or lines between `// cited-begin: <source>` and `// cited-end` (rule g).
- `// exact-ok: <reason>` on the line: only a tolerance or a limit of an algorithm, never a number of a formula.
- Lines between `// exact-ok-begin: <reason>` and `// exact-ok-end`: only a table of constants of rule e.

A mark with no text stops the check. `--self-test` checks the passing and failing forms in memory.
A task that adds a source file with new functions adds its path to the scope.

## Scope

The scope has 15 hand-written source files. These files are not in the scope, with the number of refused
literals; a later task corrects them:

- `src/fresnel_trig_consts.rs` (672)
- `src/bessel_zeros_table.rs` (303)
- `src/zeta_complex/consts.rs` (65)
- `src/hyp2f1.rs` (16)
- `src/bessel_real.rs` (11)
- `src/bessel.rs` (7)
- `src/zeta_complex/mod.rs` (7)
- `src/uncertain.rs` (6)
- `src/airy_consts.rs` (5)
- `src/ei_consts.rs` (5)
- `src/incomplete_gamma.rs` (5)
- `src/expint_ei.rs` (4)
- `src/faddeeva.rs` (4)
- `src/numeric_slope.rs` (4)
- `src/trig_integrals.rs` (4)
- `src/hyp1f1.rs` (3)
- `src/lambert_w.rs` (3)
- `src/struve.rs` (3)
- `src/airy.rs` (2)
- `src/bessel_zeros.rs` (2)
- `src/fresnel.rs` (2)
- `src/lambert_w_consts.rs` (2)
- `src/stable.rs` (2)
- `src/incomplete_beta.rs` (1)
- `src/polygamma.rs` (1)
- `src/polylog.rs` (1)
