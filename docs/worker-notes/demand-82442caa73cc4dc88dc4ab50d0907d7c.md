Task: document the Excel XLL and check its documented names and example through the C harness.
Read repository rules and existing XLL interfaces before edits.
Write the failing documentation check first, then the guide and single README bullet.
Run focused harness checks and tools/gate.sh; leave changes on disk for the launcher.
Read XLL registration, ABI, replay and gate: 44 UDFs; gate includes C checks through harness.c. CodeGraph has no matching indexed source, so read the named files directly. Windows compiler, Rust target and wine are installed.
