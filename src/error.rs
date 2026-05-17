use thiserror::Error;

#[derive(Debug, Error)]
pub enum RosettaError {
    #[error("Failed to parse date: {0}")]
    ParseError(String),

    #[error("Failed to format date: {0}")]
    FormatError(String),

    #[error("Invalid timezone: {0}")]
    TimezoneError(String),

    #[error("Language not supported: {0}")]
    UnsupportedLanguage(String),

    #[cfg(feature = "time-backend")]
    #[error("Time backend error: {0}")]
    TimeError(#[from] time::error::Error),

    #[cfg(feature = "time-backend")]
    #[error("Time parse error: {0}")]
    TimeParseError(#[from] time::error::Parse),

    #[cfg(feature = "chrono-backend")]
    #[error("Chrono parse error: {0}")]
    ChronoParseError(#[from] chrono::ParseError),
}

pub type Result<T> = std::result::Result<T, RosettaError>;
