"""Gate check of GitHub Actions pins (standard library only).

Usage: python3 -I tools/check_action_pins.py [DIR ...]     (default: .github/workflows)
       python3 -I tools/check_action_pins.py --self-test

Fails when a workflow file pins pypa/gh-action-pypi-publish to the commit
aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b (that commit does not exist upstream), or when a
`uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters. It makes no
network call. The message names the file and the line.
"""

import pathlib
import re
import sys

BAD_PUBLISH_SHA = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([^\s#]+)@([^\s#]+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return a list of error strings for one workflow file's text."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PUBLISH_SHA in line and "pypa/gh-action-pypi-publish@" in line:
            errors.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish pinned to {BAD_PUBLISH_SHA}, "
                "which does not exist; pin 7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3"
            )
            continue
        match = USES.match(line)
        if match and not FULL_SHA.match(match.group(2)):
            errors.append(
                f"{name}:{number}: {match.group(1)}@{match.group(2)} is not a full "
                "40-character lowercase commit hash"
            )
    return errors


def check_dirs(dirs: list[str]) -> list[str]:
    """Return the errors of every workflow file under the given directories."""
    errors = []
    for directory in dirs:
        for path in sorted(pathlib.Path(directory).glob("*.y*ml")):
            errors.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    return errors


def self_test() -> int:
    """Check the bad publish pin, a short sha and a correct file; return 0 when all hold."""
    good = (
        "steps:\n"
        "  - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    bad_pin = (
        "steps:\n"
        "  - uses: pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b # v1.14.3\n"
    )
    short = "steps:\n  - uses: actions/checkout@3d3c42e5\n"
    upper = "steps:\n  - uses: actions/checkout@3D3C42E5AAC5BA805825DA76410C181273BA90B1\n"
    failures = []
    if len(check_text("bad-pin.yml", bad_pin)) != 1:
        failures.append("bad publish pin not rejected")
    elif "bad-pin.yml:2:" not in check_text("bad-pin.yml", bad_pin)[0]:
        failures.append("bad publish pin error does not name the line")
    if len(check_text("short.yml", short)) != 1:
        failures.append("short sha not rejected")
    if len(check_text("upper.yml", upper)) != 1:
        failures.append("uppercase sha not rejected")
    if check_text("good.yml", good):
        failures.append("correct file rejected")
    if failures:
        for f in failures:
            print(f"self-test FAILED: {f}", file=sys.stderr)
        return 1
    print("self-test ok: bad pin, short sha and correct file")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check the given workflow directories; return the exit status."""
    if argv == ["--self-test"]:
        return self_test()
    dirs = argv or [".github/workflows"]
    errors = check_dirs(dirs)
    for e in errors:
        print(e, file=sys.stderr)
    if errors:
        return 1
    print("action pins: every uses line pins a full commit hash; no bad publish pin")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
