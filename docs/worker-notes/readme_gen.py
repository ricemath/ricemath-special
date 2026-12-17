p = "python/README.md"
s = open(p).read()
rows = {
    "h0": ("H0", "Gives the Struve function H0 of `x`. It is odd."),
    "h1": ("H1", "Gives the Struve function H1 of `x`. It is even."),
    "l0": ("L0", "Gives the modified Struve function L0 of `x`. It is odd."),
    "l1": ("L1", "Gives the modified Struve function L1 of `x`. It is even."),
}
val = {
    "h0": "0.568656627048288",
    "h1": "0.19845733620194442",
    "l0": "0.7102431859378909",
    "l1": "0.22676438105580865",
}
tab = "".join(
    "| [`struve_%s`](#struve_%s) | `struve_%s_f32` | %s |\n" % (k, k, k, v[1]) for k, v in rows.items()
)
anchor = [l for l in s.splitlines() if l.startswith("| [`beta_inc_inv`]")][0] + "\n"
s = s.replace(anchor, anchor + tab, 1)
sec = ""
for k, (n, d) in rows.items():
    over = k[0] == "l"
    err = "  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value.\n"
    if over:
        err += "  - `NoValueError` (also `ArithmeticError`): The result overflows. This happens when `abs(x)` is above about 713 in f64. Use a smaller `x`.\n"
    else:
        err += "  - `NoValueError` (also `ArithmeticError`): A step has no finite value. Change the input: the result has no finite value there.\n"
    meth = (
        "A power series with positive terms."
        if over
        else "A power series for small `abs(x)`. A Hankel expansion and an asymptotic series for large `abs(x)`."
    )
    sec += f"""### `struve_{k}`

- **In plain words:** {d} Use it for problems with waves and fluid flow.

- **Call:** `def struve_{k}(x: float) -> float`. The f32 form is `struve_{k}_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of {n} at `x`.
- **Errors:**
{err}- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.struve_{k}(1.0))
  ```

  ```text
  {val[k]}
  ```

- **Method:** {meth}

"""
m = "The package also gives `__version__`"
s = s.replace(m, sec + m, 1)
open(p, "w").write(s)
