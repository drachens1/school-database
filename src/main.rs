pub mod command_decoder;
pub mod decoded_commands;
pub mod command;
use std::error::Error;
use std::sync::Arc;
use std::time::Instant;
use tokio::net::{TcpListener};
use tokio::io::{AsyncWriteExt};
use tokio::sync::RwLock;

use crate::command::accounts::account_manager::AccountManager;
use crate::command::handler::CommandHandler;
use crate::command::response_writer::ResponseWriter;
use crate::command::statement::Statement;
use crate::command_decoder::CommandDecoder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let binding = "127.0.0.1:8080";
    let listener = TcpListener::bind(binding).await?;

    let account_manager = Arc::new(RwLock::new(AccountManager::new()));

    println!("Started on binding:{}", binding);
    loop {
        match listener.accept().await {
            Ok((mut socket, addr)) => {
                println!("Received a connection");
                let local_account_manager = account_manager.clone();
                tokio::spawn(async move {
                    let mut input_data = [0; 2048];

                    loop {
                        socket.readable().await.expect("failed");

                        match socket.try_read(&mut input_data) {
                            Ok(0) => {
                                println!("Disconnected");
                                break;
                            },
                            Ok(n) => {
                                let txt = String::from_utf8(input_data[0..n].to_vec()).unwrap();
                                let command_tokens: Vec<Vec<command::database_enum::DatabaseToken<'_>>> =
                                 CommandDecoder::tokenise_string(&txt).unwrap();
                                let mut rw = ResponseWriter::new();
                                let mut account_manager = local_account_manager.write().await;
                                let _: Vec<_> = command_tokens.iter().map(|token| {
                                    CommandDecoder::turn_the_tokens_into_a_command(token)
                                    .map_err(|e| format!("Failed to turn the tokens into a command {}", e))
                                }).collect::<Result<Vec<Statement>, String>>().unwrap()
                                .iter().map(|statement| {
                                    CommandHandler::handle_command(statement, &mut account_manager, &mut rw)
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
            },
            Err(_) => todo!(),
        }

    }
}
