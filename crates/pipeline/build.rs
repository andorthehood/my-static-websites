use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=Cargo.toml");

    let mut assets = String::new();
    let mut pages = String::new();
    for line in include_str!("Cargo.toml").lines() {
        let Some(table) = line.trim_start().strip_prefix("[dependencies.") else {
            continue;
        };
        let (name, _) = table
            .split_once(']')
            .expect("valid plugin dependency table");
        let name = name.trim();
        let plugin = name.replace('-', "_");
        if name.starts_with("page-") {
            pages.push_str(&format!(
                "    PageTransformer {{
        input_extension: {plugin}::INPUT_EXTENSION,
        apply: {plugin}::transform,
    }},\n"
            ));
        } else {
            assets.push_str(&format!(
                "    AssetTransformer {{
        input_extension: {plugin}::INPUT_EXTENSION,
        output_extension: {plugin}::OUTPUT_EXTENSION,
        apply: {plugin}::transform,
    }},\n"
            ));
        }
    }

    let registry = format!(
        "const ASSET_TRANSFORMERS: &[AssetTransformer] = &[\n{assets}];\n\
         const PAGE_TRANSFORMERS: &[PageTransformer] = &[\n{pages}];\n"
    );
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR"));
    fs::write(out_dir.join("registry.rs"), registry)
}
