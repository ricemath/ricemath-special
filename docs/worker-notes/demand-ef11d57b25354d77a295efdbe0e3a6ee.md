I read PLAN.md and the retained review identifies a workflow template comparison failure.
I will inspect the exact expected workflow text and the current test, then align the checked-in copy and template.
I will run the workflow prerequisite regression test and relevant formatting or gate steps.
The focused platform-workflow regression passed, and the workflow pin checker exited 0.
The full prerequisite test file had one unrelated package-list failure because src/lib.rs is missing from the crate package in this checkout; the workflow test itself passed.
I confirmed tests/lint_script.rs and capi/tests/soname.rs already contain the requested platform guards and search/skip behavior.
Next I am checking the final diff and recording the limited verification result.
Final check: the focused platform workflow test passes and git diff --check is clean; the full gate is intentionally not run under the session limit.
