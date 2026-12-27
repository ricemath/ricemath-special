I will reproduce the Java binding coverage failure for the real-order Bessel and zero C functions.
I will inspect the existing Java binding design and add the missing methods using that design.
I will run the affected binding tests and gate steps, without running the full gate within this session.
I will preserve the base branch, generated fixtures, and unrelated project files.
The index contains no code, so I used direct source reads after the required CodeGraph query. Java coverage fails before native calls because all 24 new real-order and zero wrappers are absent; I am adding those wrappers, documentation, and regression coverage.
Added all 24 Java wrappers using the existing native helpers, including pair arrays and caller-owned zero arrays. Updated header coverage for pair results and float zero names; the first focused binding run is in progress. Next I am adding C bit-comparison and error regression cases for the new methods.
The original BindingTest is green. Added 36 C reference calls for the new scalar wrappers and tests for pair ordering, float results, zero-array identity, empty arrays, invalid indices, and unchanged arrays after errors. Unsigned index validation now preserves the k field and argument position. Running the Java suite, documentation checks, and C Bessel tests.
