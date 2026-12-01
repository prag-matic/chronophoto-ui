//! Cross-platform `ci` and `install-hooks` subcommands for `xtask`.

use std::fs;
use std::path::Path;
use std::process::Command;

const CATEGORIES: &[&str] = &[
    "actions",
    "indicators",
    "layout",
    "navigation",
    "overlays",
    "forms",
    "menus",
    "data",
    "feedback",
];

fn run_cargo(args: &[&str], extra_env: Option<(&str, &str)>) -> Result<(), String> {
    eprintln!(">> cargo {}", args.join(" "));
    let mut cmd = Command::new("cargo");
    cmd.args(args);
    if let Some((k, v)) = extra_env {
        cmd.env(k, v);
    }
    let status = cmd
        .status()
        .map_err(|e| format!("failed to spawn cargo {}: {e}", args.join(" ")))?;
    if !status.success() {
        return Err(format!("cargo {} failed with {status}", args.join(" ")));
    }
    Ok(())
}

pub(crate) fn cmd_ci() -> Result<(), String> {
    run_cargo(&["fmt", "--all", "--", "--check"], None)?;
    crate::cmd_check_size(&[])?;

    run_cargo(&["check", "--no-default-features"], None)?;
    for cat in CATEGORIES {
        let feat = format!("components-{cat}");
        run_cargo(
            &["check", "--no-default-features", "--features", &feat],
            None,
        )?;
    }
    for feat in ["full", "test-support", "inspector"] {
        run_cargo(&["check", "--features", feat], None)?;
    }

    run_cargo(&["test", "--no-default-features", "--lib"], None)?;
    run_cargo(&["test", "--features", "test-support", "--lib"], None)?;
    run_cargo(&["test", "--examples", "--features", "inspector"], None)?;
    run_cargo(&["clippy", "--all-targets", "--", "-D", "warnings"], None)?;
    run_cargo(&["doc", "--no-deps"], Some(("RUSTDOCFLAGS", "-D warnings")))?;
    Ok(())
}

pub(crate) fn cmd_install_hooks() -> Result<(), String> {
    let hooks_dir = Path::new(".git").join("hooks");
    if !hooks_dir.is_dir() {
        return Err(".git/hooks directory not found".to_string());
    }
    let pre_commit = hooks_dir.join("pre-commit");
    let script = "#!/bin/sh\ncargo fmt --all -- --check && cargo xtask check-size\n";
    fs::write(&pre_commit, script).map_err(|e| format!("failed to write pre-commit hook: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&pre_commit)
            .map_err(|e| e.to_string())?
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&pre_commit, perms).map_err(|e| e.to_string())?;
    }
    eprintln!("installed {}", pre_commit.display());
    Ok(())
}
