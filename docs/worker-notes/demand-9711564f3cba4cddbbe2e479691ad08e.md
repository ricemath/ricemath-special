Trace the reported Ada uncertainty coverage failures for the new real-order Bessel C bindings.
Reproduce the failing Rust tests before changing coverage declarations.
Keep the C ABI and existing Ada API intact; run focused gate steps only.
Full gate is deferred to the factory under the session time limit.
Reproduced all three coverage failures: six Bessel measured declarations are absent from Ada.
The new C forms hold order exact and measure x; inspect the existing Ada C bridge before adding matching wrappers.
Added six working Ada measured wrappers and C _u imports; the original coverage tests now pass (3/3).
These measured-only C exports provide no gradient; Ada returns Count=0 and documents that contract. Next: runtime regression tests and Ada gate checks.
