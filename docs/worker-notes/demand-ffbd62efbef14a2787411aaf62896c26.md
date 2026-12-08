# Worker notes: SPECIAL-PYPI-PUBLISH-JOB

- Plan: add a `publish` job to .github/workflows/wheels.yml on `py-v*` tags with PyPI trusted publishing.
- Pin every `uses:` to a 40-hex SHA with a version comment.
- Add a version/tag check and a gate check in tools/gate.sh.
- Write docs/python-release.md with the release steps and trusted publisher fields.
