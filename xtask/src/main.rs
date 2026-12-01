//! Developer task runner for `chronophoto-ui`.
//!
//! Usage:
//! - `cargo xtask new-element <category> <PascalName> [--specimen]`
//! - `cargo xtask check-size [--max-lines 300]`
//! - `cargo xtask ci`
//! - `cargo xtask install-hooks`

mod ci;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const DEFAULT_MAX_LINES: usize = 300;
const ALLOWLISTED_FILES: &[(&str, usize)] = &[("src/platform/win32.rs", 500)];

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("new-element") => match cmd_new_element(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        Some("check-size") => match cmd_check_size(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        Some("ci") => match ci::cmd_ci() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        Some("install-hooks") => match ci::cmd_install_hooks() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        _ => {
            print_usage();
            ExitCode::FAILURE
        }
    }
}

fn print_usage() {
    eprintln!(
        "chronophoto-ui xtask\n\n\
         COMMANDS:\n  \
           new-element <category> <PascalName> [--specimen]\n    \
             Scaffold a RenderOnce component file and register it in components/<category>/mod.rs.\n  \
           check-size [--max-lines <N>]\n    \
             Verify all .rs files under src/ and examples/ stay within the line budget (default {DEFAULT_MAX_LINES}).\n  \
           ci\n    \
             Run fmt, check-size, 9-feature matrix, tests, clippy, and rustdoc.\n  \
           install-hooks\n    \
             Install .git/hooks/pre-commit running fmt --check and check-size."
    );
}

fn to_snake_case(pascal: &str) -> String {
    let mut out = String::with_capacity(pascal.len() + 4);
    for (idx, ch) in pascal.chars().enumerate() {
        if ch.is_uppercase() {
            if idx > 0 {
                out.push('_');
            }
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn cmd_new_element(args: &[String]) -> Result<(), String> {
    if args.len() < 2 {
        return Err("expected: new-element <category> <PascalName> [--specimen]".to_string());
    }
    let category = &args[0];
    let pascal_name = &args[1];
    let create_specimen = args[2..].iter().any(|a| a == "--specimen");

    if !category
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        || category.is_empty()
    {
        return Err(format!(
            "category '{category}' must be non-empty snake_case"
        ));
    }
    if !pascal_name
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_uppercase())
        || !pascal_name.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return Err(format!(
            "element name '{pascal_name}' must be alphanumeric PascalCase"
        ));
    }

    let snake_name = to_snake_case(pascal_name);
    let cat_dir = PathBuf::from("src").join("components").join(category);
    let element_path = cat_dir.join(format!("{snake_name}.rs"));
    if element_path.exists() {
        return Err(format!("{} already exists", element_path.display()));
    }

    let is_new_category = !cat_dir.exists();
    fs::create_dir_all(&cat_dir)
        .map_err(|e| format!("failed to create {}: {e}", cat_dir.display()))?;

    let element_src = format!(
        "//! {pascal_name} UI element.\n\n\
         use crate::prelude::*;\n\n\
         /// TODO: Describe [`{pascal_name}`].\n\
         #[derive(IntoElement)]\n\
         pub struct {pascal_name} {{\n    \
             id: ElementId,\n    \
             tone: GridTone,\n\
         }}\n\n\
         impl {pascal_name} {{\n    \
             /// Creates a new [`{pascal_name}`] with the given element `id`.\n    \
             pub fn new(id: impl Into<ElementId>) -> Self {{\n        \
                 Self {{\n            \
                     id: id.into(),\n            \
                     tone: GridTone::Surface,\n        \
                 }}\n    \
             }}\n\n    \
             /// Sets the surface polarity tone.\n    \
             pub fn tone(mut self, tone: GridTone) -> Self {{\n        \
                 self.tone = tone;\n        \
                 self\n    \
             }}\n\
         }}\n\n\
         impl RenderOnce for {pascal_name} {{\n    \
             fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {{\n        \
                 let chrono = cx.chrono();\n        \
                 let palette = &chrono.palette;\n        \
                 let border_col = self.tone.border_color(palette);\n\n        \
                 div()\n            \
                     .id(self.id)\n            \
                     .border_1()\n            \
                     .border_color(border_col)\n            \
                     .bg(self.tone.rest_bg(palette))\n            \
                     .rounded(chrono.tokens.radii.control)\n            \
                     .p(chrono.tokens.spacing.sm)\n    \
             }}\n\
         }}\n"
    );

    fs::write(&element_path, element_src)
        .map_err(|e| format!("failed to write {}: {e}", element_path.display()))?;
    println!("created {}", element_path.display());

    let mod_path = cat_dir.join("mod.rs");
    if is_new_category || !mod_path.exists() {
        let mod_src = format!(
            "//! {category} UI elements.\n\n\
             pub mod {snake_name};\n\n\
             pub use {snake_name}::*;\n"
        );
        fs::write(&mod_path, mod_src)
            .map_err(|e| format!("failed to write {}: {e}", mod_path.display()))?;
        println!("created {}", mod_path.display());
        println!(
            "\nNext: register the new category feature in Cargo.toml and src/components/mod.rs:\n  \
             components-{category} = []\n  \
             #[cfg(feature = \"components-{category}\")] pub mod {category};"
        );
    } else {
        let existing = fs::read_to_string(&mod_path)
            .map_err(|e| format!("failed to read {}: {e}", mod_path.display()))?;
        let mod_line = format!("pub mod {snake_name};");
        let use_line = format!("pub use {snake_name}::*;");
        if !existing.contains(&mod_line) {
            let mut updated = existing;
            if !updated.ends_with('\n') {
                updated.push('\n');
            }
            updated.push_str(&format!("{mod_line}\n{use_line}\n"));
            fs::write(&mod_path, updated)
                .map_err(|e| format!("failed to update {}: {e}", mod_path.display()))?;
            println!("updated {}", mod_path.display());
        }
    }

    if create_specimen {
        let sec_path = PathBuf::from("examples")
            .join("gallery")
            .join("sections")
            .join(format!("{snake_name}.rs"));
        if sec_path.exists() {
            return Err(format!("{} already exists", sec_path.display()));
        }
        let sec_id = snake_name.replace('_', "-");
        let sec_title = snake_name.replace('_', " ").to_uppercase();
        let spec_src = format!(
            "//! {pascal_name} gallery specimen section.\n\n\
             use chronophoto_ui::components::{category}::{pascal_name};\n\
             use chronophoto_ui::components::layout::GridSectionHeader;\n\
             use chronophoto_ui::prelude::*;\n\
             use gpui_kit::Context;\n\n\
             use crate::GalleryApp;\n\
             use crate::specimen::{{SpecimenMeta, SpecimenSection}};\n\n\
             pub(crate) struct {pascal_name}Specimen;\n\n\
             impl SpecimenSection for {pascal_name}Specimen {{\n    \
                 fn meta(&self) -> SpecimenMeta {{\n        \
                     SpecimenMeta {{\n            \
                         id: \"{sec_id}\",\n            \
                         title: \"{sec_title}\",\n            \
                         icon: IconName::Box,\n            \
                         count: Some(1),\n        \
                     }}\n    \\
                 }}\n\n    \
                 fn render(&self, _app: &GalleryApp, cx: &mut Context<GalleryApp>) -> AnyElement {{\n        \
                     let palette = cx.chrono().palette;\n        \
                     div()\n            \
                         .border_1()\n            \
                         .border_color(palette.surface_border.hsla())\n            \
                         .flex()\n            \
                         .flex_col()\n            \
                         .child(GridSectionHeader::new(\"{sec_title}\").tone(GridTone::Surface))\n            \
                         .child(\n                \
                             div()\n                    \
                                 .p_3()\n                    \
                                 .child({pascal_name}::new(\"specimen-{sec_id}\")),\n            \
                         )\n            \
                         .into_any_element()\n    \
                 }}\n\
             }}\n"
        );
        fs::write(&sec_path, spec_src)
            .map_err(|e| format!("failed to write {}: {e}", sec_path.display()))?;
        println!("created {}", sec_path.display());
        println!(
            "\nNext: register in examples/gallery/sections/mod.rs:\n  \
             mod {snake_name};\n  \
             static {upper}: {snake_name}::{pascal_name}Specimen = {snake_name}::{pascal_name}Specimen;\n  \
             // and add &{upper} to SECTIONS",
            upper = snake_name.to_uppercase()
        );
    }

    Ok(())
}

fn cmd_check_size(args: &[String]) -> Result<(), String> {
    let mut max_lines = DEFAULT_MAX_LINES;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--max-lines" {
            let val = args
                .get(i + 1)
                .ok_or_else(|| "--max-lines requires a number".to_string())?;
            max_lines = val
                .parse::<usize>()
                .map_err(|_| format!("invalid --max-lines value '{val}'"))?;
            i += 2;
        } else {
            return Err(format!("unknown argument '{}'", args[i]));
        }
    }

    let mut files = Vec::new();
    collect_rs_files(Path::new("src"), &mut files)?;
    collect_rs_files(Path::new("examples"), &mut files)?;
    files.sort();

    let mut violations = Vec::new();
    for path in &files {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let line_count = content.lines().count();
        let rel = path.to_string_lossy().replace('\\', "/");
        let budget = ALLOWLISTED_FILES
            .iter()
            .find(|(allowed, _)| *allowed == rel)
            .map(|(_, limit)| *limit)
            .unwrap_or(max_lines);
        if line_count > budget {
            violations.push((rel, line_count, budget));
        }
    }

    println!(
        "checked {} Rust source files (default budget: {max_lines} lines)",
        files.len()
    );
    if violations.is_empty() {
        Ok(())
    } else {
        for (rel, count, budget) in &violations {
            eprintln!("  OVER BUDGET: {rel} has {count} lines (budget: {budget})");
        }
        Err(format!("{} file(s) exceeded line budget", violations.len()))
    }
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    let entries =
        fs::read_dir(dir).map_err(|e| format!("failed to read {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("dir entry error: {e}"))?;
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
    Ok(())
}
