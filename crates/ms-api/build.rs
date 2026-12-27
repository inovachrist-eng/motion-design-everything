//! A new build of the portal must be embedded again.
fn main() {
    println!("cargo:rerun-if-changed=../../portail/dist");
}
