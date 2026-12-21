/// The release number comes from the root VERSION file; the Cargo version stays fixed.
fn main() {
    println!("cargo::rerun-if-changed=../VERSION");
    let version = std::fs::read_to_string("../VERSION").expect("../VERSION");
    println!("cargo::rustc-env=MEMBURN_VERSION={}", version.trim());
}
