use crate::command::accounts::account::AccountSession;
use std::{fs::OpenOptions, io::Write, path::PathBuf, sync::Arc};
use chrono::{Datelike, Local, Timelike};
use tokio::{sync::mpsc::{Sender, channel}};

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

        tokio::spawn(async move {
            while let message_opt = rx.recv().await {
                if let Some(message) = message_opt {
                    let (mut global_location, mut user_location) = 
                        get_locations_to_save_to(if message.sender=="System" { None } else { Some(&message.sender) });
                    let formatted = if let Some(log) = message.log_type {
                        format!("{} {} {} {}", message.time, message.sender, log.as_str(), message.text)
                    } else {
                        if let Some(database) = message.active_database {
                            format!("{} {} {} {}", message.time, message.sender, database, message.text)
                        } else {
                            format!("{} {} {}", message.time, message.sender, message.text)
                        }
                    };
                    
                    let mut global_file = OpenOptions::new()
                        .append(true)
                        .create(true)
                        .open(global_location)
                        .expect("Failed to open log file");

                    let _ = global_file.write_all(formatted.as_bytes());
                    let _ = global_file.flush();


                    if let Some(user_location) = user_location {
                        let mut user_file = OpenOptions::new()
                            .append(true)
                            .create(true)
                            .open(user_location)
                            .expect("Failed to open log file");

                        let _ = user_file.write_all(formatted.as_bytes());
                        let _ = user_file.flush();
                    }
                    
                } else {
                    break
                }
            }
        });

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

const MONTHS: [&'static str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub fn get_locations_to_save_to(user_opt: Option<&str>) -> (PathBuf, Option<PathBuf>) {
    let date = Local::now();
    let file_name = format!("{}-{}-{}.log", date.year(), date.month(), date.day());
    let month = MONTHS[date.month() as usize];
    (PathBuf::from(format!("/logs/global/{month}/{file_name}")), if let Some(user) = user_opt {
        Some(PathBuf::from(format!("/logs/users/{user}/{month}/{file_name}")))
    } else {
        None
    })
}

