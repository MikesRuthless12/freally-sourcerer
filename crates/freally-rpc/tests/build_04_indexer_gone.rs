//! Build 4 (found 2026-11-17 on the app leg's release app): the indexer was
//! ended (its console window closed), and the app stopped responding for
//! good. The reader saw the end and answered every request then waiting; the
//! next request was written into the closed pipe, the write failed, and
//! nothing ever answered it. The app asks from its window's own thread, so
//! the window hung on that answer. Pinned: once the connection is gone, every
//! request is answered, at once, with the transport's end.

use std::time::Duration;

use freally_rpc::{ClientHandle, RpcError};
use serde_json::Value;

async fn answered(client: &ClientHandle) -> Result<Value, RpcError> {
    tokio::time::timeout(
        Duration::from_secs(5),
        client.call_raw("index.state", Value::Null),
    )
    .await
    .expect("the request was left waiting for an answer that never comes")
}

#[tokio::test]
async fn a_request_after_the_indexer_is_gone_is_answered() {
    let (ours, theirs) = tokio::io::duplex(64 * 1024);
    let client = ClientHandle::from_stream(ours);
    drop(theirs);
    // The reader sees the end first, as the app's did.
    tokio::time::sleep(Duration::from_millis(50)).await;
    for _ in 0..3 {
        assert!(answered(&client).await.is_err());
    }
}

#[tokio::test]
async fn a_request_waiting_when_the_indexer_goes_is_answered() {
    let (ours, theirs) = tokio::io::duplex(64 * 1024);
    let client = ClientHandle::from_stream(ours);
    let waiting = {
        let client = client.clone();
        tokio::spawn(async move { answered(&client).await })
    };
    tokio::time::sleep(Duration::from_millis(50)).await;
    drop(theirs);
    assert!(waiting.await.expect("the request's task").is_err());
    assert!(answered(&client).await.is_err());
}

/// The app starts its indexer again when it goes (TASK-031C, found 2026-11-17: it never did, and
/// every search failed until the app was restarted), and it can only do that if it hears the end:
/// `closed` resolves when the connection ends, and not before.
#[tokio::test]
async fn the_end_of_the_connection_is_heard() {
    let (ours, theirs) = tokio::io::duplex(64 * 1024);
    let client = ClientHandle::from_stream(ours);
    let early = tokio::time::timeout(Duration::from_millis(200), client.closed()).await;
    assert!(early.is_err(), "closed before the indexer went");
    drop(theirs);
    tokio::time::timeout(Duration::from_secs(5), client.closed())
        .await
        .expect("the end of the connection was never heard");
    // …and heard again by any later listener: it is a state, not a moment.
    tokio::time::timeout(Duration::from_secs(1), client.clone().closed())
        .await
        .expect("a later listener missed the end");
}

/// Gemini's review, B-15 (2026-12-01): the notifications' channel lives as
/// long as the handle, so a search or the TUI waiting on the next
/// notification waited for good when the indexer went mid-query. The stream
/// itself ends with the connection now.
#[tokio::test]
async fn a_notification_stream_ends_when_the_indexer_goes() {
    let (ours, theirs) = tokio::io::duplex(64 * 1024);
    let client = ClientHandle::from_stream(ours);
    let mut notes = client.notifications();
    drop(theirs);
    let next = tokio::time::timeout(Duration::from_secs(5), notes.next())
        .await
        .expect("the stream outlived the connection");
    assert!(next.is_none());
    // The handle is alive all along.
    drop(client);
}
