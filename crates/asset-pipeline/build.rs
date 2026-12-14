use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=Cargo.toml");

    let mut registry = String::from("const TRANSFORMERS: &[Transformer] = &[\n");
    for line in include_str!("Cargo.toml").lines() {
        let Some(table) = line.trim_start().strip_prefix("[dependencies.") else {
            continue;
        };
        let (name, _) = table
            .split_once(']')
            .expect("valid plugin dependency table");
        let plugin = name.trim().replace('-', "_");
        registry.push_str(&format!(
            "    Transformer {{
        input_extension: {plugin}::INPUT_EXTENSION,
        output_extension: {plugin}::OUTPUT_EXTENSION,
        apply: {plugin}::transform,
    }},\n"
        ));
    }
    registry.push_str("];\n");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR"));
    fs::write(out_dir.join("registry.rs"), registry)
}
