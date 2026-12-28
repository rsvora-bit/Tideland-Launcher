use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: String,
    pub message: String,
    pub detail: String,
}

impl AppError {
    pub fn new(
        code: impl Into<String>,
        message: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            detail: detail.into(),
        }
    }

    pub fn io(message: impl Into<String>, err: impl fmt::Display) -> Self {
        Self::new("IO_ERROR", message, err.to_string())
    }

    pub fn invalid_input(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new("INVALID_INPUT", message, detail)
    }

    pub fn not_found(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new("NOT_FOUND", message, detail)
    }

    pub fn conflict(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new("CONFLICT", message, detail)
    }

    pub fn network(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::new("NETWORK_ERROR", message, detail)
    }

    pub fn zip_slip(detail: impl Into<String>) -> Self {
        Self::new(
            "ZIP_SLIP",
            "Archiv obsahuje nepovolenou cestu mimo cílovou složku a byl odmítnut.",
            detail,
        )
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {} ({})", self.code, self.message, self.detail)
    }
}

impl std::error::Error for AppError {}
