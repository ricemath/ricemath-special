# demand-9d5ea5a2 SPECIAL-PYTHON-WHEEL-PYRMSPECIAL (post-check fixes)
Plan: fix pyright __all__ findings (static __all__ in stub + runtime), vulture unused attrs (whitelist),
cut new files 7->6 by dropping python/.gitignore (setup.py puts build output under target/), rerun gate.
- edits done (NAMES, stub __all__, whitelist, build under target/, dropped python/.gitignore); running gate
- ruff PYI035 on stub __all__: dropped it, test reads vars(special)['__all__']; gate running
