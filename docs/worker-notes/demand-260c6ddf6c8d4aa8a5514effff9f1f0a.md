# Worker notes: SPECIAL-NPM-PUBLISH-JOB-SAFE

- Plan: split .github/workflows/npm.yml into a build job (tests, dry run on manual run) and a publish job (environment npm, tag only).
- Plan: add tools/check_npm_workflow.py (standard library, --self-test) and call it from tools/gate.sh.
- Plan: run the check, the gate, and actionlint (actionlint may be missing on this machine).
- Done: npm.yml split (build dry run, publish on tag with environment npm); check_npm_workflow.py passes self-test and real file; gate.sh calls it. chmod 644 was denied (file is 664). actionlint not installed. Next: run tools/gate.sh.
