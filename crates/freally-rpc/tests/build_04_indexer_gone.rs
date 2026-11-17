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
