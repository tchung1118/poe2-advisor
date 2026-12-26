use std::path::PathBuf;

#[test]
fn schemas_are_fresh() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schemas");
    for (name, json) in types::schemas::all_schemas() {
        let on_disk = std::fs::read(dir.join(name)).ok();
        assert!(
            on_disk.as_deref() == Some(json.as_bytes()),
            "schemas/ out of date: run cargo run -p types --bin gen-schemas ({name})"
        );
    }
}
