//! Error types for Mini Apps

#[derive(Debug)]
#[allow(dead_code)]
pub enum Error {
    Tauri(tauri::Error),
    Io(std::io::Error),
    Zip(vector_core::zip::Error),
    MiniAppNotFound(String),
    InstanceNotFoundByLabel(String),
    InvalidPackage(String),
    FileNotFound(String),
    ManifestParse(String),
    NetworkIsolationUnavailable,
    Anyhow(anyhow::Error),
    RealtimeChannelAlreadyActive,
    Realtime(String),
    Database(String),
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error::Database(s)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Tauri(e) => write!(f, "{}", e),
            Error::Io(e) => write!(f, "{}", e),
            Error::Zip(e) => write!(f, "{}", e),
            Error::MiniAppNotFound(s) => write!(f, "Mini App not found: {}", s),
            Error::InstanceNotFoundByLabel(s) => write!(f, "Mini App instance not found by window label: {}", s),
            Error::InvalidPackage(s) => write!(f, "Invalid Mini App package: {}", s),
            Error::FileNotFound(s) => write!(f, "File not found in Mini App: {}", s),
            Error::ManifestParse(s) => write!(f, "Failed to parse manifest: {}", s),
            Error::NetworkIsolationUnavailable => write!(f, "Network isolation unavailable for Mini Apps"),
            Error::Anyhow(e) => write!(f, "{}", e),
            Error::RealtimeChannelAlreadyActive => write!(f, "Realtime channel already active - call leave() first"),
            Error::Realtime(s) => write!(f, "Realtime channel error: {}", s),
            Error::Database(s) => write!(f, "Database error: {}", s),
        }
    }
}

impl std::error::Error for Error {}

impl From<tauri::Error> for Error {
    fn from(e: tauri::Error) -> Self { Error::Tauri(e) }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self { Error::Io(e) }
}

impl From<vector_core::zip::Error> for Error {
    fn from(e: vector_core::zip::Error) -> Self { Error::Zip(e) }
}

impl From<anyhow::Error> for Error {
    fn from(e: anyhow::Error) -> Self { Error::Anyhow(e) }
}

impl serde::Serialize for Error {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        serializer.serialize_str(self.to_string().as_ref())
    }
}
