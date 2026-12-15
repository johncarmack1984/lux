//! Repository rules, checked. Every test names the rule in its failure message
//! and says what to do instead, so a red run is its own instructions.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use regex::Regex;
use toml::{Table, Value};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn toml_file(rel: &str) -> Table {
    read(rel)
        .parse::<Table>()
        .unwrap_or_else(|e| panic!("parse {rel}: {e}"))
}

fn json_file(rel: &str) -> serde_json::Value {
    serde_json::from_str(&read(rel)).unwrap_or_else(|e| panic!("parse {rel}: {e}"))
}

/// Directories no first-party scan descends into: build output, installed
/// packages, generated platform projects, and VCS metadata.
const SKIP_DIRS: &[&str] = &["target", "node_modules", "gen", "dist", ".git", ".turbo"];

/// Every file under `roots` (relative to the repository root) whose extension
/// is in `exts`, as repository-relative paths with `/` separators.
fn files(roots: &[&str], exts: &[&str]) -> Vec<String> {
    let base = root();
    let mut out = Vec::new();
    let mut queue: VecDeque<PathBuf> = roots.iter().map(|r| base.join(r)).collect();
    while let Some(dir) = queue.pop_front() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if !SKIP_DIRS.contains(&name.as_str()) {
                    queue.push_back(path);
                }
            } else if exts
                .iter()
                .any(|ext| path.extension().is_some_and(|e| e == *ext))
            {
                let rel = path
                    .strip_prefix(&base)
                    .expect("under the root")
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push(rel);
            }
        }
    }
    out.sort();
    out
}

/// Sites that cannot be fixed in code: (file, attribute line, why it stays).
/// Adding one takes the maintainer's sign-off.
const SUPPRESSIONS_KEPT: &[(&str, &str, &str)] = &[(
    "crates/lux-apple-id/src/lib.rs",
    "#[allow(deprecated)]",
    "ASWebAuthenticationSession's scheme-based initializer; its replacement needs macOS 14.4",
)];

/// The attribute on `line` turns a lint off: `#[allow(..)]`, `#[expect(..)]`,
/// their inner `#![..]` forms, or either inside `cfg_attr`.
fn suppresses_a_lint(line: &str) -> bool {
    let trimmed = line.trim_start();
    let body = if let Some(rest) = trimmed.strip_prefix("#![") {
        rest
    } else if let Some(rest) = trimmed.strip_prefix("#[") {
        rest
    } else {
        return false;
    };
    let body: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    body.starts_with("allow(")
        || body.starts_with("expect(")
        || (body.starts_with("cfg_attr(")
            && (body.contains(",allow(") || body.contains(",expect(")))
}

#[test]
fn first_party_code_turns_no_lint_off() {
    let mut found = Vec::new();
    for rel in files(&["apps", "crates", "services"], &["rs"]) {
        for (n, line) in read(&rel).lines().enumerate() {
            if !suppresses_a_lint(line) {
                continue;
            }
            let attr = line.trim();
            let kept = SUPPRESSIONS_KEPT
                .iter()
                .any(|(file, kept_attr, _)| *file == rel && *kept_attr == attr);
            if !kept {
                found.push(format!("  {rel}:{}: {attr}", n + 1));
            }
        }
    }
    assert!(
        found.is_empty(),
        "lint-suppression attributes turn a lint off:\n{}\n\nFix the code the lint flags instead: \
         refactor it, delete the dead code, return a Result, group the arguments into a struct. \
         A site that truly cannot be fixed needs the maintainer's sign-off and an entry in \
         SUPPRESSIONS_KEPT in crates/repo-policy/tests/policy.rs.",
        found.join("\n")
    );
}

/// A lint table's level for each lint, whether written `"warn"` or
/// `{ level = "warn", priority = -1 }`.
fn levels(table: &Table) -> HashMap<String, String> {
    table
        .iter()
        .map(|(lint, v)| {
            let level = match v {
                Value::String(s) => s.clone(),
                Value::Table(t) => t
                    .get("level")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                other => other.to_string(),
            };
            (lint.clone(), level)
        })
        .collect()
}

fn subtable<'a>(table: &'a Table, path: &[&str]) -> Option<&'a Table> {
    let mut cur = table;
    for key in path {
        cur = cur.get(*key)?.as_table()?;
    }
    Some(cur)
}

/// The one crate that keeps its own lint tables, and the single entry it may
/// relax: the objc2 Sign in with Apple FFI needs `unsafe`.
const OWN_LINTS: (&str, &str, &str) = ("crates/lux-apple-id", "unsafe_code", "allow");

#[test]
fn every_crate_follows_the_workspace_lints() {
    let workspace = toml_file("Cargo.toml");
    let ws_rust =
        subtable(&workspace, &["workspace", "lints", "rust"]).expect("[workspace.lints.rust]");
    let ws_clippy =
        subtable(&workspace, &["workspace", "lints", "clippy"]).expect("[workspace.lints.clippy]");

    let mut problems = Vec::new();
    for (lint, level) in levels(ws_rust).into_iter().chain(levels(ws_clippy)) {
        if level == "allow" {
            problems.push(format!(
                "  [workspace.lints] sets {lint} = \"allow\", which turns it off"
            ));
        }
    }

    let members = workspace["workspace"]["members"]
        .as_array()
        .expect("workspace.members")
        .iter()
        .filter_map(Value::as_str);
    for member in members {
        let manifest = toml_file(&format!("{member}/Cargo.toml"));
        let lints = manifest.get("lints").and_then(Value::as_table);
        if member == OWN_LINTS.0 {
            let rust = lints
                .and_then(|l| subtable(l, &["rust"]))
                .map(levels)
                .unwrap_or_default();
            let clippy = lints
                .and_then(|l| subtable(l, &["clippy"]))
                .map(levels)
                .unwrap_or_default();
            let mut want_rust = levels(ws_rust);
            want_rust.insert(OWN_LINTS.1.to_owned(), OWN_LINTS.2.to_owned());
            if rust != want_rust {
                problems.push(format!(
                    "  {member}: [lints.rust] must be [workspace.lints.rust] with only {} = \"{}\"",
                    OWN_LINTS.1, OWN_LINTS.2
                ));
            }
            if clippy != levels(ws_clippy) {
                problems.push(format!(
                    "  {member}: [lints.clippy] must match [workspace.lints.clippy] entry for entry"
                ));
            }
        } else {
            let inherits = lints.is_some_and(|l| {
                l.len() == 1 && l.get("workspace").and_then(Value::as_bool) == Some(true)
            });
            if !inherits {
                problems.push(format!(
                    "  {member}: needs exactly `[lints] workspace = true`"
                ));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "every crate runs the workspace's lint policy:\n{}\n\nA lint is fixed in code, never \
         dropped, lowered to allow, or left out of a crate's table.",
        problems.join("\n")
    );
}

#[test]
fn release_profile_stays_the_smallest_binary_profile() {
    let workspace = toml_file("Cargo.toml");
    let release = subtable(&workspace, &["profile", "release"]).expect("[profile.release]");
    let want: [(&str, Value); 5] = [
        ("panic", Value::String("abort".into())),
        ("codegen-units", Value::Integer(1)),
        ("lto", Value::Boolean(true)),
        ("opt-level", Value::String("s".into())),
        ("strip", Value::Boolean(true)),
    ];
    let wrong: Vec<String> = want
        .iter()
        .filter(|(key, value)| release.get(*key) != Some(value))
        .map(|(key, value)| format!("  {key} = {value} (found {:?})", release.get(*key)))
        .collect();
    assert!(
        wrong.is_empty(),
        "[profile.release] is Tauri's smallest-binary profile (fat LTO, opt-level \"s\", one \
         codegen unit, panic = \"abort\", strip), and the Lambdas build with it too. Release \
         build time comes down through caching, not by weakening this profile. It differs in:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn desktop_release_build_keeps_its_switches() {
    let manifest = toml_file("apps/desktop/src-tauri/Cargo.toml");
    let prod = subtable(&manifest, &["features"]).and_then(|f| f.get("prod"));
    assert_eq!(
        prod,
        Some(&Value::Array(vec![Value::String(
            "tauri/custom-protocol".into()
        )])),
        "the desktop's `prod` feature must stay [\"tauri/custom-protocol\"]: without it a \
         release build looks for the dev server instead of serving the bundled frontend"
    );

    let main = read("apps/desktop/src-tauri/src/main.rs");
    assert!(
        main.contains(r#"#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]"#),
        "apps/desktop/src-tauri/src/main.rs must keep \
         #![cfg_attr(not(debug_assertions), windows_subsystem = \"windows\")]: without it a \
         Windows release build opens a console window beside the app"
    );

    let conf = json_file("apps/desktop/src-tauri/tauri.conf.json");
    assert_eq!(
        conf["app"]["security"]["pattern"]["use"], "isolation",
        "tauri.conf.json must keep the isolation pattern (app.security.pattern.use = \
         \"isolation\", served from dist-isolation/): every IPC message passes the isolation \
         iframe before it reaches the core"
    );
}

/// The text of the `<string>` after `<key>{key}</key>` in a plist.
fn plist_string(plist: &str, key: &str) -> Option<String> {
    let after_key = plist.split_once(&format!("<key>{key}</key>"))?.1;
    let after_open = after_key.split_once("<string>")?.1;
    Some(after_open.split_once("</string>")?.0.trim().to_owned())
}

#[test]
fn version_stamps_match_the_release_manifest() {
    let manifest = json_file(".release-please-manifest.json");
    let want = manifest["."].as_str().expect("manifest version").to_owned();

    let lock = toml_file("Cargo.lock");
    let lock_version = lock["package"]
        .as_array()
        .expect("lock packages")
        .iter()
        .find(|p| p.get("name").and_then(Value::as_str) == Some("lux"))
        .and_then(|p| p.get("version"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let plist = read("apps/desktop/src-tauri/gen/apple/lux_iOS/Info.plist");
    let desktop_toml = toml_file("apps/desktop/src-tauri/Cargo.toml");

    let stamps = [
        (
            "apps/desktop/package.json",
            json_file("apps/desktop/package.json")["version"]
                .as_str()
                .map(str::to_owned),
        ),
        (
            "apps/desktop/src-tauri/tauri.conf.json",
            json_file("apps/desktop/src-tauri/tauri.conf.json")["version"]
                .as_str()
                .map(str::to_owned),
        ),
        (
            "apps/desktop/src-tauri/Cargo.toml",
            desktop_toml["package"]["version"]
                .as_str()
                .map(str::to_owned),
        ),
        ("Cargo.lock (lux)", lock_version),
        (
            "Info.plist CFBundleShortVersionString",
            plist_string(&plist, "CFBundleShortVersionString"),
        ),
        (
            "Info.plist CFBundleVersion",
            plist_string(&plist, "CFBundleVersion"),
        ),
    ];
    let off: Vec<String> = stamps
        .iter()
        .filter(|(_, got)| got.as_deref() != Some(want.as_str()))
        .map(|(file, got)| format!("  {file}: {got:?}"))
        .collect();
    assert!(
        off.is_empty(),
        "every version stamp must equal .release-please-manifest.json ({want}):\n{}\n\n\
         release-please writes all of them in the release PR; never bump one by hand. The next \
         version follows from Conventional Commit messages.",
        off.join("\n")
    );
}

fn git_ls_files() -> Vec<String> {
    let out = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root())
        .output()
        .expect("git ls-files runs");
    assert!(out.status.success(), "git ls-files failed");
    String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

#[test]
fn no_secrets_or_env_files_are_tracked() {
    const SECRET_EXTS: &[&str] = &[
        "p12",
        "p8",
        "pem",
        "key",
        "mobileprovision",
        "provisionprofile",
    ];
    let bad: Vec<String> = git_ls_files()
        .into_iter()
        .filter(|path| {
            let name = path.rsplit('/').next().unwrap_or(path);
            let ext = name.rsplit_once('.').map(|(_, e)| e).unwrap_or_default();
            name == ".env"
                || name.starts_with(".env.")
                || name.ends_with(".env")
                || name == "endpoints.local.json"
                || SECRET_EXTS.contains(&ext)
        })
        .collect();
    assert!(
        bad.is_empty(),
        "tracked files that look like secrets or env files:\n  {}\n\nSigning material and keys \
         live in AWS Secrets Manager (CI reads them over OIDC). Configuration is data: \
         endpoints.prod.json (generated) and the gitignored endpoints.local.json — there are no \
         env files.",
        bad.join("\n  ")
    );
}

#[test]
fn no_environment_values_are_hardcoded_in_source() {
    let patterns = [
        (
            "Lambda function URL",
            r"[a-z0-9]{32}\.lambda-url\.[a-z0-9-]+\.on\.aws",
        ),
        (
            "IoT Core endpoint",
            r"[a-z0-9]+-ats\.iot\.[a-z0-9-]+\.amazonaws\.com",
        ),
        (
            "API Gateway host",
            r"[a-z0-9]{10}\.execute-api\.[a-z0-9-]+\.amazonaws\.com",
        ),
        ("CloudFront host", r"\b[a-z0-9]{13,14}\.cloudfront\.net"),
        (
            "Cognito user pool id",
            r"\b[a-z]{2}-[a-z]+-[0-9]_[A-Za-z0-9]{9}\b",
        ),
    ]
    .map(|(what, re)| (what, Regex::new(re).expect("pattern compiles")));
    let generated = [
        "apps/desktop/src/bindings.ts",
        "apps/desktop/src/routeTree.gen.ts",
    ];

    let mut found = Vec::new();
    let sources = files(
        &["apps", "crates", "services", "packages", "scripts"],
        &["rs", "ts", "tsx", "js", "mjs"],
    );
    for rel in sources.iter().filter(|f| !generated.contains(&f.as_str())) {
        for (n, line) in read(rel).lines().enumerate() {
            for (what, re) in &patterns {
                if let Some(m) = re.find(line) {
                    found.push(format!("  {rel}:{}: {what} {}", n + 1, m.as_str()));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "environment values written into source:\n{}\n\nEnvironment values flow from Terraform \
         outputs through scripts/gen-endpoints into apps/desktop/src-tauri/endpoints.prod.json, \
         embedded at build time and drift-checked in CI; machine-local overrides go in the \
         gitignored endpoints.local.json. Read the value from there instead.",
        found.join("\n")
    );
}

/// Package names in Cargo.lock reachable from `start` through the lock's
/// dependency lists (every kind and platform, so a superset of what links).
fn reachable_in_lock(lock: &Table, start: &str) -> BTreeSet<String> {
    let mut deps: HashMap<String, Vec<String>> = HashMap::new();
    for pkg in lock["package"].as_array().expect("lock packages") {
        let name = pkg["name"].as_str().expect("package name").to_owned();
        let list = pkg
            .get("dependencies")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter_map(|d| d.split_whitespace().next())
            .map(str::to_owned);
        deps.entry(name).or_default().extend(list);
    }
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::from([start.to_owned()]);
    while let Some(name) = queue.pop_front() {
        for dep in deps.get(&name).into_iter().flatten() {
            if seen.insert(dep.clone()) {
                queue.push_back(dep.clone());
            }
        }
    }
    seen
}

#[test]
fn the_desktop_never_links_the_token_verifier() {
    let lock = toml_file("Cargo.lock");
    let desktop = reachable_in_lock(&lock, "lux");
    assert!(
        !desktop.contains("lux-auth"),
        "the desktop crate (lux) depends on lux-auth, directly or through another crate. \
         lux-auth verifies Cognito JWTs for the Lambdas; the desktop only reads its own token's \
         payload for topic addressing, and verification stays server-side."
    );
}

#[test]
fn no_crate_loads_env_files() {
    let lock = toml_file("Cargo.lock");
    let names: Vec<&str> = lock["package"]
        .as_array()
        .expect("lock packages")
        .iter()
        .filter_map(|p| p.get("name").and_then(Value::as_str))
        .filter(|n| matches!(*n, "dotenvy" | "dotenv"))
        .collect();
    assert!(
        names.is_empty(),
        "Cargo.lock carries {names:?}. Configuration is data: endpoints.prod.json (generated from \
         Terraform) and the gitignored endpoints.local.json, never env files."
    );
}

#[test]
fn suppression_detector_sees_every_form() {
    for line in [
        "#[allow(dead_code)]",
        "    #[allow(clippy::too_many_arguments)] // reason",
        "#![allow(unused)]",
        "#[expect(clippy::panic)]",
        "#[ allow ( dead_code ) ]",
        "#[cfg_attr(test, allow(dead_code))]",
        "#[cfg_attr(not(test), expect(unused))]",
    ] {
        assert!(suppresses_a_lint(line), "missed: {line}");
    }
    for line in [
        "#[derive(Debug)]",
        "#[cfg(test)]",
        "/// never an `#[allow]`",
        "let allow = true;",
        "#[serde(default)]",
    ] {
        assert!(!suppresses_a_lint(line), "false positive: {line}");
    }
}
