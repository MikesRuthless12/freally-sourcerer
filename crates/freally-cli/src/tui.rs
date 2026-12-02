//! Build 12 (TASK-064): `freally tui`, the terminal interface. A client of the same indexer, over
//! the same local RPC, in the same query language as the app: a search line, the results grouped
//! by lens as the app groups them, live as you type, and the keyboard alone.
//!
//! **Enter prints the chosen file's full path and ends** (exit 0), so it composes with a shell:
//! `code "$(freally tui)"`. Escape (or Ctrl+C) ends printing nothing (exit 1). Everything is drawn
//! on standard error, so standard output carries the path and nothing else.
//!
//! Its words are the app's own, from the 18 locales (`tui-*`, `lens-*`), in the language asked
//! for (`--lang`), else the one the app was set to, else the environment's, else English.
//!
//! The model ([`Model`]) and the drawing ([`Model::lines`]) are plain data and functions, tested
//! without a terminal; [`run`] is the loop that joins them to the terminal and the indexer.

use std::collections::HashMap;
use std::io::Write;
use std::time::Duration;

use anyhow::{Context, Result};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::Stylize;
use crossterm::{cursor, execute, queue, style, terminal};
use freally_rpc::{Client, LensId, QueryBatch, QueryDone, QueryHit, QueryRunHandle, SocketPath};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::output::{EXIT_HITS, EXIT_NO_HITS};

/// How long typing rests before the search runs.
const DEBOUNCE: Duration = Duration::from_millis(120);

/// The lenses in the order the app shows them; Similarity, *You might mean*, last.
const LENS_ORDER: [LensId; 4] = [
    LensId::Filename,
    LensId::Content,
    LensId::Audio,
    LensId::Similarity,
];

// ---------- words --------------------------------------------------------------------------

/// Every language the app ships, and its messages, built in.
const LOCALES: [(&str, &str); 18] = [
    ("ar", include_str!("../../../locales/ar/freally.ftl")),
    ("de", include_str!("../../../locales/de/freally.ftl")),
    ("en", include_str!("../../../locales/en/freally.ftl")),
    ("es", include_str!("../../../locales/es/freally.ftl")),
    ("fr", include_str!("../../../locales/fr/freally.ftl")),
    ("hi", include_str!("../../../locales/hi/freally.ftl")),
    ("id", include_str!("../../../locales/id/freally.ftl")),
    ("it", include_str!("../../../locales/it/freally.ftl")),
    ("ja", include_str!("../../../locales/ja/freally.ftl")),
    ("ko", include_str!("../../../locales/ko/freally.ftl")),
    ("nl", include_str!("../../../locales/nl/freally.ftl")),
    ("pl", include_str!("../../../locales/pl/freally.ftl")),
    ("pt-BR", include_str!("../../../locales/pt-BR/freally.ftl")),
    ("ru", include_str!("../../../locales/ru/freally.ftl")),
    ("tr", include_str!("../../../locales/tr/freally.ftl")),
    ("uk", include_str!("../../../locales/uk/freally.ftl")),
    ("vi", include_str!("../../../locales/vi/freally.ftl")),
    ("zh-CN", include_str!("../../../locales/zh-CN/freally.ftl")),
];

/// The messages the terminal interface says.
const KEYS: [&str; 10] = [
    "tui-prompt",
    "tui-hint",
    "tui-type-to-search",
    "tui-searching",
    "tui-no-matches",
    "tui-error",
    "lens-filename",
    "lens-content",
    "lens-audio",
    "lens-similarity-section",
];

/// The terminal interface's words in one language, English where it lacks one.
#[derive(Debug, Clone)]
pub struct Words(HashMap<&'static str, String>);

impl Words {
    /// The words of `code` (one of [`LOCALES`]); English for a language the app does not ship.
    pub fn of(code: &str) -> Self {
        let english = messages(LOCALES[2].1);
        let own = LOCALES
            .iter()
            .find(|(c, _)| *c == code)
            .map(|(_, ftl)| messages(ftl))
            .unwrap_or_default();
        Self(
            KEYS.iter()
                .map(|&k| {
                    let text = own.get(k).or_else(|| english.get(k)).cloned();
                    (k, text.unwrap_or_else(|| k.to_string()))
                })
                .collect(),
        )
    }

    fn get<'a>(&'a self, key: &'a str) -> &'a str {
        self.0.get(key).map(String::as_str).unwrap_or(key)
    }

    /// `key`'s words with `{ $name }` filled in.
    fn with(&self, key: &str, name: &str, value: &str) -> String {
        self.get(key).replace(&format!("{{ ${name} }}"), value)
    }

    fn lens(&self, lens: LensId) -> &str {
        self.get(match lens {
            LensId::Filename => "lens-filename",
            LensId::Content => "lens-content",
            LensId::Audio => "lens-audio",
            LensId::Similarity => "lens-similarity-section",
        })
    }
}

/// The one-line messages of a Fluent file (`key = value`); the terminal interface uses no other
/// kind.
fn messages(ftl: &str) -> HashMap<String, String> {
    ftl.lines()
        .filter_map(|line| {
            let (key, value) = line.split_once(" = ")?;
            let plain = !key.is_empty()
                && key
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
            plain.then(|| (key.to_string(), value.trim_end().to_string()))
        })
        .collect()
}

/// The language to speak: the one asked for, else the app's, else the environment's
/// (`pt_BR.UTF-8` reads as `pt-BR`), else English. Only a language the app ships counts.
pub fn language(asked: Option<&str>, app: Option<&str>, env: Option<&str>) -> &'static str {
    [asked, app, env]
        .into_iter()
        .flatten()
        .find_map(shipped)
        .unwrap_or("en")
}

/// `raw` as one of the shipped languages, if it is one.
fn shipped(raw: &str) -> Option<&'static str> {
    let tag = raw.split(['.', '@']).next()?.replace('_', "-");
    let exact = LOCALES
        .iter()
        .find(|(c, _)| c.eq_ignore_ascii_case(&tag))
        .map(|(c, _)| *c);
    exact.or_else(|| {
        let base = tag.split('-').next()?;
        LOCALES
            .iter()
            .find(|(c, _)| c.eq_ignore_ascii_case(base))
            .map(|(c, _)| *c)
    })
}

/// The environment's language: `LC_ALL`, `LC_MESSAGES`, then `LANG`.
pub fn env_language() -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|v| !v.is_empty() && v != "C" && v != "POSIX")
}

// ---------- the model ----------------------------------------------------------------------

/// One lens's results, as the indexer sent them.
#[derive(Debug, Clone)]
pub struct Section {
    pub lens: LensId,
    pub hits: Vec<QueryHit>,
    /// How many files matched, once the search is done (more than were sent, for a broad one).
    pub matched: Option<u64>,
}

/// Where the search stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// Nothing typed yet.
    Empty,
    Searching,
    Done,
    Failed(String),
}

/// What a key asks of the loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Nothing,
    /// The query changed: search again once typing rests.
    Search,
    /// End: with the chosen path to print, or with nothing.
    Quit(Option<String>),
}

/// The screen's state: the query, the results, the row chosen.
#[derive(Debug, Clone)]
pub struct Model {
    pub query: String,
    /// The cursor, as a count of characters into `query`.
    pub cursor: usize,
    pub sections: Vec<Section>,
    /// The chosen row, counted across every section's hits in order.
    pub selected: usize,
    pub status: Status,
    /// The first result line on screen.
    scroll: usize,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            query: String::new(),
            cursor: 0,
            sections: Vec::new(),
            selected: 0,
            status: Status::Empty,
            scroll: 0,
        }
    }
}

impl Model {
    /// Every hit in the order it is shown.
    fn rows(&self) -> impl Iterator<Item = &QueryHit> {
        self.sections.iter().flat_map(|s| s.hits.iter())
    }

    fn row_count(&self) -> usize {
        self.sections.iter().map(|s| s.hits.len()).sum()
    }

    /// The hit chosen, if there is one.
    pub fn chosen(&self) -> Option<&QueryHit> {
        self.rows().nth(self.selected)
    }

    /// A key pressed.
    pub fn on_key(&mut self, key: KeyEvent) -> Action {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => Action::Quit(None),
            KeyCode::Char('c') if ctrl => Action::Quit(None),
            KeyCode::Enter => match self.chosen() {
                Some(hit) => Action::Quit(Some(hit.path.clone())),
                None => Action::Nothing,
            },
            KeyCode::Char('u') if ctrl => {
                self.query.clear();
                self.cursor = 0;
                Action::Search
            }
            KeyCode::Char(c) if !ctrl => {
                let at = self.byte_at(self.cursor);
                self.query.insert(at, c);
                self.cursor += 1;
                Action::Search
            }
            KeyCode::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                let at = self.byte_at(self.cursor);
                self.query.remove(at);
                Action::Search
            }
            KeyCode::Delete if self.cursor < self.query.chars().count() => {
                let at = self.byte_at(self.cursor);
                self.query.remove(at);
                Action::Search
            }
            KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1);
                Action::Nothing
            }
            KeyCode::Right => {
                self.cursor = (self.cursor + 1).min(self.query.chars().count());
                Action::Nothing
            }
            KeyCode::Home => {
                self.cursor = 0;
                Action::Nothing
            }
            KeyCode::End => {
                self.cursor = self.query.chars().count();
                Action::Nothing
            }
            KeyCode::Down => self.move_by(1),
            KeyCode::Up => self.move_by(-1),
            KeyCode::PageDown => self.move_by(10),
            KeyCode::PageUp => self.move_by(-10),
            KeyCode::Tab => self.next_section(true),
            KeyCode::BackTab => self.next_section(false),
            _ => Action::Nothing,
        }
    }

    fn byte_at(&self, chars: usize) -> usize {
        self.query
            .char_indices()
            .nth(chars)
            .map_or(self.query.len(), |(i, _)| i)
    }

    fn move_by(&mut self, by: isize) -> Action {
        let last = self.row_count().saturating_sub(1);
        self.selected = self.selected.saturating_add_signed(by).min(last);
        Action::Nothing
    }

    /// The first row of the next (or previous) section that has any, round the end.
    fn next_section(&mut self, forward: bool) -> Action {
        let starts: Vec<usize> = self
            .sections
            .iter()
            .scan(0, |at, s| {
                let start = *at;
                *at += s.hits.len();
                Some((start, s.hits.len()))
            })
            .filter(|(_, n)| *n > 0)
            .map(|(start, _)| start)
            .collect();
        let target = if forward {
            starts
                .iter()
                .find(|&&s| s > self.selected)
                .or(starts.first())
        } else {
            let current = starts.iter().rev().find(|&&s| s <= self.selected);
            let before = current.and_then(|c| starts.iter().rev().find(|&&s| s < *c));
            before.or(starts.last())
        };
        if let Some(&s) = target {
            self.selected = s;
        }
        Action::Nothing
    }

    /// A new search has begun: what the last one found is let go.
    pub fn searching(&mut self) {
        self.sections.clear();
        self.selected = 0;
        self.scroll = 0;
        self.status = if self.query.trim().is_empty() {
            Status::Empty
        } else {
            Status::Searching
        };
    }

    /// A batch of hits for the search on screen.
    pub fn on_batch(&mut self, batch: &QueryBatch) {
        let at = match self.sections.iter().position(|s| s.lens == batch.lens) {
            Some(i) => i,
            None => {
                self.sections.push(Section {
                    lens: batch.lens,
                    hits: Vec::new(),
                    matched: None,
                });
                self.sections
                    .sort_by_key(|s| LENS_ORDER.iter().position(|l| *l == s.lens));
                self.sections
                    .iter()
                    .position(|s| s.lens == batch.lens)
                    .unwrap_or(0)
            }
        };
        self.sections[at].hits.extend(batch.hits.iter().cloned());
    }

    /// The search on screen is done: each lens's count, as the indexer counted it.
    pub fn on_done(&mut self, done: &QueryDone) {
        for total in &done.totals {
            if let Some(s) = self.sections.iter_mut().find(|s| s.lens == total.lens) {
                s.matched = Some(total.matched);
            }
        }
        self.sections.retain(|s| !s.hits.is_empty());
        self.status = Status::Done;
    }

    pub fn failed(&mut self, why: String) {
        self.status = Status::Failed(why);
    }
}

// ---------- drawing ------------------------------------------------------------------------

/// How a piece of a line is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Look {
    pub bold: bool,
    pub dim: bool,
    /// The chosen row.
    pub reverse: bool,
}

/// A piece of a line, and how it looks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub look: Look,
}

/// A line of the screen.
pub type Line = Vec<Span>;

fn span(text: impl Into<String>, look: Look) -> Span {
    Span {
        text: text.into(),
        look,
    }
}

const BOLD: Look = Look {
    bold: true,
    dim: false,
    reverse: false,
};
const DIM: Look = Look {
    bold: false,
    dim: true,
    reverse: false,
};
const PLAIN: Look = Look {
    bold: false,
    dim: false,
    reverse: false,
};

impl Model {
    /// The screen, `height` lines of at most `width` columns: the search line, what the search
    /// says, the results by lens with the chosen row kept in view, and the keys at the foot.
    /// Also where the cursor stands on the search line, in columns.
    pub fn lines(&mut self, width: usize, height: usize, words: &Words) -> (Vec<Line>, usize) {
        let prompt = format!("{} › ", words.get("tui-prompt"));
        let cursor_col = prompt.width()
            + self
                .query
                .chars()
                .take(self.cursor)
                .collect::<String>()
                .width();
        let mut out: Vec<Line> = vec![vec![span(&prompt, BOLD), span(&self.query, PLAIN)]];
        let status = match &self.status {
            Status::Empty => words.get("tui-type-to-search").to_string(),
            Status::Searching => words.get("tui-searching").to_string(),
            Status::Done if self.row_count() == 0 => words.get("tui-no-matches").to_string(),
            Status::Done => String::new(),
            Status::Failed(why) => words.with("tui-error", "error", why),
        };
        out.push(vec![span(status, DIM)]);

        // The results: a header for each lens, then its rows.
        let mut body: Vec<Line> = Vec::new();
        let mut chosen_line = 0;
        let mut row = 0;
        for section in &self.sections {
            let count = section.matched.unwrap_or(section.hits.len() as u64);
            body.push(vec![span(
                format!("{} · {count}", words.lens(section.lens)),
                BOLD,
            )]);
            for hit in &section.hits {
                let picked = row == self.selected;
                if picked {
                    chosen_line = body.len();
                }
                body.push(row_line(hit, width, picked));
                row += 1;
            }
        }
        let room = height.saturating_sub(3);
        if chosen_line < self.scroll {
            self.scroll = chosen_line.saturating_sub(1);
        } else if chosen_line >= self.scroll + room {
            self.scroll = chosen_line + 1 - room;
        }
        self.scroll = self.scroll.min(body.len().saturating_sub(room));
        out.extend(body.into_iter().skip(self.scroll).take(room));
        while out.len() + 1 < height {
            out.push(Vec::new());
        }
        out.push(vec![span(words.get("tui-hint"), DIM)]);
        let fitted = out
            .into_iter()
            .take(height)
            .map(|l| fit(l, width))
            .collect();
        (fitted, cursor_col)
    }
}

/// A result row: its name, then the folder it is in, dimmer.
fn row_line(hit: &QueryHit, width: usize, picked: bool) -> Line {
    let folder = std::path::Path::new(&hit.path)
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = span(
        format!("  {}", hit.name),
        Look {
            reverse: picked,
            ..PLAIN
        },
    );
    let place = span(
        format!("  {folder}"),
        Look {
            dim: true,
            reverse: picked,
            ..PLAIN
        },
    );
    let mut line = vec![name, place];
    if picked {
        // The chosen row is lit across the width.
        let used: usize = line.iter().map(|s| s.text.width()).sum();
        line.push(span(
            " ".repeat(width.saturating_sub(used)),
            Look {
                reverse: true,
                ..PLAIN
            },
        ));
    }
    line
}

/// `line`, cut to `width` columns (a character two columns wide is not split), every control
/// character drawn as `?`: a file's name is the file's to choose, and its control codes must
/// never reach the terminal as codes.
fn fit(line: Line, width: usize) -> Line {
    let mut left = width;
    let mut out = Vec::new();
    for s in line {
        if left == 0 {
            break;
        }
        let mut text = String::new();
        for c in s.text.chars() {
            let c = if c.is_control() { '?' } else { c };
            let w = c.width().unwrap_or(0);
            if w > left {
                left = 0;
                break;
            }
            left -= w;
            text.push(c);
        }
        out.push(Span { text, look: s.look });
    }
    out
}

// ---------- the terminal -------------------------------------------------------------------

/// The terminal, raw and on its own screen while the interface runs; put back as it was when
/// dropped, whatever ends the run.
struct Screen;

/// Whether a [`Screen`] holds the terminal: raw input on, the alternate
/// screen up.
static SCREEN_UP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The terminal as it was: the main screen back, the cursor shown, raw
/// input off.
fn restore_terminal() {
    let _ = execute!(
        std::io::stderr(),
        terminal::LeaveAlternateScreen,
        cursor::Show
    );
    let _ = terminal::disable_raw_mode();
}

/// Gives the terminal back if a screen holds it. Once only.
fn give_back() {
    if SCREEN_UP.swap(false, std::sync::atomic::Ordering::AcqRel) {
        restore_terminal();
    }
}

/// A panic gives the terminal back before anything else. Release builds
/// abort on a panic, which runs no `Drop`, but the hook runs before the
/// abort: the shell was left in raw mode (Gemini's review, B-16).
fn give_back_on_panic() {
    static HOOK: std::sync::Once = std::sync::Once::new();
    HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            give_back();
            previous(info);
        }));
    });
}

impl Screen {
    fn enter() -> Result<Self> {
        terminal::enable_raw_mode().context("the terminal would not take raw input")?;
        // From here the terminal is ours to give back, the alternate screen
        // failing included: that left raw input on (B-16).
        SCREEN_UP.store(true, std::sync::atomic::Ordering::Release);
        give_back_on_panic();
        let screen = Self;
        execute!(
            std::io::stderr(),
            terminal::EnterAlternateScreen,
            cursor::Show
        )?;
        Ok(screen)
    }

    fn draw(&self, model: &mut Model, words: &Words) -> Result<()> {
        let (cols, rows) = terminal::size()?;
        let (lines, cursor_col) = model.lines(cols as usize, rows as usize, words);
        let mut err = std::io::stderr().lock();
        queue!(err, cursor::Hide, cursor::MoveTo(0, 0))?;
        for (i, line) in lines.iter().enumerate() {
            queue!(
                err,
                cursor::MoveTo(0, i as u16),
                terminal::Clear(terminal::ClearType::CurrentLine)
            )?;
            for s in line {
                let mut styled = style::style(&s.text);
                if s.look.bold {
                    styled = styled.attribute(style::Attribute::Bold);
                }
                if s.look.dim {
                    styled = styled.attribute(style::Attribute::Dim);
                }
                if s.look.reverse {
                    styled = styled.attribute(style::Attribute::Reverse);
                }
                queue!(err, style::PrintStyledContent(styled))?;
            }
        }
        queue!(
            err,
            cursor::MoveTo(cursor_col.min(u16::MAX as usize) as u16, 0),
            cursor::Show
        )?;
        err.flush()?;
        Ok(())
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        give_back();
    }
}

/// SIGTERM, on Unix: it ended the process without giving the terminal back
/// (B-16). Elsewhere it never comes.
#[cfg(unix)]
struct Terminated(tokio::signal::unix::Signal);

#[cfg(unix)]
impl Terminated {
    fn new() -> std::io::Result<Self> {
        use tokio::signal::unix::{SignalKind, signal};
        Ok(Self(signal(SignalKind::terminate())?))
    }

    async fn recv(&mut self) {
        self.0.recv().await;
    }
}

#[cfg(not(unix))]
struct Terminated;

#[cfg(not(unix))]
impl Terminated {
    #[allow(clippy::unnecessary_wraps)]
    fn new() -> std::io::Result<Self> {
        Ok(Self)
    }

    async fn recv(&mut self) {
        std::future::pending::<()>().await;
    }
}

/// The interface: until Enter (the chosen path printed, exit 0) or Escape (nothing, exit 1).
pub async fn run(socket: &SocketPath, words: Words) -> Result<u8> {
    use std::io::IsTerminal;
    // Keys come from the terminal and the screen is drawn on standard error: piped, there is
    // neither, and it says so rather than drawing into a file.
    if !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        anyhow::bail!("freally tui needs a terminal to read keys from and to draw in");
    }
    let client = Client::connect(socket.clone())
        .await
        .with_context(|| "connecting to freally-indexd; is the daemon running?")?;
    let mut notes = client.notifications();
    // SIGTERM ends the screen as Escape does, so the terminal is given back.
    let mut terminated = Terminated::new()?;
    let screen = Screen::enter()?;

    // Keys are read on a thread of their own: crossterm's read waits.
    let (tx, mut keys) = tokio::sync::mpsc::unbounded_channel::<Event>();
    std::thread::spawn(move || {
        while let Ok(event) = crossterm::event::read() {
            if tx.send(event).is_err() {
                break;
            }
        }
    });

    let mut model = Model::default();
    let mut current: Option<String> = None;
    let mut due: Option<tokio::time::Instant> = None;
    // Once the indexer closes the connection its stream answers at once, forever: it is no
    // longer listened to, or the loop would spin drawing the same screen.
    let mut listening = true;
    screen.draw(&mut model, &words)?;
    loop {
        let wait = due.unwrap_or_else(|| tokio::time::Instant::now() + Duration::from_secs(3600));
        tokio::select! {
            () = terminated.recv() => break,
            event = keys.recv() => match event {
                None => break,
                Some(Event::Key(key)) if key.kind != KeyEventKind::Release => match model.on_key(key) {
                    Action::Quit(path) => {
                        drop(screen);
                        return Ok(match path {
                            Some(p) => {
                                println!("{p}");
                                EXIT_HITS
                            }
                            None => EXIT_NO_HITS,
                        });
                    }
                    Action::Search => due = Some(tokio::time::Instant::now() + DEBOUNCE),
                    Action::Nothing => {}
                },
                Some(_) => {}
            },
            () = tokio::time::sleep_until(wait), if due.is_some() => {
                due = None;
                if let Some(handle) = current.take() {
                    let _ = client
                        .call::<_, serde_json::Value>("query.cancel", serde_json::json!({ "handle": handle }))
                        .await;
                }
                model.searching();
                if model.status == Status::Searching {
                    match client
                        .call::<_, QueryRunHandle>("query.run", serde_json::json!({ "source": model.query }))
                        .await
                    {
                        Ok(run) => current = Some(run.handle),
                        Err(e) => model.failed(e.to_string()),
                    }
                }
            },
            note = notes.next(), if listening => match note {
                None => {
                    listening = false;
                    model.failed("the indexer closed the connection".into());
                }
                Some(n) => {
                    let params = n.params.unwrap_or(serde_json::Value::Null);
                    match n.method.as_str() {
                        "query:batch" => {
                            if let Ok(batch) = serde_json::from_value::<QueryBatch>(params)
                                && current.as_deref() == Some(batch.handle.as_str())
                            {
                                model.on_batch(&batch);
                            }
                        }
                        "query:done" => {
                            if let Ok(done) = serde_json::from_value::<QueryDone>(params)
                                && current.as_deref() == Some(done.handle.as_str())
                            {
                                model.on_done(&done);
                                current = None;
                            }
                        }
                        _ => {}
                    }
                }
            },
        }
        screen.draw(&mut model, &words)?;
    }
    drop(screen);
    Ok(EXIT_NO_HITS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(lens: LensId, name: &str) -> QueryHit {
        serde_json::from_value(serde_json::json!({
            "file_id": name, "lens": lens, "name": name,
            "path": format!("/home/me/docs/{name}"), "ext": "txt", "size": 1,
            "modified_ms": 0, "type": "TXT", "score": 1.0,
        }))
        .unwrap()
    }

    fn batch(lens: LensId, names: &[&str]) -> QueryBatch {
        QueryBatch {
            handle: "h".into(),
            lens,
            hits: names.iter().map(|n| hit(lens, n)).collect(),
            done: true,
            groups: Vec::new(),
        }
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn typed(model: &mut Model, text: &str) {
        for c in text.chars() {
            assert_eq!(model.on_key(key(KeyCode::Char(c))), Action::Search);
        }
    }

    /// A model holding a finished search with `filename` and `content` hits.
    fn found(filename: &[&str], content: &[&str]) -> Model {
        let mut m = Model::default();
        typed(&mut m, "report");
        m.searching();
        // Content first: the model keeps the app's order whatever order they come in.
        m.on_batch(&batch(LensId::Content, content));
        m.on_batch(&batch(LensId::Filename, filename));
        m
    }

    fn text(line: &Line) -> String {
        line.iter().map(|s| s.text.as_str()).collect()
    }

    #[test]
    fn typing_edits_the_query_where_the_cursor_is_and_asks_for_a_search() {
        let mut m = Model::default();
        typed(&mut m, "rport");
        m.on_key(key(KeyCode::Home));
        m.on_key(key(KeyCode::Right));
        typed(&mut m, "e");
        assert_eq!(m.query, "report");
        assert_eq!(m.on_key(key(KeyCode::Backspace)), Action::Search);
        assert_eq!(m.query, "rport");
        assert_eq!(
            m.on_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)),
            Action::Search
        );
        assert_eq!(m.query, "");
    }

    #[test]
    fn the_results_are_grouped_by_lens_in_the_apps_order() {
        let mut m = found(&["a.txt", "b.txt"], &["c.txt"]);
        let lenses: Vec<LensId> = m.sections.iter().map(|s| s.lens).collect();
        assert_eq!(lenses, [LensId::Filename, LensId::Content]);
        let (lines, _) = m.lines(80, 12, &Words::of("en"));
        let shown: Vec<String> = lines.iter().map(text).collect();
        assert!(shown[2].starts_with("Filename · 2"), "{shown:?}");
        assert!(shown[3].contains("a.txt"), "{shown:?}");
        assert!(shown[5].starts_with("Content · 1"), "{shown:?}");
    }

    #[test]
    fn enter_prints_the_chosen_path_and_escape_prints_nothing() {
        let mut m = found(&["a.txt", "b.txt"], &["c.txt"]);
        m.on_key(key(KeyCode::Down));
        assert_eq!(
            m.on_key(key(KeyCode::Enter)),
            Action::Quit(Some("/home/me/docs/b.txt".into()))
        );
        assert_eq!(m.on_key(key(KeyCode::Esc)), Action::Quit(None));
        assert_eq!(
            m.on_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Action::Quit(None)
        );
        assert_eq!(
            Model::default().on_key(key(KeyCode::Enter)),
            Action::Nothing
        );
    }

    #[test]
    fn tab_goes_to_the_next_lens_and_round_the_end() {
        // Three lenses, so going forward and going back land on different rows.
        let mut m = found(&["a.txt", "b.txt"], &["c.txt"]);
        m.on_batch(&batch(LensId::Audio, &["d.wav"]));
        m.on_key(key(KeyCode::Tab));
        assert_eq!(m.chosen().unwrap().name, "c.txt");
        m.on_key(key(KeyCode::Tab));
        assert_eq!(m.chosen().unwrap().name, "d.wav");
        m.on_key(key(KeyCode::Tab));
        assert_eq!(m.chosen().unwrap().name, "a.txt", "round the end");
        m.on_key(key(KeyCode::BackTab));
        assert_eq!(m.chosen().unwrap().name, "d.wav", "back round the start");
        m.on_key(key(KeyCode::BackTab));
        assert_eq!(m.chosen().unwrap().name, "c.txt");
        m.on_key(key(KeyCode::Tab));
        m.on_key(key(KeyCode::Down));
        assert_eq!(m.chosen().unwrap().name, "d.wav", "the last row holds");
    }

    #[test]
    fn the_chosen_row_is_lit_and_kept_in_view() {
        let names: Vec<String> = (0..40).map(|i| format!("f{i:02}.txt")).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut m = found(&refs, &[]);
        for _ in 0..30 {
            m.on_key(key(KeyCode::Down));
        }
        let (lines, _) = m.lines(60, 10, &Words::of("en"));
        assert_eq!(lines.len(), 10);
        let lit: Vec<String> = lines
            .iter()
            .filter(|l| l.iter().any(|s| s.look.reverse))
            .map(text)
            .collect();
        assert_eq!(lit.len(), 1);
        assert!(lit[0].contains("f30.txt"), "{lit:?}");
        assert!(lines.iter().all(|l| text(l).width() <= 60));
    }

    #[test]
    fn the_counts_are_the_indexers_once_the_search_is_done() {
        let mut m = found(&["a.txt"], &[]);
        m.on_done(
            &serde_json::from_value(serde_json::json!({
                "handle": "h", "timings": {"filename_ms": 0.0, "content_ms": 0.0, "audio_ms": 0.0, "similarity_ms": 0.0, "total_ms": 0.0},
                "totals": [{"lens": "filename", "matched": 1234, "truncated": false}],
            }))
            .unwrap(),
        );
        let (lines, _) = m.lines(80, 8, &Words::of("en"));
        assert!(text(&lines[2]).starts_with("Filename · 1234"));
        assert_eq!(m.status, Status::Done);
    }

    #[test]
    fn nothing_found_says_so_and_a_failure_says_why() {
        let mut m = Model::default();
        typed(&mut m, "zzz");
        m.searching();
        m.on_done(
            &serde_json::from_value(serde_json::json!({"handle": "h", "timings": {"filename_ms": 0.0, "content_ms": 0.0, "audio_ms": 0.0, "similarity_ms": 0.0, "total_ms": 0.0}})).unwrap(),
        );
        let words = Words::of("en");
        assert_eq!(
            text(&m.lines(80, 6, &words).0[1]),
            words.get("tui-no-matches")
        );
        m.failed("pipe closed".into());
        assert!(text(&m.lines(80, 6, &words).0[1]).contains("pipe closed"));
    }

    /// A file's name is the file's to choose, and a name can hold the terminal's own control
    /// codes (Linux allows them): drawn as they are, `ESC ]` and its kin would retitle or redraw
    /// the terminal. Every control character is drawn as `?`, and counted as a column.
    #[test]
    fn a_control_character_in_a_name_is_drawn_as_a_question_mark() {
        let line = vec![span("a\u{1b}]0;owned\u{7}b\u{9b}c\nd", PLAIN)];
        let drawn = text(&fit(line, 40));
        assert_eq!(drawn, "a?]0;owned?b?c?d");
        assert!(!drawn.chars().any(char::is_control), "{drawn:?}");
    }

    #[test]
    fn a_line_is_cut_to_the_width_without_splitting_a_wide_character() {
        let line = vec![span("ab文件cd", PLAIN)];
        assert_eq!(text(&fit(line.clone(), 5)), "ab文");
        assert_eq!(text(&fit(line, 4)), "ab文");
    }

    #[test]
    fn every_shipped_language_has_every_word() {
        for (code, ftl) in LOCALES {
            let own = messages(ftl);
            for k in KEYS {
                assert!(own.contains_key(k), "{code} lacks {k}");
            }
        }
        let de = Words::of("de");
        assert_ne!(de.get("tui-hint"), Words::of("en").get("tui-hint"));
    }

    #[test]
    fn the_language_is_the_one_asked_for_then_the_apps_then_the_environments() {
        assert_eq!(language(Some("ja"), Some("de"), Some("fr_FR.UTF-8")), "ja");
        assert_eq!(language(None, Some("de"), Some("fr_FR.UTF-8")), "de");
        assert_eq!(language(None, None, Some("pt_BR.UTF-8")), "pt-BR");
        assert_eq!(language(None, None, Some("fr_CA.UTF-8")), "fr");
        assert_eq!(language(Some("xx"), None, Some("C")), "en");
        assert_eq!(language(None, None, None), "en");
    }
}
