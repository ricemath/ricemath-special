Implement the 31 assigned Perl C-ABI gaps using the package's existing binding forms.
Read the Perl rules, README and replay tests before changing bindings.
Add focused replay coverage and update the generated language gap list and Perl documentation.
Run the focused Perl and parity checks; the factory will run the full gate.
The new scalar existence test failed on all 12 names before implementation. Added the scalar binding rows and measured-name mappings; mw-test does not support Perl here, so use the declared prove command directly. Native library build is running.
- 2027-01-01T01:17:19Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/language-coverage.md, docs/worker-notes/demand-531d5b680e2143ad86dce33df69e2dcf.md, perl/README.md, perl/lib/Math/RiceMath/Special.pm, perl/lib/Math/RiceMath/Special/Complex.pm, perl/t/03-part3.t, perl/t/13-language-gaps.t.
Added complex/list bindings and native bulk buffers, including limits, bins, groups and merge. Complex smoke call succeeds. Statistics smoke call returned bad-argument status; inspect native validation before finishing replay tests.
- 2027-01-01T01:18:51Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: docs/language-coverage.md, docs/worker-notes/demand-531d5b680e2143ad86dce33df69e2dcf.md, perl/MANIFEST, perl/README.md, perl/lib/Math/RiceMath/Special.pm, perl/lib/Math/RiceMath/Special/Bulk.pm, perl/lib/Math/RiceMath/Special/BulkRecord.pm, perl/lib/Math/RiceMath/Special/Complex.pm, perl/t/03-part3.t, perl/t/13-language-gaps.t.
