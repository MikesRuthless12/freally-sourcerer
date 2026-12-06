//! What the server and its client say to each other.

use serde::{Deserialize, Serialize};

/// Who answers: shown on the other PC once it has connected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub product: String,
    pub version: String,
    /// The PC's name, as its owner called it.
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    /// How many rows at most; the server caps it ([`SearchRequest::MAX_LIMIT`]).
    #[serde(default = "SearchRequest::default_limit")]
    pub limit: u32,
}

impl SearchRequest {
    pub const MAX_LIMIT: u32 = 1000;
    pub const MAX_QUERY: usize = 4096;

    fn default_limit() -> u32 {
        200
    }
}

/// One file or folder, as the index shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub modified_ms: u64,
    pub folder: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchResponse {
    pub rows: Vec<Row>,
    /// More matched than the limit let through.
    pub truncated: bool,
}
