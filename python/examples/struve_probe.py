# Copyright (c) 2026 Kevin J. Rice
"""Print the four Struve functions at 1.0."""

import pyrmathspecial as special

for name in ("struve_h0", "struve_h1", "struve_l0", "struve_l1"):
    print(name, repr(getattr(special, name)(1.0)))
