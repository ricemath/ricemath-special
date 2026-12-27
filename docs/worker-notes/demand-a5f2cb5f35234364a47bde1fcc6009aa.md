# Worker notes
- Plan: remove registry version numbers and release dates from the pip and npm lines and release sentences in the README pages.
- The install-line check (tools/check_install_lines.py) was already in the gate on this branch.
- Restored README 0.1.0 and 0.1.1 history bullets: the readme_for_users test requires them.
- Focused checks run: check_install_lines.py self-test and run; cargo test readme_for_users (7 passed).
