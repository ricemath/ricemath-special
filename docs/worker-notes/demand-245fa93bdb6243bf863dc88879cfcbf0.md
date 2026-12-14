I will continue the existing Ada crate implementation and reproduce the retained gate failure.
I will check the repository plan, provenance rules, and existing Ada gate integration first.
I will make the smallest authorized repair, run focused checks, and run the complete gate.
I will keep generated fixtures and unrelated implementation files unchanged.
Reproduced gate failure: the prerequisite regression rejects Ada skip lines in the main gate. Moved the Ada checks into ada/gate.sh, called after Go; next run focused Node and Ada checks.
