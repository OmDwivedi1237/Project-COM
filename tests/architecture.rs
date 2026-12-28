//! Reads the source files and fails if one breaks a rule that the compiler can't hold.
//! A rule is a function over the path and the text of one file, and gives back what is wrong.
use std::path::Path;

use serde_json::{Value, json};

type Rule = fn(path: &str, text: &str) -> Vec<String>;

const RULES: [Rule; 6] = [
    keep_files_short,
    keep_windows_in_src_tauri,
    keep_rules_pure,
    keep_words_where_listed,
    call_routes_only_through_call_api,
    let_panics_unwind,
];

const FOLDERS: [&str; 6] = [
    "crates",
    "src-tauri",
    "src/web",
    "tests",
    "scripts",
    ".cargo",
];
const ENDINGS: [&str; 8] = ["rs", "toml", "sql", "ts", "tsx", "css", "mjs", "ps1"];
/// Made by a program: Tauri's schemas, our TypeScript types.
const GENERATED: [&str; 3] = [
    "src-tauri/gen",
    "src-tauri/permissions",
    "src/web/api-types",
];

const LONGEST_FILE_LINES: usize = 500;

/// What `crates/rules` may use. A plan that needs another crate adds it to A1 in SHARED.md first.
const CRATES_FOR_RULES: [&str; 9] = [
    "serde",
    "serde_json",
    "ts-rs",
    "jiff",
    "schemars",
    "unicode-normalization",
    "num-rational",
    "num-bigint",
    "num-traits",
];

/// Words that the program may use in these files and folders only.
const KEPT_WORDS: [(&[&str], &[&str]); 4] = [
    (
        &["rusqlite", "serde_rusqlite"],
        &["crates/engine/src/core/", "crates/engine/src/backup/"],
    ),
    // Where a secret may be opened: where it is defined, stored or sent.
    (
        &["reveal"],
        &[
            "crates/engine/src/core/secret.rs",
            "crates/engine/src/core/secret_store.rs",
            "crates/engine/src/canvas/client.rs",
            "crates/engine/src/canvas/token_login.rs",
        ],
    ),
    // The only ways out of this PC. Each checks where it goes.
    (
        &["reqwest"],
        &[
            "crates/engine/src/core/public_fetch.rs",
            "crates/engine/src/canvas/client.rs",
            "crates/engine/src/canvas/address.rs",
        ],
    ),
    // How the student logs in to Canvas is nobody else's business.
    (
        &["CanvasLogin", "TokenLogin"],
        &["crates/engine/src/canvas/"],
    ),
];

#[test]
fn every_file_follows_every_rule() {
    let files = read_files();
    for known in [
        "Cargo.toml",
        "crates/engine/src/app.rs",
        "src/web/core/call-api.ts",
    ] {
        assert!(
            files.iter().any(|(path, _)| path == known),
            "{known} was not read"
        );
    }
    let problems: Vec<_> = files
        .iter()
        .flat_map(|(path, text)| RULES.iter().flat_map(move |rule| rule(path, text)))
        .collect();
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

/// The repo is public. `git add` leaves out what this answers with yes.
fn is_ignored(path: &str) -> bool {
    let mut git = std::process::Command::new("git");
    let status = git
        .args(["check-ignore", "--quiet", "--no-index", path])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .status()
        .unwrap();
    status.success()
}

#[test]
fn git_takes_documents_from_the_fixtures_only_and_env_files_from_nowhere() {
    for private in [
        ".env",
        ".env.local",
        "tests/fixtures/.env",
        "tests/fixtures/.env.local",
        "tests/fixtures/canvas/.env.production",
        "tests/fixtures/token.dpapi",
        "syllabus.pdf",
        "docs/week.ics",
    ] {
        assert!(is_ignored(private), "{private}");
    }
    for made_up in ["a.pdf", "a.docx", "canvas/a.pptx", "canvas/a.ics", "a.json"] {
        let path = format!("tests/fixtures/{made_up}");
        assert!(!is_ignored(&path), "{path}");
    }
}

fn read_json(path: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    serde_json::from_str(&std::fs::read_to_string(root.join(path)).unwrap()).unwrap()
}

/// A9 in SHARED.md: the one command, and what a title bar of our own needs.
#[test]
fn the_web_side_may_do_exactly_what_is_written_here() {
    let files = std::fs::read_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../src-tauri/capabilities"
    ));
    assert_eq!(files.unwrap().count(), 1);
    let capability = read_json("src-tauri/capabilities/main.json");
    assert_eq!(capability["windows"], json!(["main"]));
    assert_eq!(capability["remote"], Value::Null);
    let permissions = json!([
        "allow-api",
        "core:window:allow-start-dragging",
        "core:window:allow-internal-toggle-maximize",
        "core:window:allow-minimize",
        "core:window:allow-toggle-maximize",
        "core:window:allow-close",
    ]);
    assert_eq!(capability["permissions"], permissions);

    let app = &read_json("src-tauri/tauri.conf.json")["app"];
    assert_eq!(app["security"]["capabilities"], json!(["main"]));
    assert_eq!(app["windows"][0]["decorations"], false);
    assert_eq!(app["withGlobalTauri"], Value::Null);
}

fn keep_files_short(path: &str, text: &str) -> Vec<String> {
    let lines = text.lines().count();
    report(
        path,
        lines > LONGEST_FILE_LINES,
        format!("has {lines} lines, more than {LONGEST_FILE_LINES}"),
    )
}

fn keep_windows_in_src_tauri(path: &str, text: &str) -> Vec<String> {
    if !path.starts_with("crates/") {
        return Vec::new();
    }
    refuse_words(path, text, &["tauri", "windows", "winapi"])
}

fn keep_rules_pure(path: &str, text: &str) -> Vec<String> {
    if path == "crates/rules/Cargo.toml" {
        let is_allowed = |name: &String| CRATES_FOR_RULES.contains(&name.as_str());
        let others = list_dependencies(text)
            .into_iter()
            .filter(|name| !is_allowed(name));
        return others
            .map(|name| format!("{path}: lists the crate {name}"))
            .collect();
    }
    if !path.starts_with("crates/rules/src/") {
        return Vec::new();
    }
    let used = list_std_modules(text);
    let forbidden = ["fs", "net", "env", "time"]
        .into_iter()
        .filter(|name| used.iter().any(|word| word == name));
    forbidden
        .map(|name| format!("{path}: names std::{name}"))
        .collect()
}

fn keep_words_where_listed(path: &str, text: &str) -> Vec<String> {
    let is_program = path.starts_with("crates/") || path.starts_with("src-tauri/");
    if !is_program || !path.ends_with(".rs") {
        return Vec::new();
    }
    let refused = KEPT_WORDS
        .iter()
        .filter(|(_, places)| !places.iter().any(|place| path.starts_with(place)));
    refused
        .flat_map(|(words, _)| refuse_words(path, text, words))
        .collect()
}

fn call_routes_only_through_call_api(path: &str, text: &str) -> Vec<String> {
    if !path.starts_with("src/web/") || path == "src/web/core/call-api.ts" {
        return Vec::new();
    }
    refuse_words(path, text, &["invoke", "fetch", "localStorage"])
}

/// `panic = "abort"` would end the app with the first panic in a request or a job.
fn let_panics_unwind(path: &str, text: &str) -> Vec<String> {
    let sets_panic = |line: &str| line.replace([' ', '"', '\''], "").contains("panic=");
    let is_setting = path.ends_with(".toml") && list_code_lines(text).any(sets_panic);
    report(path, is_setting, "sets `panic`".to_owned())
}

fn report(path: &str, is_wrong: bool, problem: String) -> Vec<String> {
    is_wrong
        .then(|| format!("{path}: {problem}"))
        .into_iter()
        .collect()
}

fn refuse_words(path: &str, text: &str, words: &[&str]) -> Vec<String> {
    let found = words
        .iter()
        .filter(|word| list_code_lines(text).any(|line| list_words(line).any(|w| w == **word)));
    found.map(|word| format!("{path}: names {word}")).collect()
}

/// Lines that are only a comment may name anything.
fn list_code_lines(text: &str) -> impl Iterator<Item = &str> {
    let starts = ["//", "/*", "* ", "# "];
    text.lines().filter(move |line| {
        !starts
            .iter()
            .any(|start| line.trim_start().starts_with(start))
    })
}

fn list_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|sign: char| !sign.is_alphanumeric() && sign != '_')
}

/// Every word that stands behind `std::`, also in a group: `use std::{fmt, fs::File}`.
fn list_std_modules(text: &str) -> Vec<String> {
    let code = list_code_lines(text)
        .collect::<String>()
        .replace(char::is_whitespace, "");
    let mut words = Vec::new();
    for rest in code.split("std::").skip(1) {
        if rest.starts_with('{') {
            let group = &rest[..find_group_end(rest)];
            words.extend(list_words(group).map(str::to_owned));
        } else {
            words.extend(list_words(rest).next().map(str::to_owned));
        }
    }
    words
}

fn find_group_end(text: &str) -> usize {
    let mut depth = 0;
    for (index, sign) in text.char_indices() {
        match sign {
            '{' => depth += 1,
            '}' if depth == 1 => return index,
            '}' => depth -= 1,
            _ => {}
        }
    }
    text.len()
}

/// The real names of the crates, for `[dependencies]`, `[dev-dependencies]`, `[dependencies.name]` and the like.
fn list_dependencies(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut is_list = false;
    for line in list_code_lines(text).map(str::trim) {
        if let Some(section) = line.strip_prefix('[') {
            let section = section.trim_end_matches(']');
            is_list = section.ends_with("dependencies");
            names.extend(
                section
                    .split_once("dependencies.")
                    .map(|(_, name)| name.to_owned()),
            );
        } else if is_list && let Some((name, value)) = line.split_once('=') {
            // `name = { package = "real-name" }` gives a crate another name.
            let real = value
                .split_once("package = \"")
                .and_then(|(_, rest)| rest.split('"').next());
            let name = name.trim().split('.').next().unwrap_or(name);
            names.push(real.unwrap_or(name).to_owned());
        }
    }
    names
}

fn read_files() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the repo is one folder up");
    let mut files = vec![(
        "Cargo.toml".to_owned(),
        std::fs::read_to_string(root.join("Cargo.toml")).unwrap(),
    )];
    for folder in FOLDERS {
        read_folder(root, folder, &mut files);
    }
    files
}

fn read_folder(root: &Path, folder: &str, files: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(root.join(folder)).unwrap() {
        let entry = entry.unwrap();
        let path = format!("{folder}/{}", entry.file_name().to_str().unwrap());
        if entry.file_type().unwrap().is_dir() {
            if !GENERATED.contains(&path.as_str()) {
                read_folder(root, &path, files);
            }
        } else if path
            .rsplit('.')
            .next()
            .is_some_and(|ending| ENDINGS.contains(&ending))
        {
            files.push((path, std::fs::read_to_string(entry.path()).unwrap()));
        }
    }
}

mod broken_examples {
    use super::*;

    #[track_caller]
    fn assert_refused(rule: Rule, path: &str, text: &str) {
        assert_eq!(rule(path, text).len(), 1, "{path}: {text}");
    }

    #[track_caller]
    fn assert_fine(rule: Rule, path: &str, text: &str) {
        assert_eq!(rule(path, text), Vec::<String>::new(), "{path}: {text}");
    }

    #[test]
    fn a_file_over_500_lines() {
        assert_refused(keep_files_short, "src/web/a.tsx", &"line\n".repeat(501));
        assert_fine(keep_files_short, "src/web/a.tsx", &"line\n".repeat(500));
    }

    #[test]
    fn windows_code_outside_src_tauri() {
        let rule = keep_windows_in_src_tauri;
        assert_refused(rule, "crates/engine/src/a.rs", "use tauri::App;");
        assert_refused(rule, "crates/engine/src/a.rs", "#[cfg(windows)]");
        assert_refused(rule, "crates/engine/Cargo.toml", "windows = \"0.62\"");
        assert_refused(
            rule,
            "crates/rules/src/a.rs",
            "winapi::um::winuser::MessageBoxW()",
        );
        assert_fine(
            rule,
            "crates/engine/src/a.rs",
            "// not for tauri\nlet window = 1;",
        );
        assert_fine(rule, "src-tauri/src/a.rs", "use tauri::App;");
    }

    #[test]
    fn rules_with_a_crate_that_is_not_on_the_list() {
        let refuse = |text| assert_refused(keep_rules_pure, "crates/rules/Cargo.toml", text);
        refuse("[dependencies]\nserde = \"1\"\nrand = \"0.9\"");
        refuse("[dependencies]\nrand.workspace = true");
        refuse("[dev-dependencies]\nrand = \"0.9\"");
        refuse("[dependencies.rand]\nversion = \"0.9\"");
        refuse("[target.'cfg(unix)'.dependencies]\nrand = \"0.9\"");
        refuse("[dependencies]\nserde = { package = \"rand\", version = \"0.9\" }");
        let allowed =
            "[package]\nname = \"rules\"\n[dependencies]\n# why\njiff = \"0.2\"\nts-rs = \"12\"";
        assert_fine(keep_rules_pure, "crates/rules/Cargo.toml", allowed);
    }

    #[test]
    fn rules_that_read_files_network_environment_or_clock() {
        let refuse = |text| assert_refused(keep_rules_pure, "crates/rules/src/a.rs", text);
        refuse("use std::fs;");
        refuse("std::net::TcpStream::connect(address)");
        refuse("let home = ::std::env::var(\"HOME\");");
        refuse("use std::time::SystemTime;");
        refuse("use std::{\n    fmt,\n    fs::File,\n};");
        refuse("use std::{collections::{BTreeMap, BTreeSet}, env};");
        let allowed = "use std::fmt;\nuse std::{cmp::Ordering, str};\nlet time = fs + env;";
        assert_fine(keep_rules_pure, "crates/rules/src/a.rs", allowed);
        assert_fine(keep_rules_pure, "crates/engine/src/a.rs", "use std::fs;");
    }

    #[test]
    fn a_word_outside_its_files() {
        let canvas = "crates/engine/src/canvas/a.rs";
        let app = "crates/engine/src/app.rs";
        let window = "src-tauri/src/a.rs";
        let refuse = |path, text| assert_refused(keep_words_where_listed, path, text);
        refuse(canvas, "use rusqlite::Connection;");
        refuse(app, "serde_rusqlite::from_rows(rows)");
        refuse(window, "rusqlite::Connection::open(file)");
        refuse(canvas, "send(token.reveal())");
        refuse(window, "list.map(Secret::reveal)");
        refuse(canvas, "reqwest::get(address)");
        refuse("crates/engine/src/core/a.rs", "use reqwest::Client;");
        refuse(app, "login: Arc<dyn CanvasLogin>");
        refuse("crates/engine/src/core/a.rs", "TokenLogin::new(token)");

        let allow = |path, text| assert_fine(keep_words_where_listed, path, text);
        allow("crates/engine/src/core/a.rs", "use rusqlite::Connection;");
        allow("crates/engine/src/backup/a.rs", "use rusqlite::Connection;");
        allow(canvas, "TokenLogin::new(token) as Arc<dyn CanvasLogin>");
        for (words, places) in KEPT_WORDS {
            allow(places[0], words[0]);
        }
    }

    #[test]
    fn a_screen_that_goes_around_call_api() {
        let rule = call_routes_only_through_call_api;
        assert_refused(
            rule,
            "src/web/settings/a.tsx",
            "await fetch(\"/api/settings\");",
        );
        assert_refused(
            rule,
            "src/web/a.ts",
            "import { invoke } from \"@tauri-apps/api/core\";",
        );
        assert_refused(rule, "src/web/a.ts", "window.localStorage.clear();");
        assert_fine(
            rule,
            "src/web/core/call-api.ts",
            "return fetch(path, init);",
        );
        assert_fine(
            rule,
            "src/web/a.ts",
            "/** Like `fetch`. */\nawait callApi(\"/api/settings\");",
        );
    }

    #[test]
    fn a_build_that_ends_at_the_first_panic() {
        assert_refused(
            let_panics_unwind,
            "Cargo.toml",
            "[profile.release]\npanic = \"abort\"",
        );
        assert_refused(
            let_panics_unwind,
            "Cargo.toml",
            "profile.release = { panic=\"abort\" }",
        );
        assert_refused(
            let_panics_unwind,
            ".cargo/config.toml",
            "[profile.dev]\n\"panic\" = \"abort\"",
        );
        assert_fine(
            let_panics_unwind,
            "Cargo.toml",
            "features = [\"catch-panic\"]",
        );
    }
}
