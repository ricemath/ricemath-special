# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (routes O and S) and the method constants, imported by `tools/oracle/formulas.py` |
| scipy (`scipy.special`) | 1.16.3 | BSD-3-Clause | documentation | route X values and the start points of the oracle root solves; source not read |
| numpy | 2.3.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| Abramowitz and Stegun (1964), Handbook of Mathematical Functions | as published | public domain | text | the formulas; not read for the seed (`read: none`) |
| NIST Digital Library of Mathematical Functions | online | terms not checked | text | the formulas; not read for the seed (`read: none`) |
| NIST DLMF section 13.2 (13.2.2, 13.2.39) | online | terms not checked | none | formulas taken from the text of SPECIAL-KUMMER-HYPERGEOMETRIC-RS-1 (`read: via`); 13.3, 13.7, 13.8 not read |
| NIST DLMF sections 7.2 and 6.2 (equations 7.2.7 to 7.2.11, 6.2.9 to 6.2.18) | online | terms not checked | quoted text | the definitions, as quoted in the task text of SPECIAL-FRESNEL-AND-TRIG-INTEGRALS-RS (`read: via`); sections 7.12 and 6.12 not read |
| Edwards (1974), Borwein (2000), NIST DLMF chapter 25, LMFDB page on Conrey labels | - | - | none | formulas taken from the text of SPECIAL-COMPLEX-ZETA-AND-L-FUNCTIONS-RS (`read: via`); none of these sources was opened |
| scipy `xsf` (special function code of scipy) | - | BSD-3-Clause | not read | named by the plan row NUM-1 as a source; no code read, copied or written from memory |
| Boost.Math test tables | - | BSL-1.0 | not read | named by the plan row NUM-1 as a source; not read (`read: none`); a later row may add a comparison after a licence check |

The Rust code is written new from the mathematical definitions: the Stirling series, the recurrence and
the reflection formula of Gamma, the asymptotic series of digamma and trigamma, the Taylor series and
the continued fraction of the error function, the power series and the continued fraction of Legendre of
the incomplete gamma function, and the continued fraction of the incomplete beta function. No upstream
code is ported. The method constants (Bernoulli numbers, zeta values, `ln sqrt(2 pi)`) are computed by the
generator with mpmath and written to `src/generated/consts.rs`.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of scipy's `xsf`, of Cephes or of Boost.Math while writing this repository. Nothing was
downloaded.

## Citations

The [specs](spec/) record these citations. The `Read` column says how the author of the spec got the text:
`direct` (read), `via` (taken from another source) or `none` (no source text was read).

| Source | Locator | Read | Use |
|---|---|---|---|
| Mathematical definitions, series, continued fractions, recurrences and reflection formulas | missing | none | the methods of every function |
| M. Abramowitz and I. A. Stegun (1964), *Handbook of Mathematical Functions* | missing | none | the formulas; no source text was read |
| NIST *Digital Library of Mathematical Functions* | missing | none | the formulas; no source text was read |
| scipy.special 1.16.3 (BSD-3-Clause) | route X values only | none | reference values; source not read or ported |

See [NOTICE](NOTICE) for the provenance statement. Licence of the crate: **MIT OR Apache-2.0**, as declared in `Cargo.toml`.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
