Plan: fix python test_public_stubs (__name__ of ln_hyp1f1), ruff line 104 in python tests, ruff-baseline diff.
ruff baseline E501 in tools/gen_capi.py fixed; building capi to run python tests
python test_package passes; plain_bad.c errors are expected negative test in capi/tests/c_release.rs. done.
