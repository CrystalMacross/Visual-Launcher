use serde::Serialize;

/// Every error carries a stable `code` that the UI translates; the message is only a technical detail.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{message}")]
    Coded { code: &'static str, message: String },
    #[error("{0}")]
    Http(#[from] reqwest::Error),
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("invalid data: {0}")]
    Json(#[from] serde_json::Error),
    #[error("broken archive: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("unreadable image: {0}")]
    Image(#[from] image::ImageError),
    #[error("cancelled")]
    Cancelled,
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Shorthand for an error with a code the UI knows.
pub fn coded(code: &'static str, message: impl Into<String>) -> Error {
    Error::Coded { code, message: message.into() }
}

impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Error::Coded { code, .. } => code,
            Error::Http(e) if e.is_timeout() => "net.timeout",
            Error::Http(e) if e.is_connect() => "net.offline",
            Error::Http(e) if e.status().is_some() => "net.status",
            Error::Http(_) => "net.failed",
            Error::Io(e) if e.kind() == std::io::ErrorKind::PermissionDenied => "io.denied",
            Error::Io(e) if e.raw_os_error() == Some(28) || e.raw_os_error() == Some(112) => "io.full",
            Error::Io(_) => "io",
            Error::Json(_) => "data",
            Error::Zip(_) => "zip",
            Error::Image(_) => "image",
            Error::Cancelled => "cancelled",
        }
    }

    pub fn info(&self) -> ErrorInfo {
        ErrorInfo { code: self.code().to_owned(), message: crate::redact::redact_patterns(&self.to_string()) }
    }
}

/// What the UI gets to see of an error.
#[derive(Debug, Clone, Serialize)]
pub struct ErrorInfo {
    pub code: String,
    pub message: String,
}

impl From<Error> for ErrorInfo {
    fn from(e: Error) -> Self {
        e.info()
    }
}
