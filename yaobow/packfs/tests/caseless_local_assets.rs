use std::{
    fs,
    io::{ErrorKind, Read},
    time::{SystemTime, UNIX_EPOCH},
};

use mini_fs::StoreExt;

#[test]
fn loose_assets_support_case_insensitive_paths_and_listings() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "packfs-caseless-{}-{unique}",
        std::process::id()
    ));
    fs::create_dir_all(root.join("Config/Data")).unwrap();
    fs::write(root.join("Config/Data/ScriptList.ini"), b"game scripts").unwrap();

    let vfs = packfs::init_virtual_fs(&root, None);
    let mut contents = String::new();
    vfs.open("/config/data/scriptlist.INI")
        .unwrap()
        .read_to_string(&mut contents)
        .unwrap();
    assert_eq!(contents, "game scripts");
    let entries: Vec<_> = vfs
        .entries("/CONFIG/data")
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(entries
        .iter()
        .any(|entry| entry.name.to_string_lossy().ends_with("ScriptList.ini")));
    assert_eq!(
        vfs.open("/config/data/missing.ini").err().unwrap().kind(),
        ErrorKind::NotFound
    );

    fs::remove_dir_all(root).unwrap();
}
