Plan: add missing Java Special.besselJNu etc. so BindingTest.coverage passes; see how other bindings are made.
Added 22 Java methods (Nu, pairs, zeros) + README + Native.pair varargs; next compile+test
fixed zero overload clash (F32 suffix, test adjusted); building capi to run BindingTest
Done: javac, javadoc, BindingTest all pass; values spot-checked.
