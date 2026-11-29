//! Compiles the vendored Go template (Helm dialect) parser.

fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor/tree-sitter-go-template/src");
    cc::Build::new()
        .include(&dir)
        .file(dir.join("parser.c"))
        .std("c11")
        .warnings(false)
        .compile("tree-sitter-go-template");
    println!("cargo:rerun-if-changed={}", dir.join("parser.c").display());
}
