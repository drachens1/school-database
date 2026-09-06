pub mod command_decoder;
pub mod decoded_commands;
pub mod command;
use std::error::Error;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::command::handler::CommandHandler;
use crate::command::statement::Statement;
use crate::command_decoder::CommandDecoder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let binding = "127.0.0.1:8080";
    let listener = TcpListener::bind(binding).await?;

    println!("Started on binding:{}", binding);
    loop {
        match listener.accept().await {
            Ok((mut socket, addr)) => {
                println!("Received a connection");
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
                                let response: Vec<Vec<u8>> = command_tokens.iter().map(|token| {
                                    CommandDecoder::turn_the_tokens_into_a_command(token)
                                    .map_err(|e| format!("Failed to turn the tokens into a command {}", e))
                                }).collect::<Result<Vec<Statement>, String>>().unwrap()
                                .iter().map(|statement| {
                                    CommandHandler::handle_command(statement)
                                }).collect();
                                socket.write_all(&response.concat()).await.unwrap();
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
