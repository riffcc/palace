//! Dragonfly Enroll - Fingerprint enrollment GUI library
//!
//! Provides a clean Rust interface to fprintd via D-Bus,
//! with an optional GUI for interactive enrollment.
//!
//! # Example
//!
//! ```rust,no_run
//! use dragonfly_enroll::{FprintClient, Finger};
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let client = FprintClient::new().await?;
//!
//!     // List enrolled fingers for a user
//!     let fingers = client.list_enrolled("wings").await?;
//!
//!     // Enroll a new finger
//!     client.enroll("wings", Finger::RightThumb).await?;
//!
//!     Ok(())
//! }
//! ```

mod dbus;
mod error;
mod gui;

pub use dbus::{FprintClient, Finger, EnrollStatus, Device};
pub use error::{EnrollError, EnrollResult};
pub use gui::{EnrollApp, EnrollConfig};

/// Finger identifiers matching fprintd conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Finger {
    LeftThumb,
    LeftIndexFinger,
    LeftMiddleFinger,
    LeftRingFinger,
    LeftLittleFinger,
    RightThumb,
    RightIndexFinger,
    RightMiddleFinger,
    RightRingFinger,
    RightLittleFinger,
}

impl Finger {
    /// Convert to fprintd string format.
    pub fn as_str(&self) -> &'static str {
        match self {
            Finger::LeftThumb => "left-thumb",
            Finger::LeftIndexFinger => "left-index-finger",
            Finger::LeftMiddleFinger => "left-middle-finger",
            Finger::LeftRingFinger => "left-ring-finger",
            Finger::LeftLittleFinger => "left-little-finger",
            Finger::RightThumb => "right-thumb",
            Finger::RightIndexFinger => "right-index-finger",
            Finger::RightMiddleFinger => "right-middle-finger",
            Finger::RightRingFinger => "right-ring-finger",
            Finger::RightLittleFinger => "right-little-finger",
        }
    }

    /// Human-readable display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            Finger::LeftThumb => "Left Thumb",
            Finger::LeftIndexFinger => "Left Index Finger",
            Finger::LeftMiddleFinger => "Left Middle Finger",
            Finger::LeftRingFinger => "Left Ring Finger",
            Finger::LeftLittleFinger => "Left Little Finger",
            Finger::RightThumb => "Right Thumb",
            Finger::RightIndexFinger => "Right Index Finger",
            Finger::RightMiddleFinger => "Right Middle Finger",
            Finger::RightRingFinger => "Right Ring Finger",
            Finger::RightLittleFinger => "Right Little Finger",
        }
    }

    /// Parse from fprintd string format.
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "left-thumb" => Some(Finger::LeftThumb),
            "left-index-finger" => Some(Finger::LeftIndexFinger),
            "left-middle-finger" => Some(Finger::LeftMiddleFinger),
            "left-ring-finger" => Some(Finger::LeftRingFinger),
            "left-little-finger" => Some(Finger::LeftLittleFinger),
            "right-thumb" => Some(Finger::RightThumb),
            "right-index-finger" => Some(Finger::RightIndexFinger),
            "right-middle-finger" => Some(Finger::RightMiddleFinger),
            "right-ring-finger" => Some(Finger::RightRingFinger),
            "right-little-finger" => Some(Finger::RightLittleFinger),
            _ => None,
        }
    }

    /// All fingers.
    pub fn all() -> &'static [Finger] {
        &[
            Finger::LeftThumb,
            Finger::LeftIndexFinger,
            Finger::LeftMiddleFinger,
            Finger::LeftRingFinger,
            Finger::LeftLittleFinger,
            Finger::RightThumb,
            Finger::RightIndexFinger,
            Finger::RightMiddleFinger,
            Finger::RightRingFinger,
            Finger::RightLittleFinger,
        ]
    }
}
