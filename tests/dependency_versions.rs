use serde_json::Value;
use std::fs;

fn read_manifest(path: &str) -> Value {
    let text = fs::read_to_string(path).unwrap_or_else(|error| {
        panic!("failed to read {path}: {error}")
    });
    serde_json::from_str(&text).unwrap_or_else(|error| {
        panic!("failed to parse {path}: {error}")
    })
}

fn declared_version(manifest: &Value, dependency: &str) -> String {
    manifest["dependencies"][dependency]
        .as_str()
        .unwrap_or_else(|| panic!("{dependency} is missing from dependencies"))
        .to_string()
}

/// Guard against the package.json / package-lock.json version drift found in
/// review: tailwindcss was bumped to 4.3.5 everywhere except its own
/// declaration, which stayed at ^4.3.3.
#[test]
fn package_json_and_package_lock_agree_on_bumped_dependencies() {
    let package_json = read_manifest("package.json");
    let lock_manifest = read_manifest("package-lock.json");
    let lock_root = &lock_manifest["packages"][""];

    for dependency in ["tailwindcss", "typescript", "@tailwindcss/vite"] {
        assert_eq!(
            declared_version(&package_json, dependency),
            declared_version(lock_root, dependency),
            "package.json and package-lock.json disagree on {dependency}"
        );
    }
}
