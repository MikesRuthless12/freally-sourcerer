//! `THIRD-PARTY-NOTICES.md`, written from what ships (Build 5, TASK-018).
//!
//! The Rust side is every crate the shipped programs link, read from
//! `cargo metadata` and walked from the programs a person installs (the app,
//! `freally-ui`; its indexer, `freally-indexd`; the `freally` command) along
//! normal dependencies only: a build script's or a test's crates are not in
//! what ships. Every platform's are listed, so the file is the same on each.
//! The JavaScript side is the window's production packages, as
//! `pnpm licenses list --prod` reports them. A crate's `NOTICE` file, which
//! Apache-2.0 asks to travel with it, is carried through whole.
//!
//! `--check` writes nothing and fails when the file no longer matches: a
//! dependency added, removed or moved without its credit (the CI gate).
//! Authors are named without their addresses.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::workspace_root;

/// Development packages whose code the build compiles into the window
/// (Svelte's runtime, Tailwind's base styles, Vite's preload helper).
const COMPILED_IN: &[&str] = &["svelte", "tailwindcss", "vite"];

/// One credited dependency.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Credit {
    name: String,
    version: String,
    licence: String,
    authors: String,
    home: String,
    /// `NOTICE` text, where the package carries one.
    notice: Option<String>,
}

pub fn run(check: bool) -> Result<()> {
    let root = workspace_root();
    let mut rust: BTreeSet<Credit> = BTreeSet::new();
    rust.extend(shipped_crates(
        &root.join("Cargo.toml"),
        &["freally-indexd", "freally-cli"],
    )?);
    rust.extend(shipped_crates(
        &root
            .join("apps")
            .join("freally-ui")
            .join("src-tauri")
            .join("Cargo.toml"),
        &["freally-ui"],
    )?);
    let js = shipped_js(&root.join("apps").join("freally-ui"))?;
    let text = render(&rust, &js);

    let path = root.join("THIRD-PARTY-NOTICES.md");
    if check {
        let on_disk = fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        if on_disk != text {
            bail!(
                "THIRD-PARTY-NOTICES.md does not credit what ships ({} crates, {} packages): \
                 run `cargo run -p xtask -- third-party-notices` and commit it",
                rust.len(),
                js.len()
            );
        }
        println!(
            "third-party notices OK: {} crates, {} packages credited",
            rust.len(),
            js.len()
        );
        return Ok(());
    }
    fs::write(&path, text).with_context(|| format!("write {}", path.display()))?;
    println!(
        "wrote {} ({} crates, {} packages)",
        path.display(),
        rust.len(),
        js.len()
    );
    Ok(())
}

/// The crates `programs` link: their normal dependencies, transitively,
/// leaving out this repository's own crates.
fn shipped_crates(manifest: &Path, programs: &[&str]) -> Result<Vec<Credit>> {
    let out = Command::new("cargo")
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--manifest-path",
        ])
        .arg(manifest)
        .output()
        .with_context(|| format!("cargo metadata for {}", manifest.display()))?;
    if !out.status.success() {
        bail!(
            "cargo metadata for {} failed: {}",
            manifest.display(),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let meta: Value = serde_json::from_slice(&out.stdout)?;
    let packages: HashMap<&str, &Value> = meta["packages"]
        .as_array()
        .context("no packages")?
        .iter()
        .filter_map(|p| Some((p["id"].as_str()?, p)))
        .collect();
    let edges: HashMap<&str, Vec<&str>> = meta["resolve"]["nodes"]
        .as_array()
        .context("no resolve graph")?
        .iter()
        .filter_map(|n| {
            let deps = n["deps"]
                .as_array()?
                .iter()
                .filter(|d| {
                    d["dep_kinds"]
                        .as_array()
                        .is_some_and(|kinds| kinds.iter().any(|k| k["kind"].is_null()))
                })
                .filter_map(|d| d["pkg"].as_str())
                .collect();
            Some((n["id"].as_str()?, deps))
        })
        .collect();

    let mut todo: Vec<&str> = packages
        .iter()
        .filter(|(_, p)| {
            programs.contains(&p["name"].as_str().unwrap_or("")) && p["source"].is_null()
        })
        .map(|(id, _)| *id)
        .collect();
    if todo.len() != programs.len() {
        bail!("{} does not hold all of {programs:?}", manifest.display());
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    while let Some(id) = todo.pop() {
        if !seen.insert(id) {
            continue;
        }
        todo.extend(edges.get(id).into_iter().flatten().copied());
    }

    Ok(seen
        .into_iter()
        .filter_map(|id| packages.get(id))
        // This repository's own crates have no source.
        .filter(|p| !p["source"].is_null())
        .map(|p| {
            let dir = p["manifest_path"].as_str().map(PathBuf::from);
            Credit {
                name: text(&p["name"]),
                version: text(&p["version"]),
                licence: or_unknown(&p["license"]),
                authors: authors(p["authors"].as_array().map(Vec::as_slice).unwrap_or(&[])),
                home: [&p["repository"], &p["homepage"]]
                    .into_iter()
                    .find_map(|v| v.as_str().map(str::to_string))
                    .unwrap_or_else(|| format!("https://crates.io/crates/{}", text(&p["name"]))),
                notice: dir.and_then(|m| m.parent().and_then(notice_in)),
            }
        })
        .collect())
}

/// The window's production packages, and the development packages the
/// build compiles into it, as pnpm reports them.
fn shipped_js(ui: &Path) -> Result<Vec<Credit>> {
    let mut credits = js_credits(ui, "pnpm licenses list --prod --json", |_| true)?;
    credits.extend(js_credits(ui, "pnpm licenses list --json", |name| {
        COMPILED_IN.contains(&name)
    })?);
    credits.sort();
    credits.dedup();
    Ok(credits)
}

fn js_credits(ui: &Path, list_command: &str, keep: impl Fn(&str) -> bool) -> Result<Vec<Credit>> {
    let mut command = if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/d", "/s", "/c", list_command]);
        c
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", list_command]);
        c
    };
    let out = command
        .current_dir(ui)
        .output()
        .with_context(|| list_command.to_string())?;
    if !out.status.success() {
        bail!(
            "{list_command} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let by_licence: BTreeMap<String, Vec<Value>> = serde_json::from_slice(&out.stdout)?;
    let mut credits = Vec::new();
    for (licence, list) in by_licence {
        for p in list
            .into_iter()
            .filter(|p| keep(p["name"].as_str().unwrap_or("")))
        {
            let versions = p["versions"].as_array().cloned().unwrap_or_default();
            let paths = p["paths"].as_array().cloned().unwrap_or_default();
            for (i, version) in versions.iter().enumerate() {
                credits.push(Credit {
                    name: text(&p["name"]),
                    version: text(version),
                    licence: licence.clone(),
                    authors: authors(std::slice::from_ref(&p["author"])),
                    home: p["homepage"]
                        .as_str()
                        .map(str::to_string)
                        .unwrap_or_else(|| {
                            format!("https://www.npmjs.com/package/{}", text(&p["name"]))
                        }),
                    notice: paths
                        .get(i)
                        .and_then(|d| d.as_str())
                        .and_then(|d| notice_in(Path::new(d))),
                });
            }
        }
    }
    Ok(credits)
}

fn notice_in(dir: &Path) -> Option<String> {
    ["NOTICE", "NOTICE.txt", "NOTICE.md"]
        .iter()
        .find_map(|name| {
            fs::read_to_string(dir.join(name))
                .ok()
                .map(|t| t.replace("\r\n", "\n").trim().to_string())
                .filter(|t| !t.is_empty())
        })
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

fn or_unknown(v: &Value) -> String {
    v.as_str()
        .map(str::to_string)
        .unwrap_or_else(|| "see its home".into())
}

/// `Jane Doe <jane@example.org>` → `Jane Doe`: names, never addresses
/// (an address written bare, or after a name, is dropped too).
fn authors(list: &[Value]) -> String {
    list.iter()
        .filter_map(Value::as_str)
        .map(|a| {
            a.split('<')
                .next()
                .unwrap_or("")
                .split_whitespace()
                .filter(|word| !word.contains('@'))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|a| !a.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// A table cell: one line, no column break.
fn cell(s: &str) -> String {
    s.replace('|', "\\|").replace(['\n', '\r'], " ")
}

/// What the repository holds from others and never ships: the files Claude
/// Code reads while it works here. Each was checked byte for byte against its
/// source on 2026-12-05.
const IN_THE_REPOSITORY: &str = "## In the repository, never in the app\n\n\
These files guide Claude Code while it works in this repository. They are never compiled, \
never in an installer and never in the app.\n\n\
- **`.claude/CLAUDE.md`** is the `CLAUDE.md` of *andrej-karpathy-skills* by forrestchang, \
word for word, under the MIT License as that project states it (its README's *License* \
section and its `.claude-plugin/plugin.json`; the project has no `LICENSE` file and gives no \
copyright line). Source: <https://github.com/multica-ai/andrej-karpathy-skills> (formerly \
`forrestchang/andrej-karpathy-skills`). The MIT License's text, as it applies to that file:\n\n\
> Permission is hereby granted, free of charge, to any person obtaining a copy of this \
software and associated documentation files (the \"Software\"), to deal in the Software \
without restriction, including without limitation the rights to use, copy, modify, merge, \
publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to \
whom the Software is furnished to do so, subject to the following conditions:\n>\n\
> The above copyright notice and this permission notice shall be included in all copies or \
substantial portions of the Software.\n>\n\
> THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, \
INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR \
PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR \
ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, \
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE \
SOFTWARE.\n\n\
- **`.claude/skills/frontend-design/`**, the *frontend-design* skill by Anthropic, word for \
word, under the Apache License 2.0, its text beside it in \
[`LICENSE.txt`](.claude/skills/frontend-design/LICENSE.txt). Source: \
<https://github.com/anthropics/skills/tree/main/skills/frontend-design>.\n\
- **`.claude/skills/security-audit-skill-main/`**, the *security-audit* skill by Cloudflare, \
Inc., word for word, under the MIT License, its text and copyright notice beside it in \
[`LICENSE`](.claude/skills/security-audit-skill-main/LICENSE). Source: \
<https://github.com/cloudflare/security-audit-skill>.\n\n\
The file-hash tests check the published digests of the three letters \"abc\": SHA-256 and \
SHA-1 from NIST's FIPS 180-4 (a work of the United States government, in the public domain) and \
MD5 from RFC 1321's test suite (a fact about the function, quoted from the RFC).\n\n";

fn render(rust: &BTreeSet<Credit>, js: &[Credit]) -> String {
    let mut out = String::new();
    out.push_str("# Third-Party Notices\n\n");
    out.push_str(
        "Freally Sourcerer is built on the work of others. This file credits every \
         third-party library its programs carry (the app, its indexer and the `freally` \
         command) and every package its window runs, each with its licence, its authors \
         and its home, and carries through the NOTICE files their licences ask for.\n\n\
         It is written from the lockfiles by `cargo run -p xtask -- third-party-notices`; \
         a gate fails when it no longer matches what ships.\n\n",
    );
    for (title, list) in [
        ("Rust crates", rust.iter().cloned().collect::<Vec<_>>()),
        ("JavaScript packages", js.to_vec()),
    ] {
        out.push_str(&format!("## {title} ({})\n\n", list.len()));
        out.push_str("| Name | Version | Licence | Authors | Home |\n|---|---|---|---|---|\n");
        for c in &list {
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                cell(&c.name),
                cell(&c.version),
                cell(&c.licence),
                cell(&c.authors),
                cell(&c.home)
            ));
        }
        out.push('\n');
    }
    out.push_str(IN_THE_REPOSITORY);
    let notices: Vec<&Credit> = rust
        .iter()
        .chain(js.iter())
        .filter(|c| c.notice.is_some())
        .collect();
    if !notices.is_empty() {
        out.push_str("## NOTICE files\n\n");
        for c in notices {
            out.push_str(&format!(
                "### {} {}\n\n```text\n{}\n```\n\n",
                c.name,
                c.version,
                c.notice.as_deref().unwrap_or("")
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authors_are_named_without_their_addresses() {
        let list = [
            Value::from("Jane Doe <jane@example.org>"),
            Value::from("someone@example.org"),
            Value::from("Rich Writer rich@example.org"),
            Value::from("The Project Developers"),
        ];
        assert_eq!(
            authors(&list),
            "Jane Doe, Rich Writer, The Project Developers"
        );
    }

    /// Svelte's runtime, Tailwind's base styles and Vite's preload helper
    /// are compiled into the window, though the window lists them as
    /// development tools: they ship, so they are credited.
    #[test]
    fn the_notices_credit_what_is_compiled_into_the_window() {
        let notices = fs::read_to_string(workspace_root().join("THIRD-PARTY-NOTICES.md")).unwrap();
        for name in COMPILED_IN {
            assert!(
                notices.contains(&format!("| {name} | ")),
                "{name} is not credited"
            );
        }
    }

    /// What the repository holds from others that never ships (the files
    /// Claude Code reads) is credited too, with its licence: before going
    /// public, 2026-12-05.
    #[test]
    fn the_notices_credit_what_the_repository_holds_and_never_ships() {
        let out = render(&BTreeSet::new(), &[]);
        for needle in [
            "## In the repository, never in the app",
            "`.claude/CLAUDE.md`",
            "andrej-karpathy-skills",
            "`.claude/skills/frontend-design/`",
            "Apache License 2.0",
            "`.claude/skills/security-audit-skill-main/`",
            "Cloudflare, Inc.",
            "Permission is hereby granted, free of charge",
            "FIPS 180-4",
            "RFC 1321",
        ] {
            assert!(out.contains(needle), "the notices lack {needle}");
        }
    }

    #[test]
    fn a_cell_never_breaks_the_table() {
        assert_eq!(cell("MIT | Apache\nmore"), "MIT \\| Apache more");
    }
}
