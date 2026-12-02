#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the C library, verify one-argument calls and their errors."""

import ctypes
import struct
from pathlib import Path

import pytest
import ricemath_special as special
from ricemath_special._native import ErrorDetail


def _equal(actual: object, expected: object) -> None:
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def test_error_detail() -> None:
    """Given the header layout, the ctypes mirror occupies 208 bytes."""
    _equal(ctypes.sizeof(ErrorDetail), 208)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid arguments, preserve the code and the core detail."""
    with pytest.raises(special.NoValueError) as pole:
        getattr(special, "gamma" + suffix)(-3.0)
    _equal((pole.value.code, pole.value.position), (2, -1))
    with pytest.raises(special.InvalidInputError) as nan:
        getattr(special, "gamma" + suffix)(float("nan"))
    _equal((nan.value.name, nan.value.reason), ("x", "must be finite"))
    with pytest.raises(special.InvalidInputError) as domain:
        getattr(special, "erf_inv" + suffix)(2.0)
    _equal(domain.value.name, "p")
    _equal((nan.value.kind, nan.value.kind_name, nan.value.position), (1, "invalid_input", 0))


# Expected hex captured from the native fixture_results example calling the Rust core.
@pytest.mark.parametrize(
    ("name", "expected"),
    [
        ("gamma", ("400d013fc47eeeeb", "3ffc5bf891b4ef6b")),
        ("gamma_f32", ("406809fe", "3fe2dfc4")),
        ("ln_gamma", ("3ff49bbd81c16efc", "3fe250d048e7a1be")),
        ("ln_gamma_f32", ("3fa4ddec", "3f128682")),
        ("gamma_sign", ("3ff0000000000000", "3ff0000000000000")),
        ("gamma_sign_f32", ("3f800000", "3f800000")),
        ("digamma", ("c010e8e9943cd7c3", "bfff6a897d3214f8")),
        ("digamma_f32", ("c087474e", "bffb5452")),
        ("trigamma", ("4031328429d927c7", "4013bd3cc9be45df")),
        ("trigamma_f32", ("41899422", "409de9e6")),
        ("erf", ("3fd1af54e232d608", "3fe0a7ef5c18edd2")),
        ("erf_f32", ("3e8d7aa8", "3f053f7b")),
        ("erfc", ("3fe728558ee694fc", "3fdeb02147ce245c")),
        ("erfc_f32", ("3f3942ac", "3ef5810a")),
        ("erfcx", ("3fe8a6adcda2ea93", "3fe3b3bc3c98b0f3")),
        ("erfcx_f32", ("3f45356e", "3f1d9de2")),
        ("dawson", ("3fceb30cb9e6bd00", "3fdb29f73897eab2")),
        ("dawson_f32", ("3e759868", "3ed94fbb")),
        ("erf_inv", ("3fccd70681d5ff6e", "3fde861fbb24c00a")),
        ("erf_inv_f32", ("3e66b833", "3ef430fd")),
        ("erfc_inv", ("3fde861fbb24c00a", "3fccd70681d5ff6e")),
        ("erfc_inv_f32", ("3ef430fd", "3e66b833")),
    ],
)
def test_core_bits(name: str, expected: tuple[str, str]) -> None:
    """Given two valid inputs, both precisions return the Rust core bits."""
    packing = "<f" if name.endswith("_f32") else "<d"
    inputs = (0.5, 0.75) if name.startswith("erfc_inv") else (0.25, 0.5)
    for value, bits in zip(inputs, expected, strict=True):
        result = getattr(special, name)(value)
        _equal(int.from_bytes(struct.pack(packing, result), "little"), int(bits, 16))
        if name.endswith("_f32"):
            _equal(struct.unpack("<f", struct.pack("<f", result))[0], result)


def test_documented_output() -> None:
    """Given the C example calls, Python prints the documented result lines."""
    lines = (
        f"gamma(4.5) = {special.gamma(4.5):.17g}",
        f"ln_gamma(100) = {special.ln_gamma(100.0):.17g}",
        f"erf(0.5) = {special.erf(0.5):.17g}",
        f"erf_inv(erf(0.5)) = {special.erf_inv(p=special.erf(x=0.5)):.17g}",
        f"gamma_f32(4.5) = {special.gamma_f32(4.5):.9g}",
    )
    document = (Path(__file__).resolve().parents[2] / "docs" / "c-api.md").read_text()
    for line in lines:
        _equal(line in document.splitlines(), expected=True)
