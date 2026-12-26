Start: find ricemath_special_mex help text warning (doc_cache_create); fix the mex help so Octave can parse it.
Plan: reproduce via build mex + test_pkg; likely add help text .m beside mex in package inst.
Fixed: build_pkg.m writes help-only ricemath_special_mex.m into inst; test_pkg passes with no warning; mh_style ok.
