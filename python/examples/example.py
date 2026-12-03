#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Run the C guide's example through the Python API."""

import math
import sys

import ricemath_special as special

sys.stdout.write(f"gamma(4.5) = {special.gamma(4.5):.17g}\n")
sys.stdout.write(f"ln_gamma(100) = {special.ln_gamma(100):.17g}\n")
value = special.erf(0.5)
sys.stdout.write(f"erf(0.5) = {value:.17g}\n")
sys.stdout.write(f"erf_inv(erf(0.5)) = {special.erf_inv(value):.17g}\n")
sys.stdout.write(f"gamma_p(2.5, 1.5) = {special.gamma_p(2.5, 1.5):.17g}\n")
sys.stdout.write(f"beta_inc(2.5, 3.5, 0.4) = {special.beta_inc(2.5, 3.5, 0.4):.17g}\n")
sys.stdout.write(f"gamma_f32(4.5) = {special.gamma_f32(4.5):.9g}\n")

try:
    special.gamma(-3)
except special.SpecialError as error:
    sys.stdout.write(
        f"gamma(-3): code {error.code}, kind {error.kind}, "
        f"position {error.code >> 8}, name {error.kind_name}\n",
    )

try:
    special.gamma_p(2.5, math.nan)
except special.SpecialError as error:
    sys.stdout.write(
        f"gamma_p(2.5, NaN): code {error.code}, kind {error.kind}, "
        f"position {error.code >> 8}, name {error.kind_name}\n",
    )
    sys.stdout.write(f"detail field {error.name}\n")
