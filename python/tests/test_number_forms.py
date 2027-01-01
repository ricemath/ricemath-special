# Copyright (c) 2026 Kevin J. Rice
"""Given typed scalar inputs, verify dispatch without changing the public names."""

import csv
import ctypes
import inspect
import struct
import subprocess
import sys
from collections.abc import Callable, Sequence
from fractions import Fraction
from pathlib import Path

import pyrmathspecial as special
import pytest
from pyrmathspecial._native import LIB, ErrorDetail
from pyrmathspecial._number_forms import _call_ratio, _Ratio
from pyrmathspecial._number_forms_data import ENTRIES, EXCLUDED


def test_rounded_ratio_rejects_large_integer() -> None:
    """Given 2^53+1, when a rounded form is called, then it refuses precision loss."""
    with pytest.raises((ValueError, OverflowError)):
        special.erf(2**53 + 1)
    with pytest.raises((ValueError, OverflowError)):
        special.beta(2**53 + 1, 1.0)


def test_bool_is_not_a_real_argument() -> None:
    """Given a bool, when a scalar function is called, then it is refused."""
    with pytest.raises(TypeError):
        special.gamma(x=True)


def test_fraction_input() -> None:
    """Given a Fraction, when gamma is called, then the C ratio form supplies its result."""
    _equal(special.gamma(Fraction(5, 1)), special.gamma(5.0))


_ROOT = Path(__file__).resolve().parents[2]


def _equal(actual: object, expected: object) -> None:
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def _outcome(function: Callable, args: Sequence[object]) -> object:
    try:
        value = function(*args)
    except (special.SpecialError, ValueError, OverflowError) as error:
        return type(error).__name__, str(error)
    values = value if isinstance(value, tuple) else (value,)
    return tuple(struct.pack("d", item) for item in values)


def test_index_coverage_and_page_reasons() -> None:
    """Given every indexed form, when coverage runs, then it exists or has a page reason."""
    with (_ROOT / "docs/number-forms.tsv").open() as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    _equal({row["function"] for row in rows}, set(ENTRIES) | set(EXCLUDED))
    page = (_ROOT / "python/README.md").read_text()
    for name in EXCLUDED:
        if f"`{name}`" not in page:
            pytest.fail(f"{name}: no exclusion on the page")
    indexed = {row["function"]: row for row in rows}
    for name, (_, _, symbol, single, _, example) in ENTRIES.items():
        row = indexed[name]
        if row["ratio"] != "-" and not symbol and name not in EXCLUDED:
            pytest.fail(f"{name}: indexed ratio form has no dispatch or page reason")
        if row["f32"] != "-" and not single and name not in EXCLUDED:
            pytest.fail(f"{name}: indexed f32 form has no dispatch or page reason")
        if not example:
            pytest.fail(f"{name}: missing indexed example")
        if symbol and not hasattr(special, name):
            pytest.fail(f"{name}: missing dispatch")
        if single and not hasattr(special, name + "_f32"):
            pytest.fail(f"{name}: missing single-precision form")


@pytest.mark.parametrize("name", ENTRIES)
@pytest.mark.parametrize("form", ["float", "integer", "ratio", "f32"])
def test_each_indexed_example(name: str, form: str) -> None:
    """Given an indexed example, when each form runs, then it matches the existing backend."""
    _, reals, symbol, single, _, example = ENTRIES[name]
    args = list(example)
    target = getattr(special, name)
    reference = inspect.unwrap(target)
    if form == "integer":
        for i in reals:
            args[i] = int(args[i])
    elif form == "ratio":
        if not symbol:
            pytest.skip("The page explains the unavailable C ratio input shape")
        for i in reals:
            args[i] = Fraction(str(args[i]))
    elif form == "f32":
        if not single:
            pytest.skip("No indexed f32 form")
        numpy = pytest.importorskip("numpy")
        for i in reals:
            args[i] = numpy.float32(args[i])
        reference = inspect.unwrap(getattr(special, name + "_f32"))
    plain_args = [float(x) if i in reals else x for i, x in enumerate(args)]
    _equal(_outcome(target, args), _outcome(reference, plain_args))


@pytest.mark.parametrize("name", [n for n, entry in ENTRIES.items() if entry[2]])
def test_each_rounded_form_refuses_precision_loss(name: str) -> None:
    """Given a rounded ratio form, when 2^53+1 is passed, then it reports an error."""
    _, real, _, _, _, example = ENTRIES[name]
    args = [Fraction(x) if i in real else x for i, x in enumerate(example)]
    args[real[0]] = 2**53 + 1
    with pytest.raises((ValueError, OverflowError)):
        getattr(special, name)(*args)


def test_zero_denominator_and_f32_overflow() -> None:
    """Given invalid number ranges, when forms run, then they refuse the inputs."""
    with pytest.raises(ZeroDivisionError):
        special.gamma(Fraction(1, 0))

    # Exercise the raw C boundary as Fraction rejects zero denominators before dispatch.

    _call_ratio("gamma", [5])  # declare its ABI
    output, detail = ctypes.c_double(), ErrorDetail()
    code = LIB.rm_special_gamma_as_ratio(_Ratio(1, 0), ctypes.byref(output), ctypes.byref(detail))
    _equal(code != 0, expected=True)
    with pytest.raises(OverflowError):
        special.erf_f32(2.0**128)


def test_numpy_is_not_imported_by_the_package() -> None:
    """Given no NumPy import, when the package loads, then NumPy remains unloaded."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys; import pyrmathspecial; assert 'numpy' not in sys.modules",
        ],
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    _equal((result.returncode, result.stderr), (0, ""))


@pytest.mark.parametrize("name", ["expint_en", "polygamma"])
def test_integer_order_range(name: str) -> None:
    """Given an invalid integer order, when a ratio form runs, then it cannot wrap in C."""
    for order in (-1, 2**32):
        with pytest.raises(OverflowError):
            getattr(special, name)(order, Fraction(1, 1))


def test_fraction_rounding_and_mixed_inputs() -> None:
    """Given exact ratios, when selected, then the rounded C form accepts nonbinary ratios."""
    _equal(special.gamma(Fraction(1, 3)), special.gamma(1.0 / 3.0))
    _equal(special.beta(Fraction(1, 2), 2.0), special.beta(0.5, 2.0))
    _equal(special.beta(b=2, a=3.0), special.beta(3.0, 2.0))
    with pytest.raises(OverflowError):
        special.erf(Fraction(1, 2**64))


def test_gamma_quotient_keeps_its_name() -> None:
    """Given the gamma quotient, when typed inputs are used, then it stays a two-input call."""
    _equal(special.gamma_ratio(Fraction(5, 1), 3), special.gamma_ratio(5.0, 3.0))
    numpy = pytest.importorskip("numpy")
    _equal(
        special.gamma_ratio(numpy.float32(5), numpy.float32(3)),
        special.gamma_ratio_f32(5.0, 3.0),
    )
    with pytest.raises((ValueError, OverflowError)):
        special.gamma_ratio(2**53 + 1, 3.0)
    with pytest.raises(TypeError):
        special.gamma_ratio(a=True, b=3.0)
