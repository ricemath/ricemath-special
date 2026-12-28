Plan: write tools/gen_swift.py, swift package, gate.sh, tests, README. Started.
gen_swift.py design: scalar, measured(_u), propagate, simple arrays; rest -> not-in-this-package.tsv
gen_swift.py written; next: Package.swift, modulemap, gate.sh, tests, README
page written, check_pages ok; running swift/gate.sh
- 2026-12-28T04:16:07Z launcher: no commit for 61 s; 549 s elapsed. Files changed so far: .gitignore, docs/worker-notes/demand-f5afd6c538924d178d01cfb39e4b17bb.md, swift/Package.swift, swift/README.md, swift/Sources/CRiceMathSpecial/module.modulemap, swift/Sources/RiceMathSpecial/Arrays.swift, swift/Sources/RiceMathSpecial/Measured.swift, swift/Sources/RiceMathSpecial/Propagate.swift, swift/Sources/RiceMathSpecial/Scalar.swift, swift/Sources/RiceMathSpecial/Support.swift, swift/Sources/RiceMathSpecialExample/main.swift, swift/gate.sh.
gate.sh passes (7 tests). now ruff cleanup
ruff clean, check_pages/lints ok; final gate run + commit
