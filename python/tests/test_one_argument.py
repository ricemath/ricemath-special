"""Given the C library, verify one-argument calls and their errors."""

import ctypes

import pytest

import ricemath_special as special
from ricemath_special._native import ErrorDetail


def test_error_detail() -> None:
    """Given the header layout, the ctypes mirror occupies 208 bytes."""
    assert ctypes.sizeof(ErrorDetail) == 208


def test_errors() -> None:
    """Given invalid arguments, preserve the code and the core detail."""
    with pytest.raises(special.NoValueError) as pole:
        special.gamma(-3.0)
    assert (pole.value.code, pole.value.position) == (2, -1)
    with pytest.raises(special.InvalidInputError) as nan:
        special.gamma(float("nan"))
    assert (nan.value.name, nan.value.reason) == ("x", "must be finite")
    with pytest.raises(special.InvalidInputError) as domain:
        special.erf_inv(2.0)
    assert domain.value.name == "p"
