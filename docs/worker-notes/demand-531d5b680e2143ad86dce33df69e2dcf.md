Implement the 31 assigned Perl C-ABI gaps using the package's existing binding forms.
Read the Perl rules, README and replay tests before changing bindings.
Add focused replay coverage and update the generated language gap list and Perl documentation.
Run the focused Perl and parity checks; the factory will run the full gate.
The new scalar existence test failed on all 12 names before implementation. Added the scalar binding rows and measured-name mappings; mw-test does not support Perl here, so use the declared prove command directly. Native library build is running.
