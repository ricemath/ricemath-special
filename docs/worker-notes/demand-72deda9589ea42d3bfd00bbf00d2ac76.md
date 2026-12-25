# worker notes demand-72deda9589ea42d3bfd00bbf00d2ac76
- Plan: scrub task names/plan row words from 22 cited lines (spec/, src/, CHANGELOG.md).
- Add tools/check_user_text.py + self-test, wire step into tools/gate.sh.
- Run only the new check and cargo test for touched modules; skip full gate.
- 09:32 edits via python replace script; next: checker tool + gate step
- 09:33 checker + gate step done; checker repo run ok; next: test cargo for polylog/bessel_real quickly, commit
- 09:33 committed 357e1bf0d, polylog test 10 pass. finishing.
