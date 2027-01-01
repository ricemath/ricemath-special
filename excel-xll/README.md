# Excel XLL add-in

The add-in supports 64-bit Excel for Windows. See [installation and the full function table](../docs/excel-xll.md).

The integral exports are `SPECIAL.BOSE_EINSTEIN(s,x)`, `SPECIAL.COS_INTEGRAL(x)`,
`SPECIAL.COS_INTEGRAL_CIN(x)`, `SPECIAL.COSH_INTEGRAL(x)`, `SPECIAL.EXPINT_EI(x)`,
`SPECIAL.EXPINT_EI_SCALED(x)` and `SPECIAL.EXPINT_EIN(x)`.
All except `COS_INTEGRAL_CIN` also have `_U` forms: supply the plain arguments,
then their standard deviations. They spill one row: value, std_dev, note.
They accept independent inputs; correlation matrices and gradient outputs are not part of this shape.

The existing scalar and list call shapes cannot represent complex pairs, character records,
mutable bulk-statistics records or column-pointer arrays. The signed-order Bessel calls are
excluded because the order shape is unsigned; the fill functions cover nonnegative orders.
Real-order pairs use the individual scalar functions, and `BESSEL_J_ZERO` supplies each zero
by index. See [the exact coverage reasons](../docs/language-coverage.md).

The C harness replays `tests/data/ei/ei.tsv`, `tests/data/fresnel_trig/fresnel_trig.tsv`
and `tests/data/polylog/polylog.tsv` through these scalar exports, and
`tests/data/uncertain_reference_newer.tsv` through their measured forms.
