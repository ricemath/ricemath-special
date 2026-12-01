# tools/oracle

Python tools that make the fixtures and the method constants. They need mpmath, numpy and scipy (system
Python is enough; no virtual environment). The gate does not run them; it checks their output with
`tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only oracle text: route O (mpmath at 60 digits, more where a complement or a difference needs it), route S (a second formula or an identity in mpmath), the condition and method terms of the scale of each row, route X (scipy.special) and the method constants. |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the methods of the crate and of the stub module docs. It sets the tolerance factor `k` of each forward function. It is not code under test. |
| `gen_fixtures.py` | Writes `values.tsv`, `values_f32.tsv`, `src/generated/consts.rs` and `MANIFEST`. It stops when routes O and S differ, when the mirror and the oracle differ on where a function has a value, or when a row cannot be computed. It uses up to 6 processes (`--procs`). |

Run from the repository root (about 2 to 4 minutes):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
