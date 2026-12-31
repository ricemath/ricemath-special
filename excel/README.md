# Excel Office.js add-in

Use `=SPECIAL.<NAME>(arguments)` in a worksheet. The add-in runs the library's
WebAssembly module in the Office.js shared runtime. See [the Excel guide](../docs/excel.md)
for building, sideloading, the existing functions, uncertainty rows and error codes.

## Complex zeta and Dirichlet functions

Each name below is registered in the add-in and included in generated `functions.json`.
All numeric inputs must be finite. Complex inputs use separate real and imaginary
arguments; a complex result spills into two cells in one row, real part first.

| Excel name                          | Arguments                                                                                                           | Result                                                         |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| `SPECIAL.HURWITZ_ZETA_COMPLEX`      | `re`, `im`, `a`: 0 <= re <= 200, abs(im) <= 10000, 0 < a <= 1000; s = 1 is a pole.                                  | Real part, imaginary part.                                     |
| `SPECIAL.HARDY_Z`                   | `t`: abs(t) <= 1000000.                                                                                             | Real Hardy function Z(t).                                      |
| `SPECIAL.GRAM_POINT`                | `n`: whole index from -1 to 10001.                                                                                  | Gram point g_n.                                                |
| `SPECIAL.DIRICHLET_CHARACTER_VALUE` | `q`, `n`, `m`: whole modulus 1 <= q <= 1000, positive label n coprime to q, nonnegative m. Labels and m fit uint32. | Real part, imaginary part of chi(m).                           |
| `SPECIAL.DIRICHLET_L`               | `re`, `im`, `q`, `n`: 0 <= re <= 100, abs(im) <= 1000; q and n as above. A principal character has a pole at s = 1. | Real part, imaginary part of L(s, chi).                        |
| `SPECIAL.DIRICHLET_CHARACTER_INFO`  | `q`, `n`: modulus and label as above.                                                                               | Order, conductor, even flag, principal flag. Flags are 0 or 1. |

For example, `=SPECIAL.HURWITZ_ZETA_COMPLEX(2,0,1)` spills a real
zeta value and a zero imaginary part. `=SPECIAL.DIRICHLET_CHARACTER_INFO(5,1)`
spills the four character properties. Invalid input or a pole gives `#NUM!`;
convergence or dispatch failures give `#VALUE!`, with the core error message.

The replay test `tests/language-gaps.test.ts` uses the generated files under
`../tests/data/zeta_complex/` and checks the reference tolerances, exact agreement
with the wasm wrapper, spill shapes and invalid inputs. The metadata and add-in
build tests check that these functions reach Office.js registration.

## C interface boundaries

The browser loads wasm rather than a native shared library. The exact exclusions
for native C bulk calls, registry queries and mathematical calls without a wasm
dispatch entry are listed in [language coverage](../docs/language-coverage.md).
The native bulk registry and wasm registry have different counts and IDs; their
metadata cannot be substituted for one another. Native pointers and accumulator
structs cannot travel through worksheet cells. The existing `_U` functions use
worksheet values and standard deviations, returning value, deviation and note.
The assigned Bose-Einstein, Fermi-Dirac and hypergeometric uncertain forms require
their own wasm dispatch entries as well as their plain functions.
