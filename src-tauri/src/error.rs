use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct VaultError {
    code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

impl From<&'static str> for VaultError {
    fn from(code: &'static str) -> Self {
        Self { code, detail: None }
    }
}

impl From<rusqlite::Error> for VaultError {
    fn from(error: rusqlite::Error) -> Self {
        Self {
            code: "database",
            detail: Some(error.to_string()),
        }
    }
}

pub type VaultResult<T> = Result<T, VaultError>;
