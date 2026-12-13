//! This distribution has no in-app updater, so the upstream update helper's
//! flags (`--apply-update`, `--update-receipt`, `--update-error`) are not
//! options: the command line rejects them before any lock, directory, log
//! or setting is touched.

use std::path::Path;
use std::process::{Command, Output};

/// Runs the built executable with every per-user location inside `home`.
fn zapfast(home: &Path, arguments: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_zapfast"));
    command.args(arguments).env_remove("RUST_LOG");
    for variable in [
        "HOME",
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_STATE_HOME",
        "XDG_CACHE_HOME",
        "XDG_RUNTIME_DIR",
    ] {
        command.env(variable, home);
    }
    command.output().expect("the zapfast executable runs")
}

fn entries(directory: &Path) -> Vec<String> {
    std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn the_upstream_update_flags_are_rejected_before_anything_else() {
    for flag in ["--apply-update", "--update-receipt", "--update-error"] {
        let home = tempfile::tempdir().unwrap();
        let output = zapfast(home.path(), &[flag, "fixture"]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        // clap rejects an unknown flag with 2 and its usage text.
        assert_eq!(output.status.code(), Some(2), "{flag}: {stderr}");
        assert!(stderr.contains("unexpected argument"), "{flag}: {stderr}");
        assert_eq!(entries(home.path()), Vec::<String>::new(), "{flag}");
    }
}

#[test]
fn the_version_names_the_installed_command() {
    let home = tempfile::tempdir().unwrap();
    let output = zapfast(home.path(), &["--version"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    assert_eq!(
        stdout.trim(),
        format!("{} {}", zapfast::product::SLUG, env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(entries(home.path()), Vec::<String>::new());
}
