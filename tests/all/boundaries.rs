//! Who may know whom. A new `use` in the wrong direction fails here.

use std::{fs, path::Path};

/// A layer, and what it must not name.
const FORBIDDEN: [(&str, &[&str]); 4] = [
    ("src/domain", &["port", "usecase", "adapter", "handler"]),
    ("src/port.rs", &["usecase", "adapter", "handler"]),
    ("src/usecase", &["adapter", "handler"]),
    ("src/adapter", &["usecase", "handler"]),
];

#[test]
fn every_layer_knows_only_what_is_further_in() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (layer, others) in FORBIDDEN {
        let files = rust_files(&root.join(layer));
        assert!(!files.is_empty(), "{layer} has no files");
        for (file, code) in files {
            for other in others {
                assert!(
                    !names(&code, other),
                    "{file} is in {layer} and must not know {other}"
                );
            }
        }
    }
}

/// `crate::adapter`, or `adapter::` inside `use crate::{…}`.
fn names(code: &str, layer: &str) -> bool {
    code.contains(&format!("crate::{layer}"))
        || code
            .split("use crate::{")
            .skip(1)
            .filter_map(|rest| rest.split_once(';'))
            .any(|(used, _)| used.contains(&format!("{layer}::")))
}

fn rust_files(path: &Path) -> Vec<(String, String)> {
    if path.is_dir() {
        return fs::read_dir(path)
            .unwrap()
            .flat_map(|entry| rust_files(&entry.unwrap().path()))
            .collect();
    }
    if path.extension().is_none_or(|kind| kind != "rs") {
        return Vec::new();
    }
    vec![(
        path.display().to_string(),
        fs::read_to_string(path).unwrap(),
    )]
}
