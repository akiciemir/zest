fn main() {
    println!("cargo:rerun-if-changed=src/img/zest.rc");
    println!("cargo:rerun-if-changed=src/img/zest.ico");
    println!("cargo:rerun-if-changed=src/img/zest.manifest");
    embed_resource::compile("src/img/zest.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}
