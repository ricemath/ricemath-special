Implement the C archive release workflow and document its archive layout and checksum verification.
Read the repository plan, rules, gate, and existing workflow patterns before editing.
Add a Rust workflow contract test first and confirm that it fails before implementation.
Run focused tests and the project gate without network use or publishing.
The gate rejects retired macOS runners; use its supported macos-15-intel and macos-15 runners for the two requested targets. Added the contract test first, then implemented staging, native smoke checks, deterministic packing, and tag-only uploads.
Confirmed the new tests fail on the original tree and pass with the workflow and documentation. Started the full gate; next check archive scripts with isolated synthetic library files and verify repeatable bytes.
