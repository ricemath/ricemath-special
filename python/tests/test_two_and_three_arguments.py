#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the C library, verify the two- and three-argument functions and their errors."""

import math
import struct
from pathlib import Path

import pytest
import ricemath_special as special

_INPUTS = {
    "beta": ((2.5, 1.5), (0.5, 4.0)),
    "ln_beta": ((2.5, 1.5), (0.5, 4.0)),
    "gamma_ratio": ((2.5, 1.5), (4.0, 0.5)),
    "pochhammer": ((2.5, 3.0), (0.5, 1.5)),
    "gamma_p": ((2.5, 1.5), (0.5, 4.0)),
    "gamma_q": ((2.5, 1.5), (0.5, 4.0)),
    "gamma_p_inv": ((2.5, 0.25), (4.0, 0.75)),
    "gamma_q_inv": ((2.5, 0.25), (4.0, 0.75)),
    "beta_inc": ((2.5, 3.5, 0.4), (0.5, 2.0, 0.75)),
    "beta_inc_inv": ((2.5, 3.5, 0.25), (0.5, 2.0, 0.75)),
}


def _equal(actual: object, expected: object) -> None:
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


# Expected hex captured from one run of the Rust core functions (through the C library, which
# returns the core bits); f32 values are compared through struct.pack("<f", v).
@pytest.mark.parametrize(
    ("name", "expected"),
    [
        ("beta", ("3fc921fb54442d19", "3fed41d41d41d41d")),
        ("beta_f32", ("3e490fda", "3f6a0ea0")),
        ("ln_beta", ("bffa0bb5b50cd221", "bfb6f0d28ae56b4e")),
        ("ln_beta_f32", ("bfd05dae", "bdb7869c")),
        ("gamma_ratio", ("3ff8000000000000", "400b14c2f863e923")),
        ("gamma_ratio_f32", ("3fc00000", "4058a618")),
        ("pochhammer", ("4043affffffffffd", "3fe20dd750429b6f")),
        ("pochhammer_f32", ("421d8007", "3f106ebb")),
        ("gamma_p", ("3fd3336e9bcf3c8f", "3fefd9ae142795e3")),
        ("gamma_p_f32", ("3e999b73", "3f7ecd71")),
        ("gamma_q", ("3fe66648b21861b8", "3f7328f5ec350e62")),
        ("gamma_q_f32", ("3f333246", "3b9947b3")),
        ("gamma_p_inv", ("3ff565962862682b", "4014700dc2378dc4")),
        ("gamma_p_inv_f32", ("3fab2cb1", "40a3806e")),
        ("gamma_q_inv", ("400a80b2322da99e", "40044855f697fd53")),
        ("gamma_q_inv_f32", ("40540592", "402242b0")),
        ("beta_inc", ("3fdf297032b8f5a4", "3fef2d4a45635640")),
        ("beta_inc_f32", ("3ef94b8c", "3f796a52")),
        ("beta_inc_inv", ("3fd187a382fdacc6", "3fd3eb18d1ac76fa")),
        ("beta_inc_inv_f32", ("3e8c3d1f", "3e9f58c6")),
    ],
)
def test_core_bits(name: str, expected: tuple[str, str]) -> None:
    """Given two valid inputs, both precisions return the Rust core bits."""
    packing = "<f" if name.endswith("_f32") else "<d"
    inputs = _INPUTS[name.removesuffix("_f32")]
    for arguments, bits in zip(inputs, expected, strict=True):
        result = getattr(special, name)(*arguments)
        _equal(int.from_bytes(struct.pack(packing, result), "little"), int(bits, 16))


def test_documented_output() -> None:
    """Given the C example inputs, Python prints the documented result lines."""
    lines = (
        f"gamma_p(2.5, 1.5) = {special.gamma_p(2.5, 1.5):.17g}",
        f"beta_inc(2.5, 3.5, 0.4) = {special.beta_inc(2.5, 3.5, 0.4):.17g}",
    )
    document = (Path(__file__).resolve().parents[2] / "docs" / "c-api.md").read_text()
    for line in lines:
        _equal(line in document.splitlines(), expected=True)


def test_gamma_p_nan() -> None:
    """Given a NaN argument, gamma_p names x at position 1 with code 513."""
    with pytest.raises(special.InvalidInputError) as error:
        special.gamma_p(2.5, math.nan)
    _equal((error.value.code, error.value.position), (513, 1))
    _equal((error.value.name, error.value.reason), ("x", "must be finite and at least 0"))


def test_beta_inc_domain() -> None:
    """Given x above 1, beta_inc names x at position 2."""
    with pytest.raises(special.InvalidInputError) as error:
        special.beta_inc(2.5, 3.5, 1.5)
    _equal((error.value.name, error.value.position), ("x", 2))


def test_beta_domain() -> None:
    """Given a zero first argument, beta names a."""
    with pytest.raises(special.InvalidInputError) as error:
        special.beta(0.0, 1.0)
    _equal(error.value.name, "a")


def test_gamma_p_inv_no_value() -> None:
    """Given p equal to 1, gamma_p_inv has no value (kind 2)."""
    with pytest.raises(special.NoValueError) as error:
        special.gamma_p_inv(2.0, 1.0)
    _equal(error.value.kind, 2)
