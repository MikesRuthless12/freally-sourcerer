//! Freally CLI binary — second client of the `freally-rpc` transport.
//!
//! Modes:
//!
//! - `freally search "<query>"` — runs a query, prints lens-grouped
//!   hits. Default query language is the Freally DSL (PRD §10).
//! - `freally search --strict-everything "<query>"` — voidtools-
//!   Everything-syntax-only mode; rejects Freally extensions (audio
//!   modifiers, similar:, audio:/content: lens prefixes).
//! - `freally search --json|--ndjson|--csv|-0` — SRC-M09 machine-
//!   readable output, with `--fields` / `--limit` / `--offset` and an
//!   exit code that reports whether anything matched. See [`output`].
//! - `freally index status` — prints the daemon's IndexState.
//! - `freally index pause` / `resume` — daemon-side controls.
//! - `freally index add-root <path>` / `rm-root <path>` — adds /
//!   removes a watched folder.
//! - `freally bookmark list` — the bookmarks kept in the app (Build 12);
//!   `freally search --bookmark <name>` runs one. `save` and `delete` are
//!   the app's: they say so and end with an error.
//! - `freally tui` — the terminal interface (Build 12, [`tui`]): live
//!   results by lens, the keyboard alone; Enter prints the chosen path.
//! - `freally theme system|light|dark` — flip the running app's
//!   theme; opens the Settings IPC if the UI is up.
//!
//! Connect-target: per-OS default socket path. Override with
//! `--socket <path>`.

mod completions;
mod output;
mod tui;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Args, CommandFactory, Parser, Subcommand, ValueEnum};
use freally_query::{ParseOpts, parse_to_report_with};
use freally_rpc::{Client, ClientHandle, SocketPath, default_socket_path};

use output::{EXIT_ERROR, EXIT_HITS, Field, Format, Writer};

#[derive(Parser, Debug)]
#[command(name = "freally", version, about = "Freally Sourcerer — one search, every source, every OS.", long_about = None)]
struct Cli {
    /// Override the per-OS default socket / pipe path.
    #[arg(long, global = true)]
    socket: Option<String>,

    /// SRC-M17 — talk to the portable install in the `Data/` folder
    /// beside this binary rather than the per-user one. Also turned on
    /// by a `portable.flag` file beside the binary.
    #[arg(long, global = true)]
    portable: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Run a query and print lens-grouped hits.
    Search {
        /// Reject Freally-only extensions; accept only voidtools-
        /// Everything-syntax-compatible queries.
        #[arg(long)]
        strict_everything: bool,
        /// Print parse output as JSON instead of evaluating. Takes
        /// precedence over the output-format flags below.
        #[arg(long)]
        parse_only: bool,
        #[command(flatten)]
        output: OutputArgs,
        /// Print each hit's checksum too (Build 9): sha256, sha1, md5 or crc32.
        #[arg(long, value_enum)]
        hash: Option<HashArg>,
        /// Read for a checksum even when the search leaves more than 10,000
        /// files or 10 GB to read (asked first otherwise).
        #[arg(long)]
        yes: bool,
        /// Build 12 (TASK-065A): run a bookmark kept in the app, by its name, instead of a
        /// query (its query only: a bookmark's quick filters are the app's).
        #[arg(long, conflicts_with = "query")]
        bookmark: Option<String>,
        /// The query string.
        #[arg(add = completions::query_value_candidates(), required_unless_present = "bookmark")]
        query: Option<String>,
    },
    /// Inspect or control the running indexer.
    Index {
        #[command(subcommand)]
        sub: IndexCommand,
    },
    /// Manage bookmarks.
    Bookmark {
        #[command(subcommand)]
        sub: BookmarkCommand,
    },
    /// Switch the running app's theme.
    Theme { choice: ThemeChoice },
    /// Build 12 (TASK-064): search in the terminal, live, with the keyboard alone. Enter prints
    /// the chosen file's path and ends; Escape ends printing nothing.
    Tui {
        /// The language to speak (`de`, `pt-BR`, …); else the app's, else the environment's.
        #[arg(long)]
        lang: Option<String>,
    },
    /// Print the shell-completion registration stub for <SHELL>.
    Completions { shell: completions::Shell },
}

/// Build 9 (TASK-053): the checksums `--hash` prints.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum HashArg {
    Sha256,
    Sha1,
    Md5,
    Crc32,
}

impl From<HashArg> for freally_index::Algorithm {
    fn from(a: HashArg) -> Self {
        match a {
            HashArg::Sha256 => Self::Sha256,
            HashArg::Sha1 => Self::Sha1,
            HashArg::Md5 => Self::Md5,
            HashArg::Crc32 => Self::Crc32,
        }
    }
}

/// SRC-M09 output control. The four format flags share one group, so
/// clap rejects `--json --csv` rather than silently letting one win.
#[derive(Args, Debug)]
struct OutputArgs {
    /// Emit a single JSON document: `{ hits, count, timings }`.
    #[arg(long, group = "output_format")]
    json: bool,
    /// Emit one JSON object per hit, streaming.
    #[arg(long, group = "output_format")]
    ndjson: bool,
    /// Emit RFC-4180 CSV with a header row.
    #[arg(long, group = "output_format")]
    csv: bool,
    /// Emit NUL-separated paths, for `xargs -0`.
    #[arg(short = '0', long = "print0", group = "output_format")]
    print0: bool,
    /// Columns to emit, comma-separated. Defaults to every column.
    /// Ignored by `-0`, which is paths only.
    #[arg(long, value_delimiter = ',')]
    fields: Vec<Field>,
    /// Stop after this many hits.
    #[arg(long)]
    limit: Option<u64>,
    /// Skip this many hits first.
    #[arg(long, default_value_t = 0)]
    offset: u64,
}

impl OutputArgs {
    fn format(&self) -> Format {
        if self.json {
            Format::Json
        } else if self.ndjson {
            Format::Ndjson
        } else if self.csv {
            Format::Csv
        } else if self.print0 {
            Format::Null
        } else {
            Format::Human
        }
    }

    fn fields(&self) -> Vec<Field> {
        if self.fields.is_empty() {
            Field::ALL.to_vec()
        } else {
            self.fields.clone()
        }
    }
}

#[derive(Subcommand, Debug)]
enum IndexCommand {
    Status,
    Verify,
    Compact,
    Rebuild,
    Pause,
    Resume,
    AddRoot { path: PathBuf },
    RmRoot { path: PathBuf },
}

#[derive(Subcommand, Debug)]
enum BookmarkCommand {
    Save { name: String, query: String },
    List,
    Delete { name: String },
}

#[derive(ValueEnum, Clone, Debug)]
enum ThemeChoice {
    System,
    Light,
    Dark,
}

fn main() -> ExitCode {
    init_tracing();
    // SRC-M10: when a shell invokes us to complete a word it sets
    // `COMPLETE=<shell>`. That call answers with candidates and exits
    // here, before argument parsing — a half-typed query is not a
    // valid command line and must never reach the parser.
    clap_complete::CompleteEnv::with_factory(Cli::command).complete();
    let cli = Cli::parse();
    // Every failure path below reports SRC-M09's `EXIT_ERROR`, so a
    // caller can tell "no matches" from "did not run" without parsing
    // stderr.
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("freally: {e}");
            return ExitCode::from(EXIT_ERROR);
        }
    };
    match rt.block_on(async move { run(cli).await }) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("freally: {e:#}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}

fn init_tracing() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .with_writer(std::io::stderr)
        .try_init();
}

/// Returns the process exit code. Only `search` distinguishes
/// hits-from-no-hits; the control commands succeed or return `Err`.
async fn run(cli: Cli) -> Result<u8> {
    if cli.portable {
        freally_rpc::portable::activate();
    }
    let socket = match cli.socket {
        Some(s) => freally_rpc::parse_socket(&s),
        None => freally_rpc::portable::socket_path_or(default_socket_path)
            .map_err(anyhow::Error::msg)?,
    };
    match cli.command {
        Command::Search {
            hash,
            yes,
            strict_everything,
            parse_only,
            output,
            bookmark,
            query,
        } => {
            let query = match (bookmark, query) {
                (Some(name), _) => bookmark_query(&completions::saved_bookmarks()?, &name)?,
                (None, Some(q)) => q,
                (None, None) => anyhow::bail!("a query or --bookmark is needed"),
            };
            let asked = Asked {
                hash: hash.map(Into::into),
                yes,
            };
            cmd_search(
                &socket,
                strict_everything,
                parse_only,
                &output,
                asked,
                &query,
            )
            .await
        }
        Command::Index { sub } => cmd_index(&socket, sub).await.map(|()| EXIT_HITS),
        Command::Bookmark { sub } => cmd_bookmark(sub),
        Command::Theme { choice } => cmd_theme(&socket, choice).await.map(|()| EXIT_HITS),
        Command::Tui { lang } => {
            let app = completions::app_locale();
            let env = tui::env_language();
            let code = tui::language(lang.as_deref(), app.as_deref(), env.as_deref());
            tui::run(&socket, tui::Words::of(code)).await
        }
        Command::Completions { shell } => {
            completions::print(shell, &mut std::io::stdout().lock())?;
            Ok(EXIT_HITS)
        }
    }
}

/// Build 9 (TASK-053): what `search` was asked beyond the query.
struct Asked {
    hash: Option<freally_index::Algorithm>,
    yes: bool,
}

async fn cmd_search(
    socket: &SocketPath,
    strict_everything: bool,
    parse_only: bool,
    output: &OutputArgs,
    asked: Asked,
    source: &str,
) -> Result<u8> {
    let opts = if strict_everything {
        ParseOpts::strict()
    } else {
        ParseOpts::default()
    };
    // Build 9 (TASK-050): read with the app's macros, as the indexer reads it.
    let report = parse_to_report_with(source, opts, &completions::saved_macros());
    if !report.errors.is_empty() {
        for e in &report.errors {
            eprintln!(
                "parse error: {} ({}-{})",
                e.message, e.span.start, e.span.end
            );
        }
        if !parse_only {
            anyhow::bail!("query has parse errors");
        }
    }
    if parse_only {
        let json = serde_json::to_string_pretty(&report)?;
        println!("{json}");
        return Ok(EXIT_HITS);
    }

    let client = Client::connect(socket.clone())
        .await
        .with_context(|| "connecting to freally-indexd; is the daemon running?")?;

    // Subscribe to notifications first so we don't miss the early
    // query:batch events.
    let mut notifications = client.notifications();
    let handle: freally_rpc::QueryRunHandle = client
        .call(
            "query.run",
            serde_json::json!({ "source": source, "wide_checksums_ok": asked.yes }),
        )
        .await?;
    let target_handle = handle.handle.clone();

    let format = output.format();
    // The banner is commentary, not data — it would corrupt every
    // machine format, so only the human one gets it.
    if format == Format::Human {
        println!("# Query: {source}");
    }
    let mut writer = Writer::new(
        std::io::stdout().lock(),
        format,
        output.fields(),
        output.offset,
        output.limit,
    )
    .with_hash(asked.hash);

    let mut timings = freally_rpc::LensTimings::default();
    let mut done = false;
    while !done {
        let n = match notifications.next().await {
            Some(n) => n,
            None => break,
        };
        match n.method.as_str() {
            "query:batch" => {
                let batch: freally_rpc::QueryBatch =
                    serde_json::from_value(n.params.unwrap_or(serde_json::Value::Null))?;
                if batch.handle != target_handle {
                    continue;
                }
                for h in &batch.hits {
                    // `--limit` stops the drain here rather than
                    // formatting rows that would be discarded.
                    if !writer.push(h)? {
                        done = true;
                        break;
                    }
                }
            }
            "query:done" => {
                let d: freally_rpc::QueryDone =
                    serde_json::from_value(n.params.unwrap_or(serde_json::Value::Null))?;
                if d.handle != target_handle {
                    continue;
                }
                timings = d.timings;
                // Build 9 (TASK-053): nothing read, and the person is asked.
                if let Some(t) = d.totals.iter().find(|t| t.ask_files > 0) {
                    anyhow::bail!(
                        "finding this checksum reads {} files ({} bytes); run it again with --yes to read them",
                        t.ask_files,
                        t.ask_bytes
                    );
                }
                done = true;
            }
            _ => {}
        }
    }
    // The stream ends with the connection: an indexer gone mid-query is an
    // error, not a short result (Gemini's review, B-15).
    if !done {
        anyhow::bail!("the indexer closed the connection before the search finished");
    }
    writer.finish(&timings)?;
    Ok(writer.exit_code())
}

/// Turn live change-monitoring on or off across every detected volume.
///
/// There is no single daemon-side pause switch; `volumes.update` per volume
/// is the mechanism, so this enumerates and applies. Returns how many
/// volumes were updated, because "pause: ok" against zero volumes is the
/// same output as against ten and only one of those is worth acting on.
async fn set_monitor_changes(client: &ClientHandle, on: bool) -> Result<usize> {
    let volumes: Vec<freally_rpc::VolumeInfo> =
        client.call("volumes.list", serde_json::Value::Null).await?;
    let mut n = 0usize;
    for v in &volumes {
        let _: serde_json::Value = client
            .call(
                "volumes.update",
                serde_json::json!({ "id": v.id, "monitor_changes": on }),
            )
            .await?;
        n += 1;
    }
    Ok(n)
}

async fn cmd_index(socket: &SocketPath, sub: IndexCommand) -> Result<()> {
    let client = Client::connect(socket.clone())
        .await
        .with_context(|| "connecting to freally-indexd; is the daemon running?")?;
    match sub {
        IndexCommand::Status => {
            let st: freally_rpc::IndexState =
                client.call("index.state", serde_json::Value::Null).await?;
            let json = serde_json::to_string_pretty(&st)?;
            println!("{json}");
        }
        IndexCommand::Verify => {
            let _: serde_json::Value = client.call("index.verify", serde_json::Value::Null).await?;
            println!("verify: ok");
        }
        IndexCommand::Compact => {
            let _: serde_json::Value = client
                .call("index.compact", serde_json::Value::Null)
                .await?;
            println!("compact: ok");
        }
        IndexCommand::Rebuild => {
            let _: serde_json::Value = client
                .call("index.rebuild", serde_json::Value::Null)
                .await?;
            println!("rebuild: ok");
        }
        // Pause and resume are `monitor_changes` on every detected volume,
        // which is what the placeholder here always claimed to do in a
        // comment while actually sending one unrelated settings key —
        // `auto_remove_offline` for pause, `auto_include_fixed` for resume.
        // Neither did anything: the first was a no-op field, and the second
        // is not the opposite of the first. Both then printed success.
        IndexCommand::Pause => {
            let n = set_monitor_changes(&client, false).await?;
            println!("pause: monitoring stopped on {n} volume(s)");
        }
        IndexCommand::Resume => {
            let n = set_monitor_changes(&client, true).await?;
            println!("resume: monitoring started on {n} volume(s)");
        }
        IndexCommand::AddRoot { path } => {
            let id = format!("cli-folder-{}", random_id());
            let folder = serde_json::json!({
                "id": id,
                "path": path.display().to_string(),
                "monitor_changes": true,
                "buffer_kb": 0,
                "rescan_on_full_buffer": true,
                "rescan_schedule": { "kind": "never" }
            });
            let _: serde_json::Value = client.call("folders.add", folder).await?;
            println!("add-root: ok");
        }
        IndexCommand::RmRoot { path } => {
            // The id is the path-derived id used by `folders.add`. Without
            // a list-then-find round-trip, prefer matching by path.
            let folders: Vec<serde_json::Value> =
                client.call("folders.list", serde_json::Value::Null).await?;
            let target = folders
                .iter()
                .find(|f| {
                    f.get("path").and_then(|p| p.as_str()) == Some(&path.display().to_string())
                })
                .and_then(|f| f.get("id").and_then(|i| i.as_str().map(|s| s.to_string())));
            if let Some(id) = target {
                let _: serde_json::Value = client
                    .call("folders.remove", serde_json::json!({ "id": id }))
                    .await?;
                println!("rm-root: ok");
            } else {
                anyhow::bail!("path not in folders list: {}", path.display());
            }
        }
    }
    Ok(())
}

/// Build 12 (TASK-065A): the bookmarks kept in the app. `list` prints each as `name<TAB>query`,
/// a line a script can split (exit 1 when there are none). `save` and `delete` are the app's:
/// the running app holds its bookmarks and writes them back, so a second writer here would lose
/// one. They say so, and end with an error rather than seeming to work (until Build 12 they
/// printed a note and ended as if they had).
fn cmd_bookmark(sub: BookmarkCommand) -> Result<u8> {
    match sub {
        BookmarkCommand::List => {
            let saved = completions::saved_bookmarks()?;
            let mut out = std::io::stdout().lock();
            for (name, query) in &saved {
                use std::io::Write;
                writeln!(out, "{name}\t{query}")?;
            }
            Ok(if saved.is_empty() {
                output::EXIT_NO_HITS
            } else {
                EXIT_HITS
            })
        }
        BookmarkCommand::Save { .. } | BookmarkCommand::Delete { .. } => anyhow::bail!(
            "bookmarks are saved and deleted in the app (Bookmarks › Add to Bookmarks, Organize Bookmarks…); \
             here they are listed (`freally bookmark list`) and run (`freally search --bookmark <name>`)"
        ),
    }
}

/// The query of the bookmark called `name` (as written, then without regard to case); when
/// there is none, an error naming the ones there are.
fn bookmark_query(saved: &[(String, String)], name: &str) -> Result<String> {
    saved
        .iter()
        .find(|(n, _)| n == name)
        .or_else(|| {
            saved
                .iter()
                .find(|(n, _)| n.to_lowercase() == name.to_lowercase())
        })
        .map(|(_, q)| q.clone())
        .ok_or_else(|| {
            let names: Vec<&str> = saved.iter().map(|(n, _)| n.as_str()).collect();
            if names.is_empty() {
                anyhow::anyhow!("no bookmark called `{name}`: the app has none saved")
            } else {
                anyhow::anyhow!(
                    "no bookmark called `{name}`; there are: {}",
                    names.join(", ")
                )
            }
        })
}

async fn cmd_theme(socket: &SocketPath, choice: ThemeChoice) -> Result<()> {
    let client = Client::connect(socket.clone())
        .await
        .with_context(|| "connecting to freally-indexd; is the daemon running?")?;
    let theme = match choice {
        ThemeChoice::System => "system",
        ThemeChoice::Light => "light",
        ThemeChoice::Dark => "dark",
    };
    let _: serde_json::Value = client
        .call("settings.apply", serde_json::json!({ "theme": theme }))
        .await?;
    println!("theme: {theme}");
    Ok(())
}

fn random_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{n:x}")
}
