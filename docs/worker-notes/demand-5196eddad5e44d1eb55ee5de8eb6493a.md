Implement the C archive release workflow and document its archive layout and checksum verification.
Read the repository plan, rules, gate, and existing workflow patterns before editing.
Add a Rust workflow contract test first and confirm that it fails before implementation.
Run focused tests and the project gate without network use or publishing.
The gate rejects retired macOS runners; use its supported macos-15-intel and macos-15 runners for the two requested targets. Added the contract test first, then implemented staging, native smoke checks, deterministic packing, and tag-only uploads.
Confirmed the new tests fail on the original tree and pass with the workflow and documentation. Started the full gate; next check archive scripts with isolated synthetic library files and verify repeatable bytes.
Added an offline Rust test that executes the embedded staging and packing scripts for every target, including both Windows static-library cases. It compares archive contents and repeats packing after timestamp changes. Set the macOS dylib install name to @rpath for use after extraction.
Workflow YAML and all bash/Python blocks parse offline. The gate passed action-pin, runner, documentation, lint, and fixture checks and is running workspace tests. No gate script changes are needed.
