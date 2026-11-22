//! Build 4 (found by the app leg, 2026-11-16): a folder the first-run wizard
//! adds is scanned — the indexer's log says every file landed — and yet a
//! search for any of them finds nothing.
//!
//! The first test holds the scanner and the query engine together, in
//! process. The second holds what the app actually does: the real daemon on
//! a scratch index and endpoint, `folders.add` over the wire, then
//! `query.run` with the arguments the app sends, and the filename lens's
//! `query:batch` read back.

use std::sync::Arc;
use std::time::{Duration, Instant};

use freally_index::Index;
use freally_query::{
    ExecOpts, Lenses, Narrowing, execute_narrowing_with_lenses, execute_with_lenses, parse,
};
use freally_rpc::{Client, IndexState, LensId, QueryBatch, QueryRunHandle, SocketPath};
use tempfile::tempdir;

fn names(rows: freally_query::ResultSet) -> Vec<String> {
    let mut v: Vec<String> = rows.collect().into_iter().map(|r| r.name).collect();
    v.sort();
    v
}

/// The leg's own shape: a file at the top and one two folders down.
fn files() -> tempfile::TempDir {
    let files = tempdir().unwrap();
    std::fs::write(files.path().join("srcfx-notes-alpha.txt"), b"a").unwrap();
    let deep = files.path().join("srcfx-sub").join("srcfx-deep");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join("srcfx-nested-file.txt"), b"b").unwrap();
    files
}

#[test]
fn a_scanned_folder_is_found_by_name() {
    let files = files();
    let index_dir = tempdir().unwrap();
    let index: Arc<Index> = Index::open(index_dir.path()).unwrap();
    let landed =
        freally_indexd::scanner::scan_folder(index.clone(), files.path().to_path_buf(), None)
            .unwrap();
    assert!(landed >= 4, "the scan landed {landed}");

    let query = parse("srcfx-nested-file").unwrap();
    let opts = ExecOpts {
        limit: 200,
        ..Default::default()
    };
    // As the service runs it without a narrowing cache…
    let plain = execute_with_lenses(&index, Lenses::default(), &query, opts).unwrap();
    assert_eq!(names(plain), vec!["srcfx-nested-file.txt"]);
    // …and with one, as search-as-you-type does.
    let mut narrowing = Narrowing::default();
    let narrowed =
        execute_narrowing_with_lenses(&index, Lenses::default(), &mut narrowing, &query, opts)
            .unwrap();
    assert_eq!(names(narrowed), vec!["srcfx-nested-file.txt"]);
}

/// TASK-031C (found 2026-11-17 by the app leg's benchmark): a rescan found a new file and never
/// forgot a deleted one: the walk only added, and its finish rebuilt the store from every old
/// document too. A file deleted since the last scan is gone after the next; the rest stay, and a
/// row outside the folder is not the rescan's to touch.
#[test]
fn a_rescan_forgets_what_is_gone() {
    let files = files();
    let elsewhere = tempdir().unwrap();
    std::fs::write(elsewhere.path().join("srcfx-elsewhere.txt"), b"c").unwrap();
    let index_dir = tempdir().unwrap();
    let index: Arc<Index> = Index::open(index_dir.path()).unwrap();
    let scan = |root: &std::path::Path| {
        freally_indexd::scanner::scan_folder(index.clone(), root.to_path_buf(), None).unwrap()
    };
    scan(files.path());
    scan(elsewhere.path());
    let found = |q: &str| {
        let opts = ExecOpts {
            limit: 200,
            ..Default::default()
        };
        names(execute_with_lenses(&index, Lenses::default(), &parse(q).unwrap(), opts).unwrap())
    };
    assert_eq!(
        found("srcfx"),
        [
            "srcfx-deep",
            "srcfx-elsewhere.txt",
            "srcfx-nested-file.txt",
            "srcfx-notes-alpha.txt",
            "srcfx-sub"
        ]
    );

    std::fs::remove_file(files.path().join("srcfx-notes-alpha.txt")).unwrap();
    std::fs::remove_dir_all(files.path().join("srcfx-sub")).unwrap();
    scan(files.path());
    assert_eq!(found("srcfx"), ["srcfx-elsewhere.txt"]);
    // …and a third scan brings nothing back.
    scan(files.path());
    assert_eq!(found("srcfx"), ["srcfx-elsewhere.txt"]);
}

fn scratch_socket(dir: &std::path::Path, tag: &str) -> SocketPath {
    if cfg!(windows) {
        SocketPath::Pipe(format!(
            r"\\.\pipe\freally-indexd-test-searchable-{tag}-{}",
            std::process::id()
        ))
    } else {
        SocketPath::Path(dir.join(format!("{tag}.sock")))
    }
}

/// The real daemon on a scratch index and endpoint: `folders.add` for
/// `files`, as the first-run wizard sends it, then each query as the app's
/// `query_run` forwards it (Search › Enable Regex as `regex`), answered with
fn over_the_wire(
    tag: &str,
    files: &std::path::Path,
    landed: u64,
    regex: bool,
    queries: &[&str],
) -> Vec<Vec<String>> {
    let each: Vec<(&str, serde_json::Value)> = queries
        .iter()
        .map(|q| (*q, serde_json::json!({ "regex": regex })))
        .collect();
    over_the_wire_each(tag, files, landed, &each)
}

/// As [over_the_wire], each query with its own flags over the app's
/// defaults ({ "match_diacritics": true }, say).
fn over_the_wire_each(
    tag: &str,
    files: &std::path::Path,
    landed: u64,
    queries: &[(&str, serde_json::Value)],
) -> Vec<Vec<String>> {
    answers_over_the_wire(tag, files, landed, queries)
        .into_iter()
        .map(|(found, _)| found)
        .collect()
}

/// As [over_the_wire_each], with the search each query's `query:done`
/// suggests ("did you mean"), if it suggests one.
fn answers_over_the_wire(
    tag: &str,
    files: &std::path::Path,
    landed: u64,
    queries: &[(&str, serde_json::Value)],
) -> Vec<(Vec<String>, Option<String>)> {
    let tmp = tempdir().unwrap();
    let index_root = tmp.path().join("index");
    let socket = scratch_socket(tmp.path(), tag);

    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
    let socket_for_daemon = socket.clone();
    let daemon = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(freally_indexd::installed::run_with(
            Some(index_root),
            Some(socket_for_daemon),
            move || {
                let _ = ready_tx.send(());
            },
            async move {
                let _ = stop_rx.await;
            },
        ))
        .map_err(|e| e.to_string())
    });
    ready_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the daemon never reported ready");

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let found = rt.block_on(async {
        let mut client = None;
        for _ in 0..100 {
            if let Ok(c) = Client::connect(socket.clone()).await {
                client = Some(c);
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let c = client.expect("could not connect to the daemon");
        let mut stream = c.notifications();

        let _: serde_json::Value = c
            .call(
                "folders.add",
                serde_json::json!({
                    "id": format!("wizard-{tag}"),
                    "path": files.to_string_lossy(),
                    "monitor_changes": false,
                    "buffer_kb": 64,
                    "rescan_on_full_buffer": false,
                    "rescan_schedule": { "kind": "never" },
                }),
            )
            .await
            .expect("folders.add");

        // The scan runs in the background; wait for it to land.
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let state: IndexState = c
                .call("index.state", serde_json::json!({}))
                .await
                .expect("index.state");
            if state.files_total >= landed {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "the scan never landed: {state:?}"
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        let mut answers = Vec::new();
        for (source, extra) in queries {
            // `"before": { "rename": [from, to] }`: the app renames a file
            // (Rename, its Undo or Redo) and tells the index, as the shell does.
            let mut extra = extra.clone();
            // `"lens"`: whose names to read (the filename lens unless said).
            let lens = extra
                .as_object_mut()
                .and_then(|o| o.remove("lens"))
                .map(|v| serde_json::from_value::<LensId>(v).expect("a lens"))
                .unwrap_or(LensId::Filename);
            let before = extra.as_object_mut().and_then(|o| o.remove("before"));
            if let Some(before) = before.as_ref().filter(|b| b.get("outside").is_some()) {
                // A folder made beside the indexed one, in nothing the index
                // holds, reported all the same.
                let name = before["outside"].as_str().unwrap();
                let folder = files.parent().unwrap().join(format!("srcfx-outside-{tag}"));
                std::fs::create_dir_all(&folder).unwrap();
                std::fs::write(folder.join(name), b"x").unwrap();
                let _: serde_json::Value = c
                    .call(
                        "index.touched",
                        serde_json::json!({ "paths": [folder.to_string_lossy()] }),
                    )
                    .await
                    .expect("index.touched");
            } else if let Some(before) = before
                .as_ref()
                .filter(|b| b.get("delete").is_some() || b.get("create").is_some())
            {
                // Build 7: what the app deletes, or brings back (Undo), it
                // tells the index at once (`index.touched`).
                // A folder goes whole; a file made in a folder brings the
                // folder back, and the folder is what the app reports.
                let path = if let Some(name) = before["delete"].as_str() {
                    let path = files.join(name);
                    if path.is_dir() {
                        std::fs::remove_dir_all(&path).expect("the delete on disk");
                    } else {
                        std::fs::remove_file(&path).expect("the delete on disk");
                    }
                    path
                } else {
                    let rel = before["create"].as_str().unwrap();
                    let path = files.join(rel);
                    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                    std::fs::write(&path, b"back").expect("the file back on disk");
                    files.join(rel.split('/').next().unwrap())
                };
                let _: serde_json::Value = c
                    .call(
                        "index.touched",
                        serde_json::json!({ "paths": [path.to_string_lossy()] }),
                    )
                    .await
                    .expect("index.touched");
            } else if let Some(before) = before {
                let pair = before["rename"]
                    .as_array()
                    .expect("before.rename: [from, to]");
                let from = files.join(pair[0].as_str().unwrap());
                let to = files.join(pair[1].as_str().unwrap());
                std::fs::rename(&from, &to).expect("the rename on disk");
                let _: serde_json::Value = c
                    .call(
                        "index.renamed",
                        serde_json::json!({ "items": [{
                            "from": from.to_string_lossy(),
                            "to": to.to_string_lossy(),
                        }] }),
                    )
                    .await
                    .expect("index.renamed");
            }
            let mut params = serde_json::json!({
                "source": source,
                "strict_everything": false,
                "natural_sort": true,
                "property_columns": [],
                "match_case": false,
                "whole_word": false,
                "match_path": false,
                "match_diacritics": false,
                "match_phonetic": false,
                "ignore_punctuation": false,
                "ignore_whitespace": false,
                "regex": false,
            });
            if let (Some(base), Some(more)) = (params.as_object_mut(), extra.as_object()) {
                for (key, value) in more {
                    base.insert(key.clone(), value.clone());
                }
            }
            let run: QueryRunHandle = c.call("query.run", params).await.expect("query.run");
            let deadline = Instant::now() + Duration::from_secs(30);
            let mut found = None;
            loop {
                let left = deadline.saturating_duration_since(Instant::now());
                let n = tokio::time::timeout(left, stream.next())
                    .await
                    .expect("no filename batch and done arrived")
                    .expect("the notification stream closed");
                let params = n.params.unwrap_or_default();
                if params["handle"] != run.handle.as_str() {
                    continue;
                }
                if n.method == "query:batch" {
                    let batch: QueryBatch = serde_json::from_value(params).unwrap();
                    if batch.lens == lens {
                        let mut v: Vec<String> = batch.hits.into_iter().map(|h| h.name).collect();
                        v.sort();
                        found = Some(v);
                    }
                } else if n.method == "query:done" {
                    let suggested = params["did_you_mean"]["query"].as_str().map(str::to_string);
                    answers.push((
                        found.take().expect("done came before the lens's batch"),
                        suggested,
                    ));
                    break;
                }
            }
        }
        answers
    });

    let _ = stop_tx.send(());
    daemon
        .join()
        .expect("daemon thread panicked")
        .expect("the daemon returned an error on shutdown");
    found
}

#[test]
fn a_folder_added_over_the_wire_is_found_by_name() {
    let files = files();
    let found = over_the_wire("name", files.path(), 4, false, &["srcfx-nested-file"]);
    assert_eq!(found, vec![vec!["srcfx-nested-file.txt".to_string()]]);
}

/// What the app itself renames (Rename, its Undo and Redo) is found by its
/// new name at once, with no live journal to see it: a portable copy, or a
/// user the volume journal is closed to, indexes by scans alone (TASK-031C,
/// 2026-11-17: the renamed file stayed under its old name until a rescan).
#[test]
fn a_rename_the_app_made_is_found_by_its_new_name() {
    let files = tempdir().unwrap();
    std::fs::write(files.path().join("srcfx-before-name.txt"), b"r").unwrap();
    let answers = answers_over_the_wire(
        "renamed",
        files.path(),
        2,
        &[
            ("srcfx-before-name", serde_json::json!({})),
            (
                "srcfx-after-name",
                serde_json::json!({ "before": {
                    "rename": ["srcfx-before-name.txt", "srcfx-after-name.txt"]
                } }),
            ),
            ("srcfx-before-name", serde_json::json!({})),
        ],
    );
    let found: Vec<Vec<String>> = answers.into_iter().map(|(names, _)| names).collect();
    assert_eq!(
        found,
        vec![
            vec!["srcfx-before-name.txt".to_string()],
            vec!["srcfx-after-name.txt".to_string()],
            vec![],
        ]
    );
}

/// "Did you mean" offers the person's own search with the typo mended,
/// never the kinds the app narrowed it to (Build 4 closeout's code review:
/// with Pictures on, accepting the suggestion for `rport` typed
/// `picture: report` into the search box).
#[test]
fn a_suggestion_mends_the_search_and_leaves_the_kinds_out() {
    let files = tempdir().unwrap();
    std::fs::write(files.path().join("report.txt"), b"r").unwrap();
    let answers = answers_over_the_wire(
        "suggest",
        files.path(),
        2,
        &[
            ("rport", serde_json::json!({})),
            ("rport", serde_json::json!({ "filter": "picture:" })),
        ],
    );
    assert_eq!(
        answers,
        vec![
            (vec![], Some("report".to_string())),
            (vec![], Some("report".to_string())),
        ]
    );
}

/// A PCM WAV of `seconds` of a 440 Hz tone, mono (the app leg's own, from
/// `scripts/lib/e2e-fixtures.mjs`).
fn wav(seconds: f64, rate: u32, bits: u16) -> Vec<u8> {
    let frames = (seconds * f64::from(rate)).round() as usize;
    let bytes = usize::from(bits / 8);
    let mut data = vec![0u8; frames * bytes];
    for i in 0..frames {
        let s = (2.0 * std::f64::consts::PI * 440.0 * i as f64 / f64::from(rate)).sin() * 0.5;
        if bits == 16 {
            let v = (s * 32767.0).round() as i16;
            data[i * 2..i * 2 + 2].copy_from_slice(&v.to_le_bytes());
        } else {
            data[i] = (128.0 + s * 127.0).round() as u8;
        }
    }
    let mut v = Vec::new();
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&(rate * bytes as u32).to_le_bytes());
    v.extend_from_slice(&(bytes as u16).to_le_bytes());
    v.extend_from_slice(&bits.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&(data.len() as u32).to_le_bytes());
    v.extend_from_slice(&data);
    v
}

/// An MP4 with a `moov` and no track at all, as the app leg writes it: a
/// video the audio analyser has nothing to decode in.
fn mp4_without_sound(seconds: u32) -> Vec<u8> {
    let boxed = |kind: &[u8; 4], payload: &[u8]| {
        let mut v = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend_from_slice(kind);
        v.extend_from_slice(payload);
        v
    };
    let mut mvhd = vec![0u8; 100];
    mvhd[12..16].copy_from_slice(&1000u32.to_be_bytes());
    mvhd[16..20].copy_from_slice(&(seconds * 1000).to_be_bytes());
    let mut v = boxed(b"ftyp", b"isom\0\0\0\0isommp42");
    v.extend(boxed(b"moov", &boxed(b"mvhd", &mvhd)));
    v
}

/// Build 4 (found by the app leg, 2026-11-17): `length:` found no sound at
/// all on the real app, though the analyser measures the leg's tone in
/// 70 ms. One file in scope it could not decode (a video with no sound
/// track) failed the whole query, and the failure read as "no matches".
/// The daemon's own path: the files scanned, then the query.
#[test]
fn the_audio_lens_answers_length_over_the_wire() {
    let files = tempdir().unwrap();
    std::fs::write(files.path().join("srcfx-tone-3s.wav"), wav(3.0, 44_100, 16)).unwrap();
    std::fs::write(
        files.path().join("srcfx-tone-long.wav"),
        wav(200.0, 8_000, 8),
    )
    .unwrap();
    std::fs::write(files.path().join("srcfx-clip.mp4"), mp4_without_sound(12)).unwrap();
    let found = over_the_wire(
        "audio",
        files.path(),
        4,
        false,
        &["srcfx length:>3:00", "srcfx length:<0:10"],
    );
    assert_eq!(
        found,
        vec![
            vec!["srcfx-tone-long.wav".to_string()],
            vec!["srcfx-tone-3s.wav".to_string()],
        ]
    );
}

/// Build 5, TASK-014/015 (found by the app leg): `broken-link:` found no
/// launcher whose program is gone, and `signature:unsigned` no unsigned
/// program, though the property lens reads both from the file.
#[test]
fn broken_link_and_unsigned_answer_over_the_wire() {
    let files = tempdir().unwrap();
    let gone = files.path().join("srcfx-gone").join("tool.exe");
    std::fs::write(
        files.path().join("srcfx-old-launcher.desktop"),
        format!(
            "[Desktop Entry]\nType=Application\nName=Old tool\nExec={}\n",
            gone.display()
        ),
    )
    .unwrap();
    // A program's headers, no certificate table.
    let mut pe = vec![0u8; 0x80 + 24 + 240];
    pe[0..2].copy_from_slice(b"MZ");
    pe[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
    pe[0x80..0x84].copy_from_slice(b"PE\0\0");
    pe[0x84..0x86].copy_from_slice(&0xAA64u16.to_le_bytes());
    pe[0x94..0x96].copy_from_slice(&240u16.to_le_bytes());
    pe[0x98..0x9A].copy_from_slice(&0x20Bu16.to_le_bytes());
    std::fs::write(files.path().join("srcfx-arm-tool.exe"), pe).unwrap();
    let found = over_the_wire(
        "links",
        files.path(),
        2,
        false,
        &[
            "srcfx broken-link:",
            "srcfx signature:unsigned",
            "srcfx binary-type:arm64",
        ],
    );
    assert_eq!(
        found,
        vec![
            vec!["srcfx-old-launcher.desktop".to_string()],
            vec!["srcfx-arm-tool.exe".to_string()],
            vec!["srcfx-arm-tool.exe".to_string()],
        ]
    );
}

/// Search › Enable Regex (found 2026-11-17 by the app leg): the toggle sent
/// nothing, so the search stayed literal. Sent as `regex`, the whole search
/// is one pattern over the name.
#[test]
fn enable_regex_reads_the_search_as_a_pattern_over_the_wire() {
    let files = files();
    let on = over_the_wire(
        "regex-on",
        files.path(),
        4,
        true,
        &["srcfx-no.es-alpha", "regex:^srcfx-n"],
    );
    assert_eq!(
        on,
        vec![
            vec!["srcfx-notes-alpha.txt".to_string()],
            vec![
                "srcfx-nested-file.txt".to_string(),
                "srcfx-notes-alpha.txt".to_string()
            ],
        ]
    );
    let off = over_the_wire("regex-off", files.path(), 4, false, &["srcfx-no.es-alpha"]);
    assert_eq!(off, vec![Vec::<String>::new()]);
}

/// Search › Match Diacritics off, on, then off again, the same search each
/// time (found 2026-11-17 by the app leg: off again found nothing, though
/// the first off found the file).
#[test]
fn match_diacritics_off_again_finds_what_it_first_found() {
    let files = files();
    let off = serde_json::json!({ "match_diacritics": false });
    let on = serde_json::json!({ "match_diacritics": true });
    let found = over_the_wire_each(
        "diacritics",
        files.path(),
        4,
        &[
            ("srcfx-nötes", off.clone()),
            ("srcfx-nötes", on),
            ("srcfx-nötes", off),
        ],
    );
    let notes = vec!["srcfx-notes-alpha.txt".to_string()];
    assert_eq!(found, vec![notes.clone(), Vec::new(), notes]);
}

/// The kinds cross apart from the search (found 2026-11-17 by /simplify:
/// glued into the source, Enable Regex read the kinds as part of the
/// pattern, and an empty search under a kind failed to parse).
#[test]
fn the_kinds_narrow_a_regex_search_without_joining_its_pattern() {
    let files = tempdir().unwrap();
    for name in [
        "srcfx-wide-photo.png",
        "srcfx-tall-photo.png",
        "srcfx-notes-alpha.txt",
    ] {
        std::fs::write(files.path().join(name), b"x").unwrap();
    }
    let photos = vec![
        "srcfx-tall-photo.png".to_string(),
        "srcfx-wide-photo.png".to_string(),
    ];
    let found = over_the_wire_each(
        "kinds",
        files.path(),
        3,
        &[
            (
                "srcfx-.*-photo",
                serde_json::json!({ "regex": true, "filter": "picture:" }),
            ),
            ("", serde_json::json!({ "filter": "picture:" })),
            ("srcfx-n.*", serde_json::json!({ "regex": true })),
        ],
    );
    assert_eq!(
        found,
        vec![
            photos.clone(),
            photos,
            vec!["srcfx-notes-alpha.txt".to_string()]
        ]
    );
}

/// Build 6, TASK-034 (SRC-N16): a song's tags answer `artist:`, `album:`,
/// `title:`, `genre:`, `year:` and `track:` over the wire, from an MP3's
/// ID3v2 tag, as the app's search sends them.
#[test]
fn music_tags_answer_over_the_wire() {
    fn frame(id: &[u8; 4], text: &str) -> Vec<u8> {
        let mut body = vec![0u8];
        body.extend_from_slice(text.as_bytes());
        let mut f = id.to_vec();
        f.extend_from_slice(&(body.len() as u32).to_be_bytes());
        f.extend_from_slice(&[0, 0]);
        f.extend(body);
        f
    }
    let tag: Vec<u8> = [
        frame(b"TPE1", "Ada Lovelace"),
        frame(b"TALB", "Analytical"),
        frame(b"TIT2", "Note G"),
        frame(b"TCON", "Electronic"),
        frame(b"TYER", "1843"),
        frame(b"TRCK", "7/12"),
    ]
    .concat();
    let n = tag.len() as u32;
    let mut mp3 = b"ID3\x03\x00\x00".to_vec();
    mp3.extend_from_slice(&[
        (n >> 21) as u8 & 0x7f,
        (n >> 14) as u8 & 0x7f,
        (n >> 7) as u8 & 0x7f,
        n as u8 & 0x7f,
    ]);
    mp3.extend(tag);
    for _ in 0..4 {
        let mut f = vec![0u8; 417];
        f[..4].copy_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
        mp3.extend(f);
    }
    let files = tempdir().unwrap();
    std::fs::write(files.path().join("srcfx-note-g.mp3"), mp3).unwrap();
    std::fs::write(files.path().join("srcfx-untagged.txt"), b"no tags here").unwrap();
    let found = over_the_wire(
        "music",
        files.path(),
        2,
        false,
        &[
            "srcfx artist:lovelace",
            "srcfx album:analytical",
            "srcfx title:\"note g\"",
            "srcfx genre:electronic",
            "srcfx year:1843",
            "srcfx track:>5",
            "srcfx artist:babbage",
        ],
    );
    let song = vec!["srcfx-note-g.mp3".to_string()];
    assert_eq!(
        found,
        vec![
            song.clone(),
            song.clone(),
            song.clone(),
            song.clone(),
            song.clone(),
            song,
            vec![]
        ]
    );
}

/// Build 6, TASK-036A: what the audio lens measures and the header states,
/// searched: `channels:` and `peak:` from the lens, `bit-depth:` from the
/// header. The 3 s tone is mono, 16-bit, at half scale: about -6 dBFS.
#[test]
fn peak_channels_and_bit_depth_answer_over_the_wire() {
    let files = tempdir().unwrap();
    std::fs::write(files.path().join("srcfx-tone-3s.wav"), wav(3.0, 44_100, 16)).unwrap();
    std::fs::write(files.path().join("srcfx-notes.txt"), b"no sound here").unwrap();
    let found = over_the_wire(
        "peak",
        files.path(),
        2,
        false,
        &[
            "srcfx channels:1",
            "srcfx channels:2",
            "srcfx peak:<-3",
            "srcfx peak:>-3",
            "srcfx bit-depth:16",
            "srcfx bit-depth:24",
        ],
    );
    let tone = vec!["srcfx-tone-3s.wav".to_string()];
    assert_eq!(
        found,
        vec![tone.clone(), vec![], tone.clone(), vec![], tone, vec![]]
    );
}

/// Build 6, TASK-036B (SRC-N16B): a sample pack's own chunks answer
/// `loop:`, `root-note:`, `tempo:` and `beats:` over the wire: a looped
/// pad (`smpl` with one loop, middle C; `acid` at 128 BPM over 8 beats)
/// and a one-shot (`acid` with its one-shot flag).
#[test]
fn sample_pack_chunks_answer_over_the_wire() {
    fn with_chunks(mut bytes: Vec<u8>, chunks: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
        for (id, body) in chunks {
            bytes.extend_from_slice(*id);
            bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
            bytes.extend_from_slice(body);
        }
        let riff = (bytes.len() - 8) as u32;
        bytes[4..8].copy_from_slice(&riff.to_le_bytes());
        bytes
    }
    fn acid(flags: u32, root: u16, beats: u32, tempo: f32) -> Vec<u8> {
        let mut b = flags.to_le_bytes().to_vec();
        b.extend_from_slice(&root.to_le_bytes());
        b.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
        b.extend_from_slice(&beats.to_le_bytes());
        b.extend_from_slice(&[4, 0, 4, 0]);
        b.extend_from_slice(&tempo.to_le_bytes());
        b
    }
    let mut smpl = Vec::new();
    for field in [0u32, 0, 22_675, 60, 0, 0, 0, 1, 0] {
        smpl.extend_from_slice(&field.to_le_bytes());
    }
    smpl.extend_from_slice(&[0u8; 24]);
    let files = tempdir().unwrap();
    std::fs::write(
        files.path().join("srcfx-pad-loop.wav"),
        with_chunks(
            wav(1.0, 44_100, 16),
            &[(b"smpl", smpl), (b"acid", acid(0x02, 60, 8, 128.0))],
        ),
    )
    .unwrap();
    std::fs::write(
        files.path().join("srcfx-kick.wav"),
        with_chunks(wav(0.5, 44_100, 16), &[(b"acid", acid(0x01, 0, 1, 0.0))]),
    )
    .unwrap();
    let found = over_the_wire(
        "sample-pack",
        files.path(),
        2,
        false,
        &[
            "srcfx loop:yes",
            "srcfx loop:no",
            "srcfx root-note:c4",
            "srcfx tempo:128",
            "srcfx beats:>4",
        ],
    );
    let pad = vec!["srcfx-pad-loop.wav".to_string()];
    assert_eq!(
        found,
        vec![
            pad.clone(),
            vec!["srcfx-kick.wav".to_string()],
            pad.clone(),
            pad.clone(),
            pad
        ]
    );
}

/// SRC-N22 (Build 7, TASK-039): `dupe:content` over the wire. Two copies
/// of a picture under different names group by their bytes; a third the
/// same size, apart only past its first 64 KiB, does not. Without the
/// daemon's content hashes the search would fail and find nothing.
#[test]
fn content_duplicates_answer_over_the_wire() {
    let files = tempdir().unwrap();
    let photo: Vec<u8> = (0..150_000u32).map(|i| (i % 241) as u8).collect();
    let mut apart = photo.clone();
    *apart.last_mut().unwrap() ^= 1;
    std::fs::write(files.path().join("srcfx-holiday.jpg"), &photo).unwrap();
    std::fs::write(files.path().join("srcfx-IMG_0042 (copy).jpg"), &photo).unwrap();
    std::fs::write(files.path().join("srcfx-edited.jpg"), &apart).unwrap();
    let mut found = over_the_wire(
        "content-dupes",
        files.path(),
        3,
        false,
        &["srcfx dupe:content"],
    );
    found[0].sort();
    assert_eq!(
        found,
        vec![vec![
            "srcfx-IMG_0042 (copy).jpg".to_string(),
            "srcfx-holiday.jpg".to_string()
        ]]
    );
}

/// Build 7 (TASK-040): the similarity lens over the wire. A typo the
/// filename lens finds nothing for is found by the Similarity lens; a
/// name the filename lens already shows is not offered again; a stranger
/// never; and `similar:` answers in the filename lens. The correction
/// for a search that found nothing is still offered (the suggestion test
/// above), the Similarity lens's names not being a find.
#[test]
fn the_similarity_lens_answers_over_the_wire() {
    let files = tempdir().unwrap();
    for name in [
        "srcfx-report-final.txt",
        "srcfx-weekly-report-final.txt",
        "srcfx-budget.txt",
    ] {
        std::fs::write(files.path().join(name), b"x").unwrap();
    }
    let similarity = serde_json::json!({ "lens": "similarity" });
    let found = over_the_wire_each(
        "similarity",
        files.path(),
        3,
        &[
            ("srcfx-report-fnial", serde_json::json!({})),
            ("srcfx-report-fnial", similarity.clone()),
            ("srcfx-report-final", similarity),
            ("similar:srcfx-report-fnial", serde_json::json!({})),
        ],
    );
    let both = vec![
        "srcfx-report-final.txt".to_string(),
        "srcfx-weekly-report-final.txt".to_string(),
    ];
    assert_eq!(
        found[0],
        Vec::<String>::new(),
        "the typo finds nothing by name"
    );
    assert_eq!(found[1], both, "but something like it");
    assert_eq!(
        found[2],
        vec!["srcfx-weekly-report-final.txt".to_string()],
        "a near name the filename lens does not show, never one it does"
    );
    assert_eq!(found[3], both);
}

/// Build 7 (TASK-041A): what the app deletes leaves the results at once,
/// and what Undo brings back returns, without a scan and without a live
/// journal (`index.touched`).
#[test]
fn a_delete_and_its_undo_reach_the_index_at_once() {
    let files = tempdir().unwrap();
    std::fs::write(files.path().join("srcfx-going.txt"), b"x").unwrap();
    std::fs::write(files.path().join("srcfx-staying.txt"), b"x").unwrap();
    let found = over_the_wire_each(
        "touched",
        files.path(),
        2,
        &[
            ("srcfx-going", serde_json::json!({})),
            (
                "srcfx-going",
                serde_json::json!({ "before": { "delete": "srcfx-going.txt" } }),
            ),
            (
                "srcfx-going",
                serde_json::json!({ "before": { "create": "srcfx-going.txt" } }),
            ),
            ("srcfx-staying", serde_json::json!({})),
        ],
    );
    let going = vec!["srcfx-going.txt".to_string()];
    assert_eq!(
        found,
        vec![
            going.clone(),
            Vec::new(),
            going,
            vec!["srcfx-staying.txt".to_string()]
        ]
    );
}

/// Build 7, the closeout's review: a folder deleted takes what is in it
/// out of the results, and a folder brought back brings what is in it
/// (a folder's own row alone said nothing of its files).
#[test]
fn a_folder_deleted_and_brought_back_takes_and_brings_its_files() {
    let files = tempdir().unwrap();
    std::fs::create_dir(files.path().join("srcfx-folder")).unwrap();
    std::fs::write(
        files.path().join("srcfx-folder").join("srcfx-inner.txt"),
        b"x",
    )
    .unwrap();
    let found = over_the_wire_each(
        "touched-folder",
        files.path(),
        2,
        &[
            ("srcfx-inner", serde_json::json!({})),
            (
                "srcfx-inner",
                serde_json::json!({ "before": { "delete": "srcfx-folder" } }),
            ),
            (
                "srcfx-inner",
                serde_json::json!({ "before": { "create": "srcfx-folder/srcfx-inner.txt" } }),
            ),
        ],
    );
    let inner = vec!["srcfx-inner.txt".to_string()];
    assert_eq!(found, vec![inner.clone(), Vec::new(), inner]);
}

/// Build 7, the closeout's security review: `index.touched` adds only what
/// is in a folder the index already holds. The app reports only its own
/// search results; a client that named `C:\` would otherwise have the whole
/// drive walked into the index.
#[test]
fn touched_adds_nothing_outside_what_the_index_holds() {
    let files = tempdir().unwrap();
    std::fs::write(files.path().join("srcfx-here.txt"), b"x").unwrap();
    let found = over_the_wire_each(
        "touched-outside",
        files.path(),
        1,
        &[(
            "srcfx-stranger",
            serde_json::json!({ "before": { "outside": "srcfx-stranger.txt" } }),
        )],
    );
    let _ = std::fs::remove_dir_all(
        files
            .path()
            .parent()
            .unwrap()
            .join("srcfx-outside-touched-outside"),
    );
    assert_eq!(found, vec![Vec::<String>::new()]);
}
