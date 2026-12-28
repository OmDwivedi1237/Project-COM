use std::ffi::OsString;
use std::path::Path;

use engine::core::config::{Config, check_config, read_config};
use engine::core::errors::Result;
use support::make_test_app::TestFolder;

const LOCAL: (&str, &str) = ("LOCALAPPDATA", "C:\\Local");

/// Never the environment of this PC.
fn check(environment: &[(&str, &str)], is_development: bool) -> Result<Config> {
    let read = |name: &str| {
        let found = environment.iter().find(|(key, _)| *key == name);
        found.map(|(_, value)| OsString::from(value))
    };
    check_config(read, is_development)
}

fn check_home(home: &str) -> Result<Config> {
    check(&[LOCAL, ("STUDY_HOME", home)], false)
}

#[test]
fn study_home_wins_over_the_default_folder() {
    let config = check_home("D:\\Made up\\Übung").unwrap();
    assert_eq!(config.home, Path::new("D:\\Made up\\Übung"));
}

#[test]
fn the_installed_app_and_a_development_build_share_neither_folder_nor_port() {
    let installed = check(&[LOCAL], false).unwrap();
    assert_eq!(installed.home, Path::new("C:\\Local\\study-app-data"));
    assert_eq!(installed.port, 8787);

    let development = check(&[LOCAL], true).unwrap();
    assert_eq!(development.home, Path::new("C:\\Local\\study-app-data-dev"));
    assert_eq!(development.port, 8788);
}

#[test]
fn only_the_installed_app_with_its_own_data_may_start_with_windows() {
    let own_home = [LOCAL, ("STUDY_HOME", "D:\\Made up")];
    for (environment, is_development, is_installed) in [
        (&own_home[..1], false, true),
        (&own_home[..], false, false),
        (&own_home[..1], true, false),
        (&own_home[..], true, false),
    ] {
        let config = check(environment, is_development).unwrap();
        assert_eq!(config.is_installed, is_installed, "{environment:?}");
    }
}

#[test]
fn a_program_without_its_uninstaller_beside_it_is_not_installed() {
    // This test program, or a release build that was never installed.
    assert!(!read_config(false).unwrap().is_installed);
}

#[test]
fn a_refused_study_home_never_means_the_real_data() {
    for home in ["", "study", "..\\study", "\\study", "C:study"] {
        let error = check_home(home).unwrap_err();
        assert!(error.message.contains("STUDY_HOME"), "{home}: {error:?}");
    }
}

#[test]
fn no_known_folder_is_an_error() {
    assert!(check(&[], false).is_err());
}

#[test]
fn a_folder_inside_a_git_repository_is_refused() {
    let folder = TestFolder::new();
    let inside = folder.path().join("a").join("b");
    assert!(check_home(inside.to_str().unwrap()).is_ok());

    std::fs::create_dir(folder.path().join(".git")).unwrap();
    for home in [folder.path(), &inside] {
        assert!(check_home(home.to_str().unwrap()).is_err(), "{home:?}");
    }
}

#[test]
fn a_folder_with_the_name_of_a_cloud_drive_is_refused() {
    for home in [
        "C:\\Users\\sam\\OneDrive\\study",
        "C:\\Users\\sam\\onedrive - Made Up School\\study",
        "D:\\Dropbox",
        "D:\\Dropbox (Personal)\\study",
        "D:\\Made Up Team Dropbox\\Sam\\study",
        "C:\\Users\\sam\\Google Drive\\study",
        "C:\\Users\\sam\\My Drive (sam@example.com)\\study",
        "G:\\My Drive\\study",
        "G:\\Shared drives\\study",
    ] {
        assert!(check_home(home).is_err(), "{home}");
    }
    for home in ["C:\\Users\\sam\\study", "C:\\My Drives", "C:\\Drop"] {
        assert!(check_home(home).is_ok(), "{home}");
    }
}

#[test]
fn a_moved_onedrive_folder_is_known_from_the_environment() {
    for name in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        let check_in = |home| check(&[(name, "D:\\Cloud"), ("STUDY_HOME", home)], false);
        assert!(check_in("d:\\cloud\\study").is_err(), "{name}");
        assert!(check_in("D:\\study\\..\\Cloud").is_err(), "{name}");
        assert!(check_in("D:\\Cloudless\\study").is_ok(), "{name}");
    }
    let unset = check(&[("OneDrive", ""), ("STUDY_HOME", "D:\\study")], false);
    assert!(unset.is_ok());
}

#[test]
fn a_port_that_is_no_port_is_refused() {
    let check_port = |port| check(&[LOCAL, ("STUDY_PORT", port)], false);
    assert_eq!(check_port("9000").unwrap().port, 9000);
    for port in ["", "0", "-1", "65536", "phone"] {
        assert!(check_port(port).is_err(), "{port}");
    }
}
