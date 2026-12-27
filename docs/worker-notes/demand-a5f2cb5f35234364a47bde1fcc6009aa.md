# Worker notes
- Plan: remove registry version numbers and release dates from pip/npm install lines and release sentences in README, python/, wasm/js/, go/, perl/, docs/.
- Add a check test under tests/ that fails on 0.0.0-style version on pip/npm install lines.
- Fix failing test release_notes_and_footer in tests/readme_for_users.rs.
