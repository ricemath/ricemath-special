I will inspect the MATLAB bindings and the declared gate before changing the named task files.
I will add checked documentation and an isolated Octave package build/install test.
I will keep fixture and generated sources unchanged and verify with focused tests and the project gate.
Added documentation and package tests first; their initial run must fail before the example, document and builder exist. Octave 11 and miss_hit are available; the package test isolates both paths and package registries.
Both new tests failed as expected before implementation. Added the example, package metadata and staged builder; observed that restoring Octave local_list may create a user configuration file, so package installation will run in a separate Octave process with temporary registries.
Read installed Octave package manual sections and confirmed no packages are installed. Added the documentation, full function table and README bullet; new MATLAB files pass style, lint and metrics. Next checking native example output and actual isolated package installation.
Package installation passed in a fresh Octave session with temporary registries and verified both double and single results. Captured the documented output directly from the native example; corrected script evaluation to avoid Octave run changing directories and invalidating relative gate paths.
Focused tests pass: document source/output/API checks, altered-output diagnostic, isolated package install/load/uninstall, and rejection of checkout staging. All MATLAB style/lint/metric checks pass; started the full project gate.
