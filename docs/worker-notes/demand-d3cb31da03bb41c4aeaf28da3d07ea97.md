Start: gate failure is a rustfmt diff in capi/src/lib.rs ~1614 (voigt_profile_dsigma/dgamma, fresnel_c). Plan: look at the region, run cargo fmt on capi, check.
Added missing #[rustfmt::skip] before fresnel_c f1! in capi/src/lib.rs; cargo fmt --all --check and cargo check capi pass. Done.
