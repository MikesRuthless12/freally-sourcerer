//! The server and its client together, over a real TLS connection on this PC's loopback
//! (a private address, so let in).

use std::sync::{Arc, Mutex};

use freally_http::{
    BoxFuture, ClientError, Hello, Identity, Refusal, Remote, Row, SearchRequest, SearchResponse,
    Searcher, ServerOptions, fingerprint_of, hash_token, hello, new_token, search, start,
};

struct Fake {
    token_hash: Mutex<Option<String>>,
    privacy: bool,
    /// The limit each search was given, as the server passed it on.
    limits: Mutex<Vec<u32>>,
}

impl Searcher for Fake {
    fn hello(&self) -> Hello {
        Hello {
            product: "Freally Sourcerer".into(),
            version: "0.33.0".into(),
            name: "DESK".into(),
        }
    }

    fn token_hash(&self) -> BoxFuture<'_, Option<String>> {
        Box::pin(async move { self.token_hash.lock().unwrap().clone() })
    }

    fn search(&self, request: SearchRequest) -> BoxFuture<'_, Result<SearchResponse, Refusal>> {
        Box::pin(async move {
            self.limits.lock().unwrap().push(request.limit);
            if self.privacy {
                return Err(Refusal::Privacy);
            }
            if request.query == "bad(" {
                return Err(Refusal::BadQuery("query did not parse".into()));
            }
            Ok(SearchResponse {
                rows: vec![Row {
                    name: format!("{}.txt", request.query),
                    path: format!(r"C:\Docs\{}.txt", request.query),
                    size: 12,
                    modified_ms: 1_700_000_000_000,
                    folder: false,
                }],
                truncated: false,
            })
        })
    }
}

struct Setup {
    server: freally_http::Running,
    remote: Remote,
    fake: Arc<Fake>,
    _dir: tempfile::TempDir,
}

async fn setup(privacy: bool) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let identity = Identity::load_or_create(dir.path()).unwrap();
    let fp = identity.fingerprint();
    let token = new_token();
    let fake = Arc::new(Fake {
        token_hash: Mutex::new(Some(hash_token(&token))),
        privacy,
        limits: Mutex::new(Vec::new()),
    });
    let server = start(
        ServerOptions {
            bind: "127.0.0.1:0".parse().unwrap(),
            identity,
        },
        fake.clone(),
    )
    .await
    .unwrap();
    let remote = Remote {
        address: server.local_addr().to_string(),
        token,
        fingerprint: fp,
    };
    Setup {
        server,
        remote,
        fake,
        _dir: dir,
    }
}

fn ask(query: &str, limit: u32) -> SearchRequest {
    SearchRequest {
        query: query.into(),
        limit,
    }
}

#[tokio::test]
async fn the_right_token_and_certificate_get_answers() {
    let s = setup(false).await;
    assert_eq!(
        fingerprint_of(&s.remote.address).await.unwrap(),
        s.remote.fingerprint
    );
    assert_eq!(hello(&s.remote).await.unwrap().name, "DESK");
    let found = search(&s.remote, &ask("report", 50)).await.unwrap();
    assert_eq!(found.rows[0].name, "report.txt");
    // The server caps what is asked of the index.
    search(&s.remote, &ask("x", 1_000_000)).await.unwrap();
    search(&s.remote, &ask("x", 0)).await.unwrap();
    assert_eq!(
        *s.fake.limits.lock().unwrap(),
        [50, SearchRequest::MAX_LIMIT, 1]
    );
    s.server.stop().await;
}

#[tokio::test]
async fn a_wrong_token_is_refused_and_ten_hold_the_address_back() {
    let s = setup(false).await;
    let wrong = Remote {
        token: new_token(),
        ..s.remote.clone()
    };
    for _ in 0..10 {
        assert!(matches!(
            hello(&wrong).await,
            Err(ClientError::Unauthorized)
        ));
    }
    assert!(
        matches!(hello(&s.remote).await, Err(ClientError::TooManyTries)),
        "held back, even with the right token, for the rest of the minute"
    );
    assert!(
        s.fake.limits.lock().unwrap().is_empty(),
        "nothing reached the index"
    );
}

#[tokio::test]
async fn a_new_token_works_at_once_and_the_old_one_stops() {
    let s = setup(false).await;
    let fresh = new_token();
    *s.fake.token_hash.lock().unwrap() = Some(hash_token(&fresh));
    assert!(matches!(
        hello(&s.remote).await,
        Err(ClientError::Unauthorized)
    ));
    let renewed = Remote {
        token: fresh,
        ..s.remote.clone()
    };
    hello(&renewed).await.unwrap();
    *s.fake.token_hash.lock().unwrap() = None;
    assert!(
        matches!(
            hello(&renewed).await,
            Err(ClientError::Refused { status: 503, .. })
        ),
        "no token kept: no one gets in"
    );
}

#[tokio::test]
async fn another_certificate_is_never_trusted() {
    let s = setup(false).await;
    let other_dir = tempfile::tempdir().unwrap();
    let other = Identity::load_or_create(other_dir.path())
        .unwrap()
        .fingerprint();
    let pinned_elsewhere = Remote {
        fingerprint: other.clone(),
        ..s.remote.clone()
    };
    match hello(&pinned_elsewhere).await {
        Err(ClientError::CertificateChanged { expected, found }) => {
            assert_eq!(expected, other);
            assert_eq!(found, s.remote.fingerprint);
        }
        other => panic!("trusted a certificate it was not shown: {other:?}"),
    }
}

#[tokio::test]
async fn what_the_index_refuses_is_said() {
    let s = setup(false).await;
    match search(&s.remote, &ask("bad(", 10)).await {
        Err(ClientError::Refused {
            status: 400,
            message,
        }) => assert!(message.contains("parse"), "{message}"),
        other => panic!("{other:?}"),
    }
    let long = "x".repeat(SearchRequest::MAX_QUERY + 1);
    assert!(matches!(
        search(&s.remote, &ask(&long, 10)).await,
        Err(ClientError::Refused { status: 400, .. })
    ));
    let private = setup(true).await;
    assert!(matches!(
        search(&private.remote, &ask("x", 10)).await,
        Err(ClientError::Refused { status: 403, .. })
    ));
}

#[tokio::test]
async fn stopped_it_listens_no_more() {
    let s = setup(false).await;
    let address = s.remote.address.clone();
    s.server.stop().await;
    assert!(matches!(
        fingerprint_of(&address).await,
        Err(ClientError::Connect(_)) | Err(ClientError::Timeout)
    ));
}
