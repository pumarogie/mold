use std::{fs, process::Command};

#[test]
fn rejects_duplicate_outputs_before_writing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for folder in ["a", "b"] {
        fs::create_dir(root.join(folder)).unwrap();
        fs::write(root.join(folder).join("item.json"), r#"{"x":1}"#).unwrap();
    }
    let result = Command::new(env!("CARGO_BIN_EXE_mold"))
        .current_dir(root)
        .args(["a/item.json", "b/item.json", "--ts", "--output", "out"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("overwrite item.ts"));
    assert!(!root.join("out").exists());
}
