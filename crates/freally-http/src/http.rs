//! Just enough HTTP/1.1 for one request and one answer on a connection, each bounded.
//! The parsing is httparse's; the limits are here.

use tokio::io::{AsyncRead, AsyncReadExt};

/// The request line and its headers, at most.
pub(crate) const MAX_HEAD: usize = 8 * 1024;
/// A request's body, at most: a search is a few words.
pub(crate) const MAX_BODY: usize = 16 * 1024;
/// An answer's size, at most, as the client reads it (a thousand rows of long paths).
pub(crate) const MAX_ANSWER: usize = 8 * 1024 * 1024;
const MAX_HEADERS: usize = 32;

#[derive(Debug)]
pub(crate) struct Request {
    pub method: String,
    pub path: String,
    /// The bearer token, when the request carried one.
    pub token: Option<String>,
    pub body: Vec<u8>,
}

#[derive(Debug)]
pub(crate) enum ReadError {
    /// Larger than the limits allow (413).
    TooLarge,
    /// Not a request this server reads (400): no length for a body, chunked, broken.
    Malformed,
    /// The peer went away, or the read failed.
    Gone,
}

pub(crate) async fn read_request<R: AsyncRead + Unpin>(r: &mut R) -> Result<Request, ReadError> {
    let mut buf: Vec<u8> = Vec::with_capacity(1024);
    let mut chunk = [0u8; 2048];
    let (head_len, method, path, token, length) = loop {
        let n = r.read(&mut chunk).await.map_err(|_| ReadError::Gone)?;
        if n == 0 {
            return Err(ReadError::Gone);
        }
        buf.extend_from_slice(&chunk[..n]);
        let mut headers = [httparse::EMPTY_HEADER; MAX_HEADERS];
        let mut req = httparse::Request::new(&mut headers);
        match req.parse(&buf) {
            Ok(httparse::Status::Complete(head_len)) => {
                let mut token = None;
                let mut length: Option<usize> = None;
                for h in req.headers.iter() {
                    if h.name.eq_ignore_ascii_case("transfer-encoding") {
                        return Err(ReadError::Malformed);
                    }
                    if h.name.eq_ignore_ascii_case("content-length") {
                        let value =
                            std::str::from_utf8(h.value).map_err(|_| ReadError::Malformed)?;
                        let n: usize = value.trim().parse().map_err(|_| ReadError::Malformed)?;
                        if length.is_some_and(|m| m != n) {
                            return Err(ReadError::Malformed);
                        }
                        length = Some(n);
                    }
                    if h.name.eq_ignore_ascii_case("authorization") {
                        token = bearer(h.value);
                    }
                }
                let method = req.method.unwrap_or_default().to_string();
                let path = req.path.unwrap_or_default().to_string();
                break (head_len, method, path, token, length.unwrap_or(0));
            }
            Ok(httparse::Status::Partial) if buf.len() > MAX_HEAD => {
                return Err(ReadError::TooLarge);
            }
            Ok(httparse::Status::Partial) => continue,
            Err(httparse::Error::TooManyHeaders) => return Err(ReadError::TooLarge),
            Err(_) => return Err(ReadError::Malformed),
        }
    };
    if head_len > MAX_HEAD || length > MAX_BODY {
        return Err(ReadError::TooLarge);
    }
    let mut body = buf.split_off(head_len);
    if body.len() > length {
        // More than it said it would send: nothing past one request is read.
        return Err(ReadError::Malformed);
    }
    while body.len() < length {
        let n = r.read(&mut chunk).await.map_err(|_| ReadError::Gone)?;
        if n == 0 {
            return Err(ReadError::Gone);
        }
        body.extend_from_slice(&chunk[..n]);
        if body.len() > length {
            return Err(ReadError::Malformed);
        }
    }
    Ok(Request {
        method,
        path,
        token,
        body,
    })
}

/// `Bearer <token>`, its scheme in any case.
fn bearer(value: &[u8]) -> Option<String> {
    let value = std::str::from_utf8(value).ok()?.trim();
    let (scheme, token) = value.split_once(' ')?;
    scheme
        .eq_ignore_ascii_case("bearer")
        .then(|| token.trim().to_string())
        .filter(|t| !t.is_empty())
}

/// A whole answer: JSON, its length said, the connection closed after it.
pub(crate) fn response(status: u16, body: &serde_json::Value) -> Vec<u8> {
    let body = body.to_string();
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        429 => "Too Many Requests",
        503 => "Service Unavailable",
        _ => "Internal Server Error",
    };
    let challenge = if status == 401 {
        "WWW-Authenticate: Bearer\r\n"
    } else {
        ""
    };
    format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         Content-Length: {}\r\n\
         Cache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\n\
         {challenge}\
         Connection: close\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

/// The request the client sends.
pub(crate) fn request(method: &str, path: &str, token: &str, body: &[u8]) -> Vec<u8> {
    let mut out = format!(
        "{method} {path} HTTP/1.1\r\n\
         Host: {}\r\n\
         Authorization: Bearer {token}\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n",
        crate::identity::NAME,
        body.len()
    )
    .into_bytes();
    out.extend_from_slice(body);
    out
}

/// An answer's status and body, as the client reads them.
pub(crate) fn parse_response(bytes: &[u8]) -> Option<(u16, &[u8])> {
    let mut headers = [httparse::EMPTY_HEADER; MAX_HEADERS];
    let mut res = httparse::Response::new(&mut headers);
    let httparse::Status::Complete(head_len) = res.parse(bytes).ok()? else {
        return None;
    };
    let status = res.code?;
    let body = &bytes[head_len..];
    let length = res
        .headers
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case("content-length"))
        .and_then(|h| {
            std::str::from_utf8(h.value)
                .ok()?
                .trim()
                .parse::<usize>()
                .ok()
        });
    match length {
        Some(n) if n <= body.len() => Some((status, &body[..n])),
        Some(_) => None,
        None => Some((status, body)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn read(bytes: &[u8]) -> Result<Request, ReadError> {
        let mut r = bytes;
        read_request(&mut r).await
    }

    #[tokio::test]
    async fn a_search_is_read_whole() {
        let wire = request("POST", "/v1/search", "abc123", br#"{"query":"report"}"#);
        let req = read(&wire).await.unwrap();
        assert_eq!(req.method, "POST");
        assert_eq!(req.path, "/v1/search");
        assert_eq!(req.token.as_deref(), Some("abc123"));
        assert_eq!(req.body, br#"{"query":"report"}"#);
    }

    #[tokio::test]
    async fn the_token_is_read_whatever_the_scheme_s_case() {
        let req = read(b"GET /v1/hello HTTP/1.1\r\nauthorization: bEaReR  xyz \r\n\r\n")
            .await
            .unwrap();
        assert_eq!(req.token.as_deref(), Some("xyz"));
        let req = read(b"GET /v1/hello HTTP/1.1\r\nAuthorization: Basic eHl6\r\n\r\n")
            .await
            .unwrap();
        assert_eq!(req.token, None, "only a bearer token is a token");
    }

    #[tokio::test]
    async fn what_is_too_large_is_refused() {
        let mut head = b"GET / HTTP/1.1\r\n".to_vec();
        while head.len() <= MAX_HEAD {
            head.extend_from_slice(
                b"X-Pad: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\r\n",
            );
        }
        assert!(matches!(read(&head).await, Err(ReadError::TooLarge)));

        let big = format!(
            "POST /v1/search HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY + 1
        );
        assert!(matches!(
            read(big.as_bytes()).await,
            Err(ReadError::TooLarge)
        ));

        let mut many = b"GET / HTTP/1.1\r\n".to_vec();
        for i in 0..=MAX_HEADERS {
            many.extend_from_slice(format!("X-{i}: 1\r\n").as_bytes());
        }
        many.extend_from_slice(b"\r\n");
        assert!(matches!(read(&many).await, Err(ReadError::TooLarge)));
    }

    #[tokio::test]
    async fn what_this_server_does_not_read_is_malformed() {
        let chunked = b"POST /v1/search HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n";
        assert!(matches!(read(chunked).await, Err(ReadError::Malformed)));
        let two_lengths = b"POST / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\nab";
        assert!(matches!(read(two_lengths).await, Err(ReadError::Malformed)));
        let past_its_length = b"POST / HTTP/1.1\r\nContent-Length: 1\r\n\r\nabc";
        assert!(matches!(
            read(past_its_length).await,
            Err(ReadError::Malformed)
        ));
        assert!(matches!(
            read(b"\x16\x03\x01garbage\r\n\r\n").await,
            Err(ReadError::Malformed)
        ));
    }

    #[tokio::test]
    async fn a_request_cut_short_is_gone() {
        assert!(matches!(
            read(b"GET / HTTP/1.1\r\n").await,
            Err(ReadError::Gone)
        ));
        let short = b"POST / HTTP/1.1\r\nContent-Length: 10\r\n\r\nabc";
        assert!(matches!(read(short).await, Err(ReadError::Gone)));
    }

    #[test]
    fn an_answer_says_its_length_and_closes() {
        let wire = response(401, &serde_json::json!({"error": "token"}));
        let text = String::from_utf8(wire.clone()).unwrap();
        assert!(text.starts_with("HTTP/1.1 401 Unauthorized\r\n"), "{text}");
        assert!(text.contains("Connection: close\r\n"));
        assert!(text.contains("WWW-Authenticate: Bearer\r\n"));
        let (status, body) = parse_response(&wire).unwrap();
        assert_eq!(status, 401);
        assert_eq!(body, br#"{"error":"token"}"#);
    }
}
