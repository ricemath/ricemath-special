# Copyright (c) 2026 Kevin J. Rice
"""Translate C return codes without shared error storage."""

from ._native import LIB, ErrorDetail


class SpecialError(Exception):
    """A C error code and the detail of the failed call."""

    def __init__(self, code: int, detail: ErrorDetail) -> None:
        """Decode a code and copy the caller-owned detail."""
        self.code: int = code
        self.kind: int = LIB.rm_special_error_kind(code)
        self.kind_name: str = LIB.rm_special_error_kind_name(code).decode()
        self.position: int = (code >> 8) - 1
        self.name: str = detail.field.decode()
        self.reason: str = detail.reason.decode()
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(SpecialError, ValueError):
    """An argument is nonfinite or outside the domain."""


class NoValueError(SpecialError, ArithmeticError):
    """The function has no finite value."""


class NoConvergenceError(SpecialError, ArithmeticError):
    """The method exhausted its iteration limit."""


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the exception corresponding to a nonzero C code.

    Raises:
        SpecialError: The C function reported a failure.

    """
    if code:
        error = {1: InvalidInputError, 2: NoValueError, 3: NoConvergenceError}.get(
            LIB.rm_special_error_kind(code),
            SpecialError,
        )
        raise error(code, detail)
