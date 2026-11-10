use directories::ProjectDirs;
use crate::command::accounts::account::AccountSession;
use std::{fs::{OpenOptions, create_dir_all}, io::Write, path::{Path, PathBuf}, sync::Arc};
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
    sender: Option<String>,
    active_database: Option<String>,
    text: String,
}

#[derive(Clone)]
pub struct Logger {
    sender: Arc<Sender<Option<LogMessage>>>,
}

impl Logger {
    pub fn new() -> Self {
        let (tx, mut rx) = channel::<Option<LogMessage>>(20);


        tokio::spawn(async move {
            let data_dir = ProjectDirs::from("tom", "school", "database")
                .map(|dirs| dirs.data_dir().to_path_buf())
                .unwrap_or_else(PathBuf::new) ;
            let logs = data_dir.to_str().unwrap();

            while let Some(message_opt) = rx.recv().await {
                if let Some(message) = message_opt {
                    let (global_location_dirs, global_location, user_location) = 
                        get_locations_to_save_to(logs, &message.sender);
                    let sender = match message.sender {
                        Some(user) => user,
                        None => "System".to_string(),
                    };

                    let formatted = if let Some(log) = message.log_type {
                        format!("{} {} {} {}", message.time, sender, log.as_str(), message.text)
                    } else {
                        if let Some(database) = message.active_database {
                            format!("{} {} {} {}", message.time, sender, database, message.text)
                        } else {
                            format!("{} {} {}", message.time, sender, message.text)
                        }
                    };
                    println!("{}", formatted);

                    match create_dir_all(global_location_dirs) {
                        Ok(_) => (),
                        Err(_) => (),
                    }
                    
                    let mut global_file = OpenOptions::new()
                        .append(true)
                        .create(true)
                        .open(global_location)
                        .expect("Failed to open global log file");

                    let _ = global_file.write_all(formatted.as_bytes());
                    let _ = global_file.flush();

                    if let Some(user_location) = user_location {
                        match create_dir_all(user_location.0) {
                            Ok(_) => (),
                            Err(_) => (),
                        }

                        let mut user_file = OpenOptions::new()
                            .append(true)
                            .create(true)
                            .open(user_location.1)
                            .expect("Failed to open user log file");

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

    pub async fn system_log(&self, log_type: LogType, text: impl Into<String>) -> Result<(), String> {
        let message = LogMessage {
            log_type: Some(log_type),
            time: Self::get_formatted_minute(),
            sender: None,
            active_database: None,
            text: text.into(),
        };

        self.sender.send(Some(message)).await.map_err(|e| format!("Failed to send off a system log: {e}"))
    }

    pub async fn user_log(&self, account_session: &AccountSession, active_database: Option<String>, command: impl Into<String>) -> Result<(), String>{
        let message = LogMessage {
            log_type: None,
            time: Self::get_formatted_minute(),
            sender: Some(account_session.name.clone()),
            active_database,
            text: command.into(),
        };

        self.sender.send(Some(message)).await.map_err(|e| format!("Failed to send off a user log: {e}"))
    }
        
    pub fn get_formatted_minute() -> String {
        let time = Local::now();
        format!("{}:{}-{}", time.hour(), time.minute(), time.second())
    }
}

const MONTHS: [&'static str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub fn get_locations_to_save_to(logs: &str, user_opt: &Option<String>) -> (PathBuf, PathBuf, Option<(PathBuf, PathBuf)>) {
    let date = Local::now();
    let file_name = format!("{}-{:02}-{:02}.log", date.year(), date.month(), date.day());
    let month = MONTHS[(date.month() - 1) as usize];
    (PathBuf::from(format!("{logs}\\logs\\global\\{month}")), 
    PathBuf::from(format!("{logs}\\logs\\global\\{month}\\{file_name}")), if let Some(user) = user_opt {
        Some((PathBuf::from(format!("{logs}\\logs\\users\\{user}\\{month}")), 
        PathBuf::from(format!("{logs}\\logs\\users\\{user}\\{month}\\{file_name}"))))
    } else {
        None
    })
}

