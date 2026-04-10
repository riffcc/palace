//! Dragonfly Fingerprint Enrollment CLI/GUI
//!
//! Usage:
//!   dragonfly-enroll                    # Interactive GUI
//!   dragonfly-enroll -u wings -f right-thumb  # Direct enrollment
//!   dragonfly-enroll --list -u wings    # List enrolled fingers

use dragonfly_enroll::{EnrollApp, EnrollConfig, Finger, FprintClient};
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let args: Vec<String> = env::args().collect();

    // Parse simple CLI args
    let mut username = None;
    let mut finger = None;
    let mut list_mode = false;
    let mut gui_mode = true;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-u" | "--user" => {
                i += 1;
                username = args.get(i).cloned();
            }
            "-f" | "--finger" => {
                i += 1;
                finger = args.get(i).and_then(|f| Finger::from_str(f));
            }
            "-l" | "--list" => {
                list_mode = true;
                gui_mode = false;
            }
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            _ => {}
        }
        i += 1;
    }

    if list_mode {
        // List enrolled fingers
        let username = username.ok_or_else(|| anyhow::anyhow!("Username required for --list"))?;
        let client = FprintClient::new().await?;
        let fingers = client.list_enrolled(&username).await?;

        println!("Enrolled fingers for {}:", username);
        if fingers.is_empty() {
            println!("  (none)");
        } else {
            for f in fingers {
                println!("  - {}", f.display_name());
            }
        }
        return Ok(());
    }

    if gui_mode {
        // Run GUI
        let config = EnrollConfig {
            username: username.unwrap_or_default(),
            finger: finger.unwrap_or(Finger::RightThumb),
            title: "Dragonfly Fingerprint Enrollment".to_string(),
        };

        EnrollApp::run(config)?;
    }

    Ok(())
}

fn print_help() {
    println!("dragonfly-enroll - Fingerprint enrollment for Dragonfly");
    println!();
    println!("USAGE:");
    println!("  dragonfly-enroll                         # Interactive GUI");
    println!("  dragonfly-enroll -u USER -f FINGER       # Direct enrollment");
    println!("  dragonfly-enroll -l -u USER              # List enrolled fingers");
    println!();
    println!("OPTIONS:");
    println!("  -u, --user USER      Username to enroll");
    println!("  -f, --finger FINGER  Finger to enroll (e.g., right-thumb, left-index-finger)");
    println!("  -l, --list           List enrolled fingers for user");
    println!("  -h, --help           Show this help");
    println!();
    println!("FINGERS:");
    for f in Finger::all() {
        println!("  {}", f.as_str());
    }
}
