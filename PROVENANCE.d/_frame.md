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
<!-- parts -->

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
| NIST *Digital Library of Mathematical Functions* | pages 5.2, 5.11, 7.2, 7.12, 8.2, 15.2, 25.12 and 13 others, read on 2026-12-26 (address and SHA-256 in the table of fetched documents below) | terms not checked | direct | equation numbers in `docs/bibliography/functions.toml` (`read: direct`); the saved pages are working copies, not committed; sections not listed were not read |
| scipy.special 1.16.3 (BSD-3-Clause) | route X values only | none | reference values; source not read or ported |

See [NOTICE](NOTICE) for the provenance statement. Licence of the crate: **MIT OR Apache-2.0**, as declared in `Cargo.toml`.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| https://dlmf.nist.gov/5.2 | 2026-12-26 | d46468216e9aef28c4b55a23a318a34daba3181ac6b1e58f6ed2889172628261 | not kept: docs/sources/dlmf/5.2.html |
| https://dlmf.nist.gov/5.11 | 2026-12-26 | 7c681d7473be8c707c358e5fc7e0583c0955dffe6ef986e9e876777fc628c4af | not kept: docs/sources/dlmf/5.11.html |
| https://dlmf.nist.gov/6.2 | 2026-12-26 | cce1273f3a92695d0049e353587f9f33add37040646d1c22047cb67a4b831ea8 | not kept: docs/sources/dlmf/6.2.html |
| https://dlmf.nist.gov/7.2 | 2026-12-26 | 980ae7f71dc27daae8d8798575d79301784b206fb33ff0f86b1d34759bc8b0e4 | not kept: docs/sources/dlmf/7.2.html |
| https://dlmf.nist.gov/8.2 | 2026-12-26 | 5534e6cc26bab1b1237ac32e0c0a7b2664ea24f78cf72b4cda3853029ac78351 | not kept: docs/sources/dlmf/8.2.html |
| https://dlmf.nist.gov/10.2 | 2026-12-26 | 2774187edd33c6ed535cdb244a08d181eac2b5e1053d1b9a29aa2e199a3eb9fd | not kept: docs/sources/dlmf/10.2.html |
| https://dlmf.nist.gov/10.25 | 2026-12-26 | 4ba5725b603a30cb14f50b32e24a6ec4b8918db07fcc19860707c6b39a258905 | not kept: docs/sources/dlmf/10.25.html |
| https://dlmf.nist.gov/10.27 | 2026-12-26 | 139c390e363b8c4e2f40beaf1036588dac531683baa8e2092a681bfc88da0dc4 | not kept: docs/sources/dlmf/10.27.html |
| https://dlmf.nist.gov/12.2 | 2026-12-26 | b684c15a0bf0d18e195667a00f69e81ab5946804e1bf054bed00c3a7394a2d32 | not kept: docs/sources/dlmf/12.2.html |
| https://dlmf.nist.gov/13.2 | 2026-12-26 | 89aac8294b042d80af4acbed8d4ec3fd28dfceb9a95513d32d08783fe22a61d5 | not kept: docs/sources/dlmf/13.2.html |
| https://dlmf.nist.gov/15.2 | 2026-12-26 | f3a18f9bd29e1f97bbdf60a14faa8197f074abd581491c2183d76f67b798c759 | not kept: docs/sources/dlmf/15.2.html |
| https://dlmf.nist.gov/25.12 | 2026-12-26 | 37b6ddaa06cf747f0fbf7e11c392d3908647ec1666c3231dfe72d82932be17f7 | not kept: docs/sources/dlmf/25.12.html |
| https://dlmf.nist.gov/7.12 | 2026-12-26 | 2acaccea55f1b658fd13d10530b54944f5845c654f526fd982a2a9099f251717 | not kept: docs/sources/dlmf/7.12.html |
| https://dlmf.nist.gov/6.12 | 2026-12-26 | 48700e8b5097e6ee5891030022255f95036e0e412d14c0feb5db1bc00a79a4c9 | not kept: docs/sources/dlmf/6.12.html |
| https://dlmf.nist.gov/4.2 | 2026-12-26 | 8d43521b5b8878f3be40084121c3a9c6241deae97566ba5539258b00164a5dc0 | not kept: docs/sources/dlmf/4.2.html |
| https://dlmf.nist.gov/9.2 | 2026-12-26 | ea53d5401e8ab361600da5c13ffa76555e3fae602bbc719209998cb05929ba7f | not kept: docs/sources/dlmf/9.2.html |
| https://dlmf.nist.gov/9.6 | 2026-12-26 | 41f8d07c04675567d8aa2d9e6b62d717d5347e6771bb6aa2bee4d27f889b0d63 | not kept: docs/sources/dlmf/9.6.html |
| https://dlmf.nist.gov/11.2 | 2026-12-26 | 6a7b305f134c9ffa55b5dc87edb3c12d9ca6533529b774a85824b338e50a7051 | not kept: docs/sources/dlmf/11.2.html |
| https://dlmf.nist.gov/14.3 | 2026-12-26 | 6a9db07a32d17e0d4dd7965b9f321efb28845aaeac63931df0fc5c6032afa224 | not kept: docs/sources/dlmf/14.3.html |
| https://dlmf.nist.gov/18.3 | 2026-12-26 | 03d105d30215cf3fa03b7b3bfd2e064b3fbc24038bf5e9a49e50cac275590a2f | not kept: docs/sources/dlmf/18.3.html |
