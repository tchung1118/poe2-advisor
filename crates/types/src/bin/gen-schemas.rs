//! Writes the contract JSON schemas to `<workspace>/schemas/`.

use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schemas");
    std::fs::create_dir_all(&dir)?;
    for (name, json) in types::schemas::all_schemas() {
        std::fs::write(dir.join(name), json)?;
    }
    Ok(())
}
