use std::ffi::OsString;
use std::path::PathBuf;

use engine::core::config::choose_home;

fn local_app_data() -> Option<OsString> {
    Some("C:\\Local".into())
}

#[test]
fn study_home_wins_over_the_default_folder() {
    let home = choose_home(Some("D:\\Made up".into()), local_app_data(), false).unwrap();
    assert_eq!(home, PathBuf::from("D:\\Made up"));
}

#[test]
fn the_installed_app_and_a_development_build_have_folders_of_their_own() {
    let installed = choose_home(None, local_app_data(), false).unwrap();
    let development = choose_home(None, local_app_data(), true).unwrap();
    assert_eq!(installed, PathBuf::from("C:\\Local").join("study-app-data"));
    assert_eq!(
        development,
        PathBuf::from("C:\\Local").join("study-app-data-dev")
    );
}

#[test]
fn an_empty_study_home_is_refused_and_never_means_the_real_data() {
    assert!(choose_home(Some("".into()), local_app_data(), false).is_err());
}

#[test]
fn no_known_folder_is_an_error() {
    assert!(choose_home(None, None, false).is_err());
}
