# Copyright (c) 2026 Kevin J. Rice
"""Build the C library of capi/ with cargo and put it inside the pyrmspecial wheel.

The wheel is tagged py3-none-<platform>: the package is pure Python (ctypes) but holds a
platform shared library, so it is never a pure `-any` wheel.
"""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

_ROOT = Path(__file__).resolve().parent.parent
_LIBRARY = {
    "darwin": "libricemath_special_capi.dylib",
    "win32": "ricemath_special_capi.dll",
}.get(sys.platform, "libricemath_special_capi.so")


class BuildWithLibrary(build_py):
    """Run cargo and copy the C library into the build copy of pyrmspecial/_lib/."""

    def run(self) -> None:
        """Build the Python files, then the C library."""
        super().run()
        cargo = shutil.which("cargo") or shutil.which("cargo", path=Path.home() / ".cargo" / "bin")
        if cargo is None:
            message = "cargo is required to build the pyrmspecial wheel"
            raise RuntimeError(message)
        # setuptools' own spawn (no shell); --manifest-path makes cargo work in the repository root.
        self.spawn(
            [
                cargo,
                "build",
                "--release",
                "--locked",
                "--manifest-path",
                str(_ROOT / "Cargo.toml"),
                "-p",
                "ricemath-special-capi",
            ],
        )
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = _ROOT / "target" / triple / "release" if triple else _ROOT / "target" / "release"
        destination = Path(self.build_lib) / "pyrmspecial" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / _LIBRARY, destination / _LIBRARY)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: any Python 3, no ABI, one platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag, replace the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class PlatformDistribution(Distribution):
    """A distribution with a platform library, so setuptools never builds a pure wheel."""

    def has_ext_modules(self) -> bool:
        """Report a platform part (the C library)."""
        return True


# Build output goes under target/ (ignored by git), not into python/.
_BUILD = _ROOT / "target" / "python-build"
_BUILD.mkdir(parents=True, exist_ok=True)

setup(
    distclass=PlatformDistribution,
    options={"build": {"build_base": str(_BUILD)}, "egg_info": {"egg_base": str(_BUILD)}},
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
