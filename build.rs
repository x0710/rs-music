fn main() {
    println!("cargo:rerun-if-changed=packaging/windows/rs-music.rc");
    println!("cargo:rerun-if-changed=packaging/windows/rs-music.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile_for(
            "packaging/windows/rs-music.rc",
            ["rs-music"],
            embed_resource::ParamsIncludeDirs(["packaging/windows"]),
        )
        .manifest_required()
        .expect("could not embed the rs-music Windows icon");
    }
}
