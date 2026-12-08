# Copyright (c) 2026 Kevin J. Rice
# vulture whitelist: public stub parameters (owner 2026-12-02)
"""Names of the public stub functions and parameters in the .pyi file."""

import types

w = types.SimpleNamespace()
PARAMETERS = (w.a, w.b, w.n, w.p, w.q, w.x)
FUNCTIONS = (
    w.beta_f32,
    w.ln_beta,
    w.ln_beta_f32,
    w.gamma_ratio,
    w.gamma_ratio_f32,
    w.pochhammer,
    w.pochhammer_f32,
    w.gamma_p_f32,
    w.gamma_q,
    w.gamma_q_f32,
    w.gamma_p_inv_f32,
    w.gamma_q_inv,
    w.gamma_q_inv_f32,
    w.beta_inc_f32,
    w.beta_inc_inv,
    w.beta_inc_inv_f32,
    # Read by Python and setuptools: help(), inspect.signature() and setup.py has_ext_modules.
    w.__doc__,
    # Read by the package tests (test_package.py) through function.__qualname__.
    w.__qualname__,
    w.__signature__,
    w.has_ext_modules,
)
