use support::fakes::make_fake_platform;

#[test]
fn the_test_app_reads_only_what_is_inside_the_folder_of_the_web_files() {
    let (platform, _) = make_fake_platform();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    for outside in ["../Cargo.toml", "a/../../Cargo.toml", file] {
        assert!((platform.read_asset)(outside).is_none(), "{outside}");
    }
}
