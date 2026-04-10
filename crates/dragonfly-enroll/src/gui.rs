//! GUI components for fingerprint enrollment.

use crate::{Finger, FprintClient, EnrollStatus};
use iced::widget::{button, column, container, pick_list, progress_bar, row, text, text_input};
use iced::{Alignment, Application, Command, Element, Length, Settings, Theme};

/// Configuration for the enrollment app.
#[derive(Debug, Clone)]
pub struct EnrollConfig {
    /// Username to enroll.
    pub username: String,
    /// Finger to enroll.
    pub finger: Finger,
    /// Window title.
    pub title: String,
}

impl Default for EnrollConfig {
    fn default() -> Self {
        Self {
            username: String::new(),
            finger: Finger::RightThumb,
            title: "Dragonfly Fingerprint Enrollment".to_string(),
        }
    }
}

/// Main enrollment application state.
pub struct EnrollApp {
    /// Current username.
    username: String,
    /// Selected finger.
    finger: Finger,
    /// Current enrollment status.
    status: AppStatus,
    /// Progress (0.0 - 1.0).
    progress: f32,
    /// Status message.
    message: String,
    /// Error message if any.
    error: Option<String>,
}

/// Application status.
#[derive(Debug, Clone, PartialEq, Eq)]
enum AppStatus {
    /// Ready to start enrollment.
    Ready,
    /// Enrollment in progress.
    Enrolling,
    /// Enrollment complete.
    Complete,
    /// Error occurred.
    Error,
}

/// Messages for the application.
#[derive(Debug, Clone)]
pub enum Message {
    /// Username changed.
    UsernameChanged(String),
    /// Finger selected.
    FingerSelected(Finger),
    /// Start enrollment.
    StartEnroll,
    /// Cancel enrollment.
    Cancel,
    /// Enrollment status update.
    EnrollUpdate(EnrollStatus),
    /// Enrollment completed.
    EnrollComplete,
    /// Error occurred.
    EnrollError(String),
    /// Reset to start new enrollment.
    Reset,
}

impl Application for EnrollApp {
    type Message = Message;
    type Theme = Theme;
    type Executor = iced::executor::Default;
    type Flags = EnrollConfig;

    fn new(flags: EnrollConfig) -> (Self, Command<Message>) {
        (
            Self {
                username: flags.username,
                finger: flags.finger,
                status: AppStatus::Ready,
                progress: 0.0,
                message: "Enter username and select finger to enroll.".to_string(),
                error: None,
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        "Dragonfly Fingerprint Enrollment".to_string()
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::UsernameChanged(username) => {
                self.username = username;
                Command::none()
            }
            Message::FingerSelected(finger) => {
                self.finger = finger;
                Command::none()
            }
            Message::StartEnroll => {
                if self.username.is_empty() {
                    self.error = Some("Please enter a username.".to_string());
                    return Command::none();
                }
                self.status = AppStatus::Enrolling;
                self.progress = 0.0;
                self.message = format!("Place your {} on the sensor...", self.finger.display_name());
                self.error = None;
                // TODO: Actually start enrollment via D-Bus
                Command::none()
            }
            Message::Cancel => {
                self.status = AppStatus::Ready;
                self.message = "Enrollment cancelled.".to_string();
                Command::none()
            }
            Message::EnrollUpdate(status) => {
                match status {
                    EnrollStatus::Waiting => {
                        self.message = "Place your finger on the sensor...".to_string();
                    }
                    EnrollStatus::Scanning => {
                        self.message = "Scanning...".to_string();
                    }
                    EnrollStatus::NeedMore { completed, total } => {
                        self.progress = completed as f32 / total as f32;
                        self.message = format!("Scan {} of {} - lift and place finger again.", completed + 1, total);
                    }
                    EnrollStatus::Complete => {
                        self.status = AppStatus::Complete;
                        self.progress = 1.0;
                        self.message = "Enrollment complete!".to_string();
                    }
                    EnrollStatus::Retry(reason) => {
                        self.message = format!("Retry: {}", reason);
                    }
                    EnrollStatus::Failed(reason) => {
                        self.status = AppStatus::Error;
                        self.error = Some(reason);
                    }
                }
                Command::none()
            }
            Message::EnrollComplete => {
                self.status = AppStatus::Complete;
                self.progress = 1.0;
                self.message = "Enrollment complete!".to_string();
                Command::none()
            }
            Message::EnrollError(error) => {
                self.status = AppStatus::Error;
                self.error = Some(error);
                Command::none()
            }
            Message::Reset => {
                self.status = AppStatus::Ready;
                self.progress = 0.0;
                self.message = "Enter username and select finger to enroll.".to_string();
                self.error = None;
                Command::none()
            }
        }
    }

    fn view(&self) -> Element<Message> {
        let title = text("Fingerprint Enrollment")
            .size(24);

        let username_input = text_input("Username", &self.username)
            .on_input(Message::UsernameChanged)
            .padding(10)
            .width(Length::Fixed(300.0));

        let finger_options: Vec<Finger> = Finger::all().to_vec();
        let finger_picker = pick_list(
            finger_options,
            Some(self.finger),
            Message::FingerSelected,
        )
        .placeholder("Select finger")
        .width(Length::Fixed(300.0));

        let progress = progress_bar(0.0..=1.0, self.progress)
            .width(Length::Fixed(300.0));

        let status_text = text(&self.message)
            .size(16);

        let error_text = if let Some(ref error) = self.error {
            text(error).size(14).style(iced::theme::Text::Color(iced::Color::from_rgb(0.8, 0.2, 0.2)))
        } else {
            text("")
        };

        let action_button = match self.status {
            AppStatus::Ready => {
                button("Start Enrollment")
                    .on_press(Message::StartEnroll)
                    .padding(10)
            }
            AppStatus::Enrolling => {
                button("Cancel")
                    .on_press(Message::Cancel)
                    .padding(10)
            }
            AppStatus::Complete | AppStatus::Error => {
                button("Enroll Another")
                    .on_press(Message::Reset)
                    .padding(10)
            }
        };

        let content = column![
            title,
            username_input,
            finger_picker,
            progress,
            status_text,
            error_text,
            action_button,
        ]
        .spacing(15)
        .padding(30)
        .align_items(Alignment::Center);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

impl EnrollApp {
    /// Run the enrollment GUI.
    pub fn run(config: EnrollConfig) -> iced::Result {
        EnrollApp::run(Settings::with_flags(config))
    }
}

// Make Finger work with pick_list
impl std::fmt::Display for Finger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}
