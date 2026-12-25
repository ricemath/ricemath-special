start: read AGENTS.md, inspect fortran/ for 42 missing fns, add wrappers+tests+docs
generated wrappers via tools/gen_fortran_airy_bessel_stable.py; next replay+coverage tests, docs
wrappers committed; airy_bessel.f90 test written; next build + run, then stable test, coverage test, docs
airy_bessel passes (1201 rows). next stable test, coverage test, docs
stable+coverage tests pass; next gate.sh step text, README/docs/CHANGELOG
docs, gate step name, README done; running full fpm test
all fpm tests pass; final commit
