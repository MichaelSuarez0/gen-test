fn main() {
    println!("cargo:rerun-if-changed=data/examenes");
    if let Ok(entries) = std::fs::read_dir("data/examenes") {
        for entry in entries.flatten() {
            println!("cargo:rerun-if-changed={}", entry.path().display());
        }
    }
}
