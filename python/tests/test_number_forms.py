# Copyright (c) 2026 Kevin J. Rice
"""Given typed scalar inputs, verify dispatch without changing the public names."""

from fractions import Fraction

import pyrmathspecial as special
import pytest


def test_rounded_ratio_rejects_large_integer() -> None:
    """Given 2^53+1, when a rounded form is called, then it refuses precision loss."""
    with pytest.raises((ValueError, OverflowError)):
        special.erf(2**53 + 1)
    with pytest.raises((ValueError, OverflowError)):
        special.beta(2**53 + 1, 1.0)


def test_bool_is_not_a_real_argument() -> None:
    """Given a bool, when a scalar function is called, then it is refused."""
    with pytest.raises(TypeError):
        special.gamma(True)


def test_fraction_input() -> None:
    """Given a Fraction, when gamma is called, then the C ratio form supplies its result."""
    assert special.gamma(Fraction(5, 1)) == special.gamma(5.0)
