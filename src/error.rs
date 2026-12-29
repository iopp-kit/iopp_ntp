//! NTP timing failures. Concrete reasons map onto shared [`iopp_core`] kinds.

use iopp_core::{ErrorKind, Protocol, ProtocolError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NtpError {
    Timeout { detail: String },
    Transient { detail: String },
    Adapter { detail: String },
}

impl NtpError {
    pub fn timeout(detail: impl Into<String>) -> Self {
        Self::Timeout {
            detail: detail.into(),
        }
    }

    pub fn adapter(detail: impl Into<String>) -> Self {
        Self::Adapter {
            detail: detail.into(),
        }
    }
}

impl std::fmt::Display for NtpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Timeout { detail } | Self::Transient { detail } | Self::Adapter { detail } => {
                write!(f, "{detail}")
            }
        }
    }
}

impl std::error::Error for NtpError {}

impl ProtocolError for NtpError {
    fn protocol(&self) -> Protocol {
        Protocol::NTP
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::Timeout { .. } => ErrorKind::Timeout,
            Self::Transient { .. } | Self::Adapter { .. } => ErrorKind::Transient,
        }
    }
}
