use crate::command::accounts::account::{Account, AccountSession};
use crate::command::accounts::account_manager::AccountManager;
use crate::command::command_handler::CommandHandler;
use crate::command::response_writers::response_writer::ResponseWriter;
use crate::command::statement::Statement;
use crate::command_decoder::CommandDecoder;
use crate::database::database_manager::DatabaseManager;
use crate::logging::logger::Logger;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::RwLock;
use tokio_rustls::server::TlsStream;

pub struct Session {
    pub account: Option<AccountSession>, //If it is some then its authenticated
    pub active_database: Option<String>,
    pub logger: Logger,
}

impl Session {
    pub fn account(&self) -> &Option<AccountSession> {
        &self.account
    }
    
    pub fn active_database(&self) -> &Option<String> {
        &self.active_database
    }
    
    pub fn logger(&self) -> &Logger {
        &self.logger
    }pub fn set_account(&mut self, account: Option<AccountSession>) {
        self.account = account;
    }
    
    pub fn set_active_database(&mut self, active_database: Option<String>) {
        self.active_database = active_database;
    }
    
    pub fn set_logger(&mut self, logger: Logger) {
        self.logger = logger;
    }
}

impl Session {
    pub fn new(logger: Logger) -> Self {
        Self {
            account: None,
            active_database: None,
            logger,
        }
    }

    pub async fn handle_client(&mut self, mut socket: TlsStream<TcpStream>, local_account_manager: Arc<RwLock<AccountManager>>, local_database_manager: Arc<RwLock<DatabaseManager>>) {
        let mut input_data = [0; 2048];

        loop {
            match socket.read(&mut input_data).await {
                Ok(0) => {
                    println!("Disconnected");
                    break;
                },
                Ok(n) => {
                    let txt = String::from_utf8(input_data[0..n].to_vec()).unwrap();
                    if let Some(account_session) = &self.account {
                        self.logger.user_log(account_session, self.active_database.clone(), txt.clone()).await.unwrap();
                    }
                    let command_tokens_opt = CommandDecoder::tokenise_string(&txt);
                    if command_tokens_opt.is_err() {
                        println!("Received an invalid command {}", txt);
                        continue;
                    }
                    let command_tokens = command_tokens_opt.unwrap();
                    println!("{:?}", command_tokens);
                    let mut rw = ResponseWriter::new();
                    let mut database_manager = local_database_manager.write().await;
                    let mut account_manager = local_account_manager.write().await;
                    let _: Vec<_> = command_tokens.iter().map(|token| {
                        CommandDecoder::turn_the_tokens_into_a_command(token)
                        .map_err(|e| format!("Failed to turn the tokens into a command {}", e))
                    }).collect::<Result<Vec<Statement>, String>>().unwrap()
                    .iter().map(|statement| {
                        CommandHandler::handle_command(statement, &mut account_manager, &mut database_manager, &mut rw, &mut self.active_database, &mut self.account, &self.logger)
                    }).collect();

                    socket.write_all(rw.current_data()).await.unwrap();
                }
                Err(e) => {
                    eprintln!("Failed to read {e}");
                    return;
                }
            }
        }
    }
}


