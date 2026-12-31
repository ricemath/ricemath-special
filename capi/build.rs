//! Pass Cargo's target triples to the SONAME integration test.

fn main() {
    println!(
        "cargo:rustc-env=RM_HOST_TRIPLE={}",
        std::env::var("HOST").unwrap()
    );
    println!(
        "cargo:rustc-env=RM_TARGET_TRIPLE={}",
        std::env::var("TARGET").unwrap()
    );
}
