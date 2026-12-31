# Copyright (c) 2026 Kevin J. Rice
"""The assistant file is part of the package and equals docs/assistant/functions.json."""

import importlib.resources
import json
from pathlib import Path

DOCS = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


def test_package_has_assistant_json() -> None:
    """Given the package, when assistant.json is opened, then it lists functions and groups."""
    text = importlib.resources.files("pyrmathspecial").joinpath("assistant.json").read_text("utf-8")
    data = json.loads(text)
    if data["library"] != "pyrmathspecial" or not data["functions"] or not data["groups"]:
        message = "assistant.json lacks its library, functions or groups"
        raise AssertionError(message)


def test_package_copy_equals_docs() -> None:
    """Given a source tree, when both files are read, then the package copy equals the docs file."""
    if not DOCS.is_file():
        return  # an installed wheel has no docs folder
    package = importlib.resources.files("pyrmathspecial").joinpath("assistant.json")
    if package.read_bytes() != DOCS.read_bytes():
        message = "assistant.json differs from docs/assistant/functions.json"
        raise AssertionError(message)
