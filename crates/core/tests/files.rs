use ingle_core::files::{free_path, profile_bytes};

#[test]
fn free_path_never_overwrites_and_stays_in_the_folder() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::write(dir.join("a.pdf"), "x").unwrap();
    assert_eq!(free_path(dir, "b.pdf"), dir.join("b.pdf"));
    assert_eq!(free_path(dir, "a.pdf"), dir.join("a (1).pdf"));
    assert_eq!(free_path(dir, "../../a.pdf"), dir.join("a (1).pdf"));
    assert_eq!(free_path(dir, ""), dir.join("download"));
}

#[test]
fn profile_bytes_needs_32_hex_characters() {
    assert_eq!(profile_bytes("000102030405060708090a0b0c0d0eff").unwrap()[15], 255);
    assert_eq!(profile_bytes("xyz"), None);
    assert_eq!(profile_bytes("zz0102030405060708090a0b0c0d0eff"), None);
}
