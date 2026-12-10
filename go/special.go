package special

// Version is the version of the corresponding Rust crate.
const Version = "0.1.1"

// Float admits either floating-point precision, including user-defined types.
type Float interface{ ~float32 | ~float64 }
