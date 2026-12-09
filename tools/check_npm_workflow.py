"""Check .github/workflows/npm.yml: tag-only publish, manual runs are dry runs, pinned actions.

Standard library only. Usage:
  python3 -I tools/check_npm_workflow.py [FILE]     (default: .github/workflows/npm.yml)
  python3 -I tools/check_npm_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

DEFAULT = ".github/workflows/npm.yml"
PUBLISH = re.compile(r"\bnpm publish\b")
DRY_RUN = re.compile(r"--dry-run")
JOB = re.compile(r"^  ([A-Za-z][\w-]*):\s*$")
STEP = re.compile(r"^      - ")
STEP_IF = re.compile(r"^(?:      - |        )if:[ \t]*(.*)$")
JOB_IF = re.compile(r"^    if:[ \t]*(.*)$")
ENV_NPM = re.compile(r"^    environment:[ \t]*npm[ \t]*$")
ENV_NAME_NPM = re.compile(r"^      name:[ \t]*npm[ \t]*$")
TAG_TRIGGER = re.compile(r"^\s*tags:")
TAG_PATTERN = "tags: ['npm-v*']"
TAG_CHECK = re.compile(r"npm-v\$\(.*package\.json")
USES = re.compile(r"^\s*(?:- )?uses:")
PIN = re.compile(r"uses:\s*\S+@[0-9a-f]{40}\b")
TAG_CONDITION = "github.ref_type == 'tag'"
DISPATCH = "workflow_dispatch"

GOOD = r"""name: npm
# Publish @ricemath/special to npm with trusted publishing (OIDC). No token secret.
# A tag npm-v<version> publishes. A manual run (workflow_dispatch) is a dry run only.
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - uses: dtolnay/rust-toolchain@df2a88e9fe4098bad09cb42c3dec7187f15861fc # 1.100.1
        with:
          toolchain: 1.100.1
          targets: wasm32-unknown-unknown
      - uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4.4.0
        with:
          node-version: 22
          registry-url: https://registry.npmjs.org
      - run: npm install -g npm@11.5.1
      - name: tag equals the package version
        if: github.ref_type == 'tag'
        run: |
          expected="npm-v$(node -p "require('./wasm/js/package.json').version")"
          if [ "$GITHUB_REF_NAME" != "$expected" ]; then
            echo "tag $GITHUB_REF_NAME must equal $expected" >&2
            exit 1
          fi
      - run: bash wasm/build-npm.sh
      - name: fixture replay of the packaged module
        run: |
          mkdir -p target/wasm
          cargo build --locked -p ricemath-special-wasm --example fixture_results
          target/debug/examples/fixture_results > target/wasm/fixture_results.tsv
          node wasm/tests/replay.mjs wasm/js/ricemath_special_wasm.wasm \
            < target/wasm/fixture_results.tsv
      - run: node --test wasm/tests/package.mjs
      - name: dry run of the publish (manual run only)
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - uses: dtolnay/rust-toolchain@df2a88e9fe4098bad09cb42c3dec7187f15861fc # 1.100.1
        with:
          toolchain: 1.100.1
          targets: wasm32-unknown-unknown
      - uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4.4.0
        with:
          node-version: 22
          registry-url: https://registry.npmjs.org
      - run: npm install -g npm@11.5.1
      - name: tag equals the package version
        if: github.ref_type == 'tag'
        run: |
          expected="npm-v$(node -p "require('./wasm/js/package.json').version")"
          if [ "$GITHUB_REF_NAME" != "$expected" ]; then
            echo "tag $GITHUB_REF_NAME must equal $expected" >&2
            exit 1
          fi
      - run: bash wasm/build-npm.sh
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def job_spans(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Map each job name to the (first, end) indexes of its body lines."""
    if "jobs:" not in lines:
        return {}
    start = lines.index("jobs:") + 1
    heads = []
    for index in range(start, len(lines)):
        match = JOB.match(lines[index])
        if match:
            heads.append((index, match.group(1)))
    spans = {}
    for position, (index, name) in enumerate(heads):
        end = heads[position + 1][0] if position + 1 < len(heads) else len(lines)
        spans[name] = (index + 1, end)
    return spans


def environment_is_npm(body: list[str]) -> bool:
    """Return True when the job sets environment npm, short or name form."""
    for index, line in enumerate(body):
        if ENV_NPM.match(line):
            return True
        if (line.rstrip() == "    environment:" and index + 1 < len(body)
                and ENV_NAME_NPM.match(body[index + 1])):
            return True
    return False


def job_condition(body: list[str]) -> str:
    """Return the if: text of the job, or an empty string."""
    for line in body:
        match = JOB_IF.match(line)
        if match:
            return match.group(1)
    return ""


def step_condition(body: list[str], position: int) -> str:
    """Return the if: text of the step that holds body[position]."""
    start = position
    while start > 0 and not STEP.match(body[start]):
        start -= 1
    end = start + 1
    while end < len(body) and not STEP.match(body[end]):
        end += 1
    condition = ""
    for line in body[start:end]:
        match = STEP_IF.match(line)
        if match:
            condition = match.group(1)
    return condition


def publish_errors(lines: list[str]) -> tuple[list[tuple[int, str]], bool]:
    """Check every npm publish line; also report whether a manual dry run exists."""
    errors = []
    dispatch_dry_run = False
    for name, (start, end) in job_spans(lines).items():
        body = lines[start:end]
        job_if = job_condition(body)
        for position, line in enumerate(body):
            if line.lstrip().startswith("#") or not PUBLISH.search(line):
                continue
            step_if = step_condition(body, position)
            number = start + position + 1
            if DRY_RUN.search(line):
                dispatch_dry_run = dispatch_dry_run or DISPATCH in step_if
                continue
            if TAG_CONDITION not in f"{job_if} {step_if}":
                message = (f"job {name}: npm publish without --dry-run can run "
                           f"on workflow_dispatch; add {TAG_CONDITION} to its if")
                errors.append((number, message))
            if not environment_is_npm(body):
                errors.append((number, f"job {name}: the npm publish has no environment: npm"))
    return errors, dispatch_dry_run


def check_text(text: str) -> list[tuple[int, str]]:
    """Return sorted (line number, message) pairs; line 0 means the whole file."""
    lines = text.split("\n")
    errors = []
    tags = [number for number, line in enumerate(lines, 1) if TAG_TRIGGER.match(line)]
    if not tags:
        errors.append((0, "no tag trigger: the tag pattern must be ['npm-v*']"))
    errors.extend((number, "tag pattern is not npm-v*: the tag trigger must be ['npm-v*']")
                  for number in tags if lines[number - 1].strip() != TAG_PATTERN)
    if not any(TAG_CHECK.search(line) for line in lines):
        message = ("tag/version check is missing: the tag must equal npm-v + "
                   "the wasm/js/package.json version")
        errors.append((0, message))
    if "publish" not in job_spans(lines):
        errors.append((0, "job publish is missing"))
    job_errors, dispatch_dry_run = publish_errors(lines)
    errors.extend(job_errors)
    if not dispatch_dry_run:
        message = ("a manual run must run npm publish --dry-run --access public "
                   "when github.event_name == 'workflow_dispatch'")
        errors.append((0, message))
    errors.extend((number, "action is not pinned by a 40-character commit sha")
                  for number, line in enumerate(lines, 1)
                  if USES.match(line) and not PIN.search(line))
    return sorted(errors)


def expect(*, condition: bool, message: str) -> None:
    """Stop the self-test with message when condition is false."""
    if not condition:
        print(f"check_npm_workflow: self-test failed: {message}", file=sys.stderr)
        raise SystemExit(1)


def self_test() -> None:
    """Prove each failure rule on a mutated copy of GOOD, and the good file passes."""
    expect(condition=check_text(GOOD) == [], message="the good workflow must pass")
    cases = [
        ("npm publish without --dry-run on workflow_dispatch",
         "run: npm publish --dry-run --access public", "run: npm publish --access public",
         "can run on workflow_dispatch"),
        ("publish job without environment npm",
         "    environment: npm\n", "", "environment: npm"),
        ("tag pattern not npm-v*",
         "tags: ['npm-v*']", "tags: ['v*']", "tag pattern is not npm-v*"),
        ("tag/version check missing",
         "npm-v$(", "v$(", "tag/version check is missing"),
        ("action not pinned by sha",
         "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "actions/checkout@v4",
         "40-character commit sha"),
    ]
    for label, old, new, expected in cases:
        mutated = GOOD.replace(old, new)
        expect(condition=mutated != GOOD, message=f"case did not change the text: {label}")
        messages = [message for _, message in check_text(mutated)]
        expect(
            condition=any(expected in message for message in messages),
            message=f"{label}: {messages}",
        )
    print(f"check_npm_workflow: self-test ok ({len(cases)} failure cases and one good file)")


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow file named by argv[1]."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    path = argv[1] if len(argv) > 1 else DEFAULT
    try:
        text = Path(path).read_text(encoding="utf-8")
    except OSError as error:
        print(f"{path}: {error}", file=sys.stderr)
        return 1
    errors = check_text(text)
    for number, message in errors:
        where = f"{path}:{number}" if number else path
        print(f"{where}: {message}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_npm_workflow: {path} ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
