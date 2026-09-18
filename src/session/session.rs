use std::sync::{Arc};
use std::thread::JoinHandle;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::RwLock;
use tokio_rustls::server::TlsStream;
use crate::command;
use crate::command::accounts::account_manager::AccountManager;
use crate::command_decoder::CommandDecoder;
use crate::command::response_writer::ResponseWriter;
use crate::command::statement::Statement;
use crate::command::handler::CommandHandler;
use crate::command::accounts::account::Account;
use crate::database::database_manager::DatabaseManager;

#[derive(Default)]
pub struct Session {
    pub account: Option<Account>, //If it is some then its authenticated
}
impl Session {
    pub fn handle_client(&mut self, mut socket: TlsStream<TcpStream>, local_account_manager: Arc<RwLock<AccountManager>>, local_database_manager: Arc<RwLock<DatabaseManager>>) {
        tokio::spawn(async move {
            let mut input_data = [0; 2048];

            loop {
                match socket.read(&mut input_data).await {
                    Ok(0) => {
                        println!("Disconnected");
                        break;
                    },
                    Ok(n) => {
                        let txt = String::from_utf8(input_data[0..n].to_vec()).unwrap();
                        let command_tokens_opt = CommandDecoder::tokenise_string(&txt);
                        if command_tokens_opt.is_err() {
                            println!("Received an invalid command {}", txt);
                            continue;
                        }
                        let command_tokens = command_tokens_opt.unwrap();
                        let mut rw = ResponseWriter::new();
                        let mut database_manager = local_database_manager.write().await;
                        let mut account_manager = local_account_manager.write().await;
                        let _: Vec<_> = command_tokens.iter().map(|token| {
                            CommandDecoder::turn_the_tokens_into_a_command(token)
                            .map_err(|e| format!("Failed to turn the tokens into a command {}", e))
                        }).collect::<Result<Vec<Statement>, String>>().unwrap()
                        .iter().map(|statement| {
                            CommandHandler::handle_command(statement, &mut account_manager, &mut database_manager, &mut rw)
                        }).collect();

                        socket.write_all(rw.current_data()).await.unwrap();
                    }
                    Err(e) => {
                        eprintln!("Failed to read {e}");
                        return;
                    }
                }
            }
            
        });
    }
}


