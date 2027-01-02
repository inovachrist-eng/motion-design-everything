//! A new migration alone does not change a Rust file: without this, cargo keeps the old list.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
