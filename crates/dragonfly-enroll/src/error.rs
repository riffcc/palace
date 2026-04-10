//! Error types for fingerprint enrollment.

use thiserror::Error;

/// Result type for enrollment operations.
pub type EnrollResult<T> = Result<T, EnrollError>;

/// Errors that can occur during fingerprint enrollment.
#[derive(Debug, Error)]
pub enum EnrollError {
    /// D-Bus connection failed.
    #[error("D-Bus connection error: {0}")]
    DBus(#[from] zbus::Error),

    /// fprintd service not available.
    #[error("fprintd service not available - is it installed and running?")]
    ServiceUnavailable,

    /// No fingerprint device found.
    #[error("No fingerprint device found")]
    NoDevice,

    /// Device is busy (another enrollment in progress).
    #[error("Fingerprint device is busy")]
    DeviceBusy,

    /// User not found.
    #[error("User not found: {0}")]
    UserNotFound(String),

    /// Enrollment failed.
    #[error("Enrollment failed: {0}")]
    EnrollFailed(String),

    /// Enrollment was cancelled.
    #[error("Enrollment cancelled")]
    Cancelled,

    /// Timeout waiting for finger scan.
    #[error("Timeout waiting for finger scan")]
    Timeout,

    /// Permission denied.
    #[error("Permission denied - run as root or with polkit auth")]
    PermissionDenied,

    /// Invalid finger specified.
    #[error("Invalid finger: {0}")]
    InvalidFinger(String),
}
