Will inspect merged Perl and C binding work, then complete the assigned API and error tests.
Will preserve the existing plan and use the owner-authorized narrow C export extension if needed.
Will run focused Perl checks and tools/gate.sh; no git writes or publishing.
Initial 46 API tests fail on the skeleton as required; appended 10 C wrappers, generated header, and wrote the table-driven Perl API and errors.
The first API test passes. Building a direct Rust bit oracle and extending tests for error metadata, exports, POD, and library lookup; lint exceptions must be narrowly justified.
Direct Rust bit expectations generated. Expanded Perl test exposed an ABI record passed by value; switched detail to a record pointer, matching the C header.
All numeric cases preserve Rust bits. Corrected record-pointer ABI and NUL trimming; focused error and loader tests now pass. Running full gate.
