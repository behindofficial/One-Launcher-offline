use crate::bundles::BundleError;
use crate::packages::PackageError;

pub type ContentResult<T> = Result<T, ContentError>;

#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    #[error(transparent)]
    Package(#[from] PackageError),

    #[error(transparent)]
    Bundle(#[from] BundleError),

    #[error(transparent)]
    Request(#[from] oneclient_net::RequestError),

    #[error(transparent)]
    Db(#[from] oneclient_db::DbError),

    #[error("Database execution failed: {0}")]
    Sql(#[from] sqlx::Error),

    #[error(transparent)]
    Io(#[from] polyio::IOError),

    #[error(transparent)]
    StdIo(#[from] std::io::Error),

    #[error(transparent)]
    Paths(#[from] oneclient_common::PathsError),

    #[error(transparent)]
    Events(#[from] oneclient_events::EventError),

    #[error("Unable to parse JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Invalid URL: {0}")]
    Url(#[from] url::ParseError),

    #[error("invalid content data: {reason}")]
    InvalidData { reason: String },
}

impl ContentError {
    #[must_use]
    pub fn is_transient(&self) -> bool {
        match self {
            Self::Request(source) => source.is_transient(),
            Self::Io(polyio::IOError::IOError(source))
            | Self::Io(polyio::IOError::PathIOError { source, .. })
            | Self::StdIo(source) => {
                use std::io::ErrorKind;
                matches!(
                    source.kind(),
                    ErrorKind::ConnectionRefused
                        | ErrorKind::ConnectionReset
                        | ErrorKind::ConnectionAborted
                        | ErrorKind::NotConnected
                        | ErrorKind::TimedOut
                )
            }
            _ => false,
        }
    }

    /// A cancelled transfer rather than anything that went wrong.
    ///
    /// The cancel button stops the bytes at the transport layer; the layers
    /// above have to recognise it too, or they keep counting failures and
    /// carry on installing the rest of the pack.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        let mut source: Option<&(dyn std::error::Error + 'static)> = Some(self);
        while let Some(err) = source {
            if matches!(
                err.downcast_ref::<oneclient_net::RequestError>(),
                Some(oneclient_net::RequestError::Cancelled)
            ) {
                return true;
            }
            source = err.source();
        }
        false
    }
}
