"""Gate check of the Python version (standard library only): python3 -I tools/check_version.py.

The Python package pyrmathspecial has the version of the crate: `version` in
python/pyproject.toml must equal `version` in the [package] table of the root Cargo.toml.
"""

import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent


def check_versions(cargo_text: str, pyproject_text: str) -> list[str]:
    """Return the errors when the pyproject version differs from the Cargo version."""
    try:
        cargo = tomllib.loads(cargo_text)["package"]["version"]
        python = tomllib.loads(pyproject_text)["project"]["version"]
    except (tomllib.TOMLDecodeError, KeyError, TypeError) as error:
        return [f"version: cannot read a version: {error!r}"]
    if python != cargo:
        return [
            f"version: python/pyproject.toml has {python}, the root Cargo.toml has {cargo}",
        ]
    return []


def main() -> int:
    """Run the check on the repository files and print the result."""
    errors = check_versions(
        (ROOT / "Cargo.toml").read_text(encoding="utf-8"),
        (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"),
    )
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("version: python/pyproject.toml equals the root Cargo.toml")
    return 0


if __name__ == "__main__":
    sys.exit(main())
