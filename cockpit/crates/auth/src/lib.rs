use std::path::Path;

use anyhow::Context;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenFile {
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_in: Option<i64>,
    pub expires_at_ms: Option<i64>,
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

pub fn load_token_file(path: impl AsRef<Path>) -> anyhow::Result<TokenFile> {
    let path = path.as_ref();
    let txt = std::fs::read_to_string(path).with_context(|| format!("read token file: {path:?}"))?;
    let tf: TokenFile = serde_json::from_str(&txt).with_context(|| format!("parse token file: {path:?}"))?;
    Ok(tf)
}
