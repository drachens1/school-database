use crate::command::accounts::account::AccountSession;
use std::{path::PathBuf, sync::Arc};
use chrono::{Local, Timelike};
use tokio::sync::mpsc::{Sender, channel};


pub enum LogType {
    Info,
    Debug,
    Error,
    Warning
}

impl LogType {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogType::Info => "Info",
            LogType::Debug => "Debug",
            LogType::Error => "Error",
            LogType::Warning => "Warning",
        }
    }
}

pub struct LogMessage {
    log_type: Option<LogType>,
    time: String,
    sender: String,
    active_database: Option<String>,
    text: String,
}

pub struct Logger {
    sender: Arc<Sender<LogMessage>>,
}

impl Logger {
    pub fn new() -> Self {
        let (tx, mut rx) = channel::<LogMessage>(100);

        Self {
            sender: Arc::new(tx)
        }
    }

    pub async fn system_log(&self, log_type: LogType, text: &str) -> Result<(), String> {
        let message = LogMessage {
            log_type: Some(log_type),
            time: Self::get_formatted_minute(),
            sender: "SYSTEM".to_string(),
            active_database: None,
            text: text.to_string(),
        };

        self.sender.send(message).await.map_err(|e| format!("Failed to send off a system log: {e}"))
    }

    pub async fn user_log(&self, account_session: AccountSession, active_database: Option<String>, command: &str) -> Result<(), String>{
        let message = LogMessage {
            log_type: None,
            time: Self::get_formatted_minute(),
            sender: account_session.name.clone(),
            active_database,
            text: command.to_string(),
        };

        self.sender.send(message).await.map_err(|e| format!("Failed to send off a user log: {e}"))
    }

    pub fn get_formatted_minute() -> String {
        let time = Local::now();
        format!("{}:{}-{}", time.hour(), time.minute(), time.second())
    }

}

pub fn get_locations_to_save_to() -> (PathBuf, PathBuf) {
    
}



