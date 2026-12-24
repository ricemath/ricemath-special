# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: S101, S603, PLR2004, D105, INP001, ANN401, RUF100
# The scenarios state their outcomes with assert; the test objects use short operator methods.
"""Given plain and measured arguments, verify the uncertain overload of the Python functions."""

import ctypes
import inspect
import math
import subprocess
import sys
import warnings
from pathlib import Path
from typing import Any

import pyrmathspecial as special
import pytest
from pyrmathspecial import _uncertain

ROOT = Path(__file__).resolve().parents[2]
REFERENCE = ROOT / "tests" / "data" / "uncertain_reference.tsv"
SINGLE = ("gamma", "ln_gamma", "digamma", "trigamma", "erf", "erfc", "erfcx", "dawson")


class Meas:
    """A small offline measurement: a nominal value over independent sources with coefficients."""

    def __init__(self, nominal: float, sd: float, terms: dict[int, Any] | None = None) -> None:
        """Make an independent source, or a linear combination when terms is given."""
        self.nominal = nominal
        self.sd = sd
        self.terms = terms if terms is not None else {id(self): (self, 1.0)}

    @property
    def std_dev(self) -> float:
        """Return the standard deviation of the combination."""
        if len(self.terms) == 1 and id(self) in self.terms:
            return self.sd
        return math.sqrt(sum((c * s.sd) ** 2 for s, c in self.terms.values()))

    def covariance(self, other: "Meas") -> float:
        """Return the covariance with another combination."""
        return sum(
            c * other.terms[k][1] * s.sd**2 for k, (s, c) in self.terms.items() if k in other.terms
        )

    def _combine(self, other: object, sign: float) -> "Meas":
        terms: dict[int, Any] = dict(self.terms)
        value = self.nominal
        if isinstance(other, Meas):
            for k, (s, c) in other.terms.items():
                terms[k] = (s, (terms[k][1] if k in terms else 0.0) + sign * c)
            value += sign * other.nominal
        else:
            value += sign * float(other)  # type: ignore[arg-type]
        return Meas(value, 0.0, terms)

    def __add__(self, other: object) -> "Meas":
        return self._combine(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: object) -> "Meas":
        return self._combine(other, -1.0)

    def __mul__(self, scale: float) -> "Meas":
        terms = {k: (s, c * scale) for k, (s, c) in self.terms.items()}
        return Meas(self.nominal * scale, 0.0, terms)

    __rmul__ = __mul__


def _rows(name: str) -> list[tuple[float, float]]:
    rows = []
    for line in REFERENCE.read_text().splitlines():
        if line and not line.startswith("#"):
            fields = line.split("\t")
            if fields[0] == name + "_propagate":
                rows.append((float(fields[1]), float(fields[3])))
    return rows


def _bits(value: float) -> bytes:
    return ctypes.string_at(ctypes.addressof(ctypes.c_double(value)), 8)


def test_plain_python_compatibility() -> None:
    """Scenario Plain Python compatibility: plain calls need no measurement module."""

    class Spy(float):
        __slots__ = ()

        def __getattribute__(self, item: str) -> object:
            if item in ("nominal", "std_dev"):
                pytest.fail(f"plain call read {item}")
            return super().__getattribute__(item)

    assert "pyrmathuncertain" not in sys.modules
    assert special.erf(Spy(0.5)) == special.erf(0.5)
    assert type(special.gamma(2.0)) is float
    assert str(inspect.signature(special.beta)) == "(a: float, b: float) -> float"
    with pytest.raises(special.NoValueError):
        special.gamma(-3.0)


@pytest.mark.parametrize("name", SINGLE)
def test_python_measured_inputs(name: str) -> None:
    """Scenario Python measured inputs: nominal bits and std_dev match the reference table."""
    rows = _rows(name)
    assert rows
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        for x, derivative in rows:
            result = getattr(special, name)(Meas(x, 0.01))
            assert _bits(result.nominal) == _bits(getattr(special, name)(x))
            assert result.std_dev == pytest.approx(abs(derivative) * 0.01, rel=1e-9, abs=1e-300)


def test_mixed_and_exact_inputs() -> None:
    """Scenario Python measured inputs: an exact input adds no deviation."""
    both = special.beta(Meas(2.0, 0.1), 3.0)
    assert both.nominal == special.beta(2.0, 3.0)
    h = 1e-6
    slope = (special.beta(2.0 + h, 3.0) - special.beta(2.0 - h, 3.0)) / (2 * h)
    assert both.std_dev == pytest.approx(abs(slope) * 0.1, rel=1e-6)
    assert special.gamma_f32(Meas(1.5, 0.1)).std_dev > 0.0


def test_python_shared_inputcorrelation(monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario Python shared input correlation: C gets the matrix and shared inputs cancel."""
    sent: list[object] = []
    original = _uncertain.correlation

    def spy(*args: Any) -> object:
        sent.append(original(*args))
        return sent[-1]

    monkeypatch.setattr(_uncertain, "correlation", spy)
    x, y = Meas(2.0, 0.1), Meas(3.0, 0.2)
    special.beta(x, x)
    assert sent[-1] == [1.0, 1.0, 1.0, 1.0]
    special.beta(x, y)
    assert sent[-1] is None
    z = x * 2.0 + y
    special.beta(x, z)
    last: Any = sent[-1]
    assert last[1] == pytest.approx(2 * 0.1**2 / (0.1 * z.std_dev))
    assert (special.erf(x) - special.erf(x)).std_dev == 0.0
    assert (special.erf(x) - special.erf(y)).std_dev > 0.0


def test_python_propagation_errors() -> None:
    """Scenario Python propagation errors: the error class names std_dev, input or output."""
    with pytest.raises(special.InvalidInputError, match="std_dev"):
        special.erf(Meas(0.5, -1.0))
    with pytest.raises(special.InvalidInputError, match="std_dev"):
        special.erf(Meas(0.5, math.nan))
    with pytest.raises(special.NoValueError):
        special.erf_inv(Meas(1.0, 0.1))
    with pytest.raises(special.InvalidInputError) as bad:
        special.beta(1.0, Meas(math.nan, 0.1))
    assert bad.value.position == 1


def test_python_near_limit_warning() -> None:
    """Scenario Python near limit warning: the warning names the input; the result is complete."""
    assert issubclass(special.NearLimitWarning, UserWarning)
    with pytest.warns(special.NearLimitWarning, match="'p'"):
        result = special.erf_inv(Meas(0.999999999, 1e-3))
    assert result.nominal == special.erf_inv(0.999999999)


def test_python_jump_results() -> None:
    """Scenario Python jump results: one unavailable output raises a binding error.

    Every Python function has one output, so a partial result cannot occur.
    """
    with pytest.raises(special.SpecialError, match="pole") as raised:
        special.gamma(Meas(1e-300, 0.5))
    assert raised.value.code == 8
    with pytest.raises(special.SpecialError, match="slope"):
        special.gamma(Meas(171.5, 0.5))


def test_python_batch_and_typing_boundaries() -> None:
    """Scenario Python batch and typing boundaries: arrays give a TypeError; the stub order."""
    with pytest.raises(TypeError, match="batch"):
        special.erf([Meas(0.5, 0.1), 0.2])  # type: ignore[call-overload]
    with pytest.raises(TypeError, match="struve_h0"):
        special.struve_h0(Meas(0.5, 0.1))  # type: ignore[arg-type]
    stub = (ROOT / "python" / "pyrmathspecial" / "__init__.pyi").read_text()
    plain = stub.index("def erf(x: float) -> float: ...")
    assert stub.index("def erf(x: _Number) -> _Result: ...") > plain
    assert stub[:plain].rstrip().endswith("@typing.overload")


def test_python_documentation_and_regression_checks() -> None:
    """Scenario Python documentation and regression checks: plain call first, offline pages."""
    for page in (ROOT / "docs" / "python.md", ROOT / "python" / "README.md"):
        text = page.read_text()
        later = text.index("## Uncertain inputs")
        assert "uncertain" not in text[:later].lower()
        assert "plain calls do not change" in " ".join(text[later:].lower().split())
    done = subprocess.run(
        [sys.executable, "-I", str(ROOT / "tools" / "check_pages.py")],
        check=False,
        capture_output=True,
        cwd=ROOT,
    )
    assert done.returncode == 0, done.stdout.decode()
