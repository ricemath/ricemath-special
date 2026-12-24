# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: D105, INP001, T201, RUF100
"""Call a function with a plain number and with a measurement."""

import pyrmathspecial as special


class Measurement:
    """A first-order measurement: a nominal value and a standard deviation."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Keep the two numbers."""
        self.nominal = nominal
        self.std_dev = std_dev

    def __sub__(self, shift: float) -> "Measurement":
        return Measurement(self.nominal - shift, self.std_dev)

    def __rmul__(self, scale: float) -> "Measurement":
        return Measurement(scale * self.nominal, abs(scale) * self.std_dev)

    def __radd__(self, shift: float) -> "Measurement":
        return Measurement(shift + self.nominal, self.std_dev)


plain = special.erf(0.5)
measured = special.erf(Measurement(0.5, 0.01))
print(plain)
print(measured.nominal, measured.std_dev)
