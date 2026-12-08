# Worker notes: SPECIAL-PYPI-PUBLISH-JOB

- Plan: add a `publish` job to .github/workflows/wheels.yml on `py-v*` tags with PyPI trusted publishing.
- Pin every `uses:` to a 40-hex SHA with a version comment.
- Add a version/tag check and a gate check in tools/gate.sh.
- Write docs/python-release.md with the release steps and trusted publisher fields.
- 2026-12-08T18:01:22Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-ffbd62efbef14a2787411aaf62896c26.md, tools/gate.sh.
