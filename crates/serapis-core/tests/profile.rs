use std::path::PathBuf;

use serapis_core::profile::Profile;

const PHONE: &str = include_str!("../../../profiles/phone.json");

#[test]
fn the_shipped_phone_profile_parses() {
    let profile = Profile::from_json(PHONE).expect("the shipped profile must be valid");
    assert_eq!(profile.name, "phone");
    assert_eq!(profile.display.width, 1080);
}

#[test]
fn a_name_that_does_not_match_the_file_is_rejected() {
    let broken = PHONE.replace("\"name\": \"phone\"", "\"name\": \"tablet\"");
    let path = fixture("phone.json", &broken);
    let error = Profile::from_file(&path).unwrap_err();
    assert!(error.to_string().contains("tablet"));
    std::fs::remove_file(path).ok();
}

#[test]
fn snapshot_requires_guest_graphics() {
    let broken = PHONE.replace("\"snapshot_ok\": false", "\"snapshot_ok\": true");
    assert!(Profile::from_json(&broken).is_err());
}

fn fixture(name: &str, contents: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("serapis-profile-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the fixture directory");
    let path = dir.join(name);
    std::fs::write(&path, contents).expect("write the fixture");
    path
}
