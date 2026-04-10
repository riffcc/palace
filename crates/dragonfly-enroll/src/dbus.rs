//! D-Bus client for fprintd.
//!
//! Communicates with the fprintd daemon to manage fingerprint enrollment.

use crate::error::{EnrollError, EnrollResult};
use crate::Finger;
use std::collections::HashMap;
use zbus::{Connection, proxy};

/// Enrollment status during a scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnrollStatus {
    /// Waiting for finger placement.
    Waiting,
    /// Finger detected, scanning.
    Scanning,
    /// Scan complete, need more samples.
    NeedMore { completed: u32, total: u32 },
    /// Enrollment complete.
    Complete,
    /// Scan failed, retry.
    Retry(String),
    /// Enrollment failed.
    Failed(String),
}

/// Fingerprint device info.
#[derive(Debug, Clone)]
pub struct Device {
    /// Device path on D-Bus.
    pub path: String,
    /// Device name.
    pub name: String,
    /// Number of samples needed for enrollment.
    pub num_enroll_stages: u32,
    /// Whether device supports identification.
    pub can_identify: bool,
}

/// Client for fprintd D-Bus API.
pub struct FprintClient {
    connection: Connection,
    device_path: Option<String>,
}

impl FprintClient {
    /// Create a new fprintd client.
    pub async fn new() -> EnrollResult<Self> {
        let connection = Connection::system().await?;

        // Check if fprintd is available
        let manager = FprintManagerProxy::new(&connection).await?;

        // Get default device
        let device_path = manager.get_default_device().await
            .map_err(|_| EnrollError::NoDevice)?;

        Ok(Self {
            connection,
            device_path: Some(device_path.to_string()),
        })
    }

    /// Get the default fingerprint device.
    pub async fn get_device(&self) -> EnrollResult<Device> {
        let path = self.device_path.as_ref()
            .ok_or(EnrollError::NoDevice)?;

        let device = FprintDeviceProxy::builder(&self.connection)
            .path(path.as_str())?
            .build()
            .await?;

        Ok(Device {
            path: path.clone(),
            name: device.name().await.unwrap_or_default(),
            num_enroll_stages: device.num_enroll_stages().await.unwrap_or(5),
            can_identify: device.can_identify().await.unwrap_or(false),
        })
    }

    /// List enrolled fingers for a user.
    pub async fn list_enrolled(&self, username: &str) -> EnrollResult<Vec<Finger>> {
        let path = self.device_path.as_ref()
            .ok_or(EnrollError::NoDevice)?;

        let device = FprintDeviceProxy::builder(&self.connection)
            .path(path.as_str())?
            .build()
            .await?;

        let fingers = device.list_enrolled_fingers(username).await
            .map_err(|e| EnrollError::EnrollFailed(e.to_string()))?;

        Ok(fingers.iter()
            .filter_map(|f| Finger::from_str(f))
            .collect())
    }

    /// Start enrollment for a finger.
    ///
    /// Returns a receiver for enrollment status updates.
    pub async fn enroll(&self, username: &str, finger: Finger) -> EnrollResult<()> {
        let path = self.device_path.as_ref()
            .ok_or(EnrollError::NoDevice)?;

        let device = FprintDeviceProxy::builder(&self.connection)
            .path(path.as_str())?
            .build()
            .await?;

        // Claim the device
        device.claim(username).await
            .map_err(|e| {
                if e.to_string().contains("busy") {
                    EnrollError::DeviceBusy
                } else if e.to_string().contains("permission") {
                    EnrollError::PermissionDenied
                } else {
                    EnrollError::EnrollFailed(e.to_string())
                }
            })?;

        // Start enrollment
        let result = device.enroll_start(finger.as_str()).await;

        // Always release the device
        let _ = device.release().await;

        result.map_err(|e| EnrollError::EnrollFailed(e.to_string()))
    }

    /// Delete an enrolled finger.
    pub async fn delete(&self, username: &str, finger: Finger) -> EnrollResult<()> {
        let path = self.device_path.as_ref()
            .ok_or(EnrollError::NoDevice)?;

        let device = FprintDeviceProxy::builder(&self.connection)
            .path(path.as_str())?
            .build()
            .await?;

        device.delete_enrolled_finger(username, finger.as_str()).await
            .map_err(|e| EnrollError::EnrollFailed(e.to_string()))
    }

    /// Delete all enrolled fingers for a user.
    pub async fn delete_all(&self, username: &str) -> EnrollResult<()> {
        let path = self.device_path.as_ref()
            .ok_or(EnrollError::NoDevice)?;

        let device = FprintDeviceProxy::builder(&self.connection)
            .path(path.as_str())?
            .build()
            .await?;

        device.delete_enrolled_fingers(username).await
            .map_err(|e| EnrollError::EnrollFailed(e.to_string()))
    }
}

/// D-Bus proxy for net.reactivated.Fprint.Manager
#[proxy(
    interface = "net.reactivated.Fprint.Manager",
    default_service = "net.reactivated.Fprint",
    default_path = "/net/reactivated/Fprint/Manager"
)]
trait FprintManager {
    /// Get the default fingerprint device path.
    fn get_default_device(&self) -> zbus::Result<zbus::zvariant::OwnedObjectPath>;

    /// Get all fingerprint devices.
    fn get_devices(&self) -> zbus::Result<Vec<zbus::zvariant::OwnedObjectPath>>;
}

/// D-Bus proxy for net.reactivated.Fprint.Device
#[proxy(
    interface = "net.reactivated.Fprint.Device",
    default_service = "net.reactivated.Fprint"
)]
trait FprintDevice {
    /// Device name.
    #[zbus(property)]
    fn name(&self) -> zbus::Result<String>;

    /// Number of enrollment stages.
    #[zbus(property)]
    fn num_enroll_stages(&self) -> zbus::Result<u32>;

    /// Whether device can identify.
    #[zbus(property, name = "can-identify")]
    fn can_identify(&self) -> zbus::Result<bool>;

    /// Claim the device for a user.
    fn claim(&self, username: &str) -> zbus::Result<()>;

    /// Release the device.
    fn release(&self) -> zbus::Result<()>;

    /// Start enrollment.
    fn enroll_start(&self, finger_name: &str) -> zbus::Result<()>;

    /// Stop enrollment.
    fn enroll_stop(&self) -> zbus::Result<()>;

    /// List enrolled fingers.
    fn list_enrolled_fingers(&self, username: &str) -> zbus::Result<Vec<String>>;

    /// Delete a specific enrolled finger.
    fn delete_enrolled_finger(&self, username: &str, finger_name: &str) -> zbus::Result<()>;

    /// Delete all enrolled fingers.
    fn delete_enrolled_fingers(&self, username: &str) -> zbus::Result<()>;

    /// Enrollment status signal.
    #[zbus(signal)]
    fn enroll_status(&self, status: &str, done: bool) -> zbus::Result<()>;
}
