use std::path::PathBuf;

/// Errors returned by the public API.
///
/// The enum is `#[non_exhaustive]`: match with a wildcard arm so that new
/// variants stay additive.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The recording file could not be read.
    #[error("failed to read {path}: {source}")]
    Read {
        /// Path that could not be read.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// Writing a dump or another output file failed.
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),

    /// The map image could not be written.
    #[error("failed to write the map image: {0}")]
    Image(#[from] image::ImageError),

    /// The record could not be serialized to JSON.
    #[error("failed to serialize the record: {0}")]
    Json(#[from] serde_json::Error),

    /// The file is smaller than the 8-byte header prefix of a recording.
    #[error("file is too small to be a recorded game: {0} bytes")]
    TooSmall(usize),

    /// HD/DE recordings use a different format and are not supported.
    #[error("DE/HD or higher versions are not supported")]
    UnsupportedVersion,

    /// A section the parser relies on could not be located in the header.
    #[error("could not locate {0} in the recording header")]
    MissingSection(&'static str),

    /// Anything else that went wrong while parsing.
    #[error("failed to parse the recording: {0}")]
    Parse(#[source] anyhow::Error),
}

impl Error {
    /// Build an [`Error::Read`] for `path`.
    pub(crate) fn read(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Error::Read { path: path.into(), source }
    }
}

impl From<anyhow::Error> for Error {
    fn from(error: anyhow::Error) -> Self {
        // Public entry points keep using anyhow internally; specific variants
        // created there survive the trip, everything else is a generic parse error.
        match error.downcast::<Error>() {
            Ok(error) => error,
            Err(error) => Error::Parse(error),
        }
    }
}

/// Result type used by the public API.
pub type Result<T, E = Error> = std::result::Result<T, E>;
