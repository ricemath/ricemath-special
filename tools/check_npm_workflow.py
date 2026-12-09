#!/usr/bin/env python3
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
TAG_CHECK = re.compile(r"npm-v\$\(.*package\.json")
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
          node wasm/tests/replay.mjs wasm/js/ricemath_special_wasm.wasm < target/wasm/fixture_results.tsv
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


def job_spans(lines):
    """Map each job name to (first body index, end index) in lines (0-based)."""
    try:
        start = lines.index("jobs:") + 1
    except ValueError:
        return {}
    heads = [(i, JOB.match(lines[i]).group(1)) for i in range(start, len(lines)) if JOB.match(lines[i])]
    spans = {}
    for pos, (i, name) in enumerate(heads):
        end = heads[pos + 1][0] if pos + 1 < len(heads) else len(lines)
        spans[name] = (i + 1, end)
    return spans


def environment_is_npm(body):
    for k, line in enumerate(body):
        if re.match(r"^    environment:[ \t]*npm[ \t]*$", line):
            return True
        if line.rstrip() == "    environment:" and k + 1 < len(body):
            if re.match(r"^      name:[ \t]*npm[ \t]*$", body[k + 1]):
                return True
    return False


def job_condition(body):
    for line in body:
        match = JOB_IF.match(line)
        if match:
            return match.group(1)
    return ""


def check_text(text):
    """Return a sorted list of (line number, message); line 0 means the whole file."""
    lines = text.split("\n")
    errors = []
    tags = [n for n, line in enumerate(lines, 1) if re.match(r"^\s*tags:", line)]
    if not tags:
        errors.append((0, "no tag trigger: the tag pattern must be ['npm-v*']"))
    for n in tags:
        if lines[n - 1].strip() != "tags: ['npm-v*']":
            errors.append((n, "tag pattern is not npm-v*: the tag trigger must be ['npm-v*']"))
    if not any(TAG_CHECK.search(line) for line in lines):
        errors.append((0, "tag/version check is missing: the tag must equal npm-v + the wasm/js/package.json version"))

    spans = job_spans(lines)
    if "publish" not in spans:
        errors.append((0, "job publish is missing"))
    dispatch_dry_run = False
    for name, (start, end) in spans.items():
        body = lines[start:end]
        job_if = job_condition(body)
        for k, line in enumerate(body):
            if line.lstrip().startswith("#") or not PUBLISH.search(line):
                continue
            step = k
            while step > 0 and not STEP.match(body[step]):
                step -= 1
            step_end = step + 1
            while step_end < len(body) and not STEP.match(body[step_end]):
                step_end += 1
            step_if = ""
            for step_line in body[step:step_end]:
                match = STEP_IF.match(step_line)
                if match:
                    step_if = match.group(1)
            number = start + k + 1
            if DRY_RUN.search(line):
                if DISPATCH in step_if:
                    dispatch_dry_run = True
                continue
            if TAG_CONDITION not in (job_if + " " + step_if):
                errors.append((number, f"job {name}: npm publish without --dry-run can run on workflow_dispatch; "
                                       f"add {TAG_CONDITION} to its if"))
            if not environment_is_npm(body):
                errors.append((number, f"job {name}: the npm publish has no environment: npm"))
    if not dispatch_dry_run:
        errors.append((0, "a manual run must run npm publish --dry-run --access public "
                          "when github.event_name == 'workflow_dispatch'"))

    for number, line in enumerate(lines, 1):
        if re.match(r"^\s*(?:- )?uses:", line) and not PIN.search(line):
            errors.append((number, "action is not pinned by a 40-character commit sha"))
    return sorted(errors)


def self_test():
    assert check_text(GOOD) == [], "the good workflow must pass"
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
        assert mutated != GOOD, f"self-test case did not change the text: {label}"
        messages = [message for _, message in check_text(mutated)]
        assert any(expected in message for message in messages), f"self-test failed: {label}: {messages}"
    print(f"check_npm_workflow: self-test ok ({len(cases)} failure cases and one good file)")


def main(argv):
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
