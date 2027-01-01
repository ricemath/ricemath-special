I will inspect the Fortran bindings, generators, and replay coverage for the 34 requested functions.
I will preserve the C ABI and core results, and make generated changes through their generators.
I will run focused Fortran, coverage, page, and generator checks; the full gate is reserved for factory validation.
The existing generators append C bindings and measured overloads; coverage currently excludes all requested nominal families. I will remove those exceptions first and verify failure, then extend the generators and replay tests.
The strengthened coverage test failed for all 26 nominal functions as expected. Added generator entries for their C ABI shapes and direct measured wrappers; compiling the generated module now before replay tests.
