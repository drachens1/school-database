pub mod command_decoder;
pub mod command;
pub mod session;
pub mod database;
pub mod data_types;
pub mod tables;
pub mod logging;
pub mod helper;
pub mod resources;

use rustls_pemfile::{certs, private_key};
use std::error::Error;
use std::fs::File;
use std::io::BufReader;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};

use crate::command::accounts::account_manager::AccountManager;
use crate::command::ip_manager::IpManager;
use crate::database::database_manager::DatabaseManager;
use crate::logging::logger::{LogType, Logger};
use crate::session::session::Session;
use crate::session::session_manager::{SessionManager, SessionThread};

fn load_certificates() -> Vec<CertificateDer<'static>> {
    let cert = File::open("cert.pem").unwrap();
    let mut reader = BufReader::new(cert);
    certs(&mut reader).map(|c| c.unwrap()).collect()
}

fn load_key() -> PrivateKeyDer<'static> {
    let cert = File::open("key.pem").unwrap();
    let mut reader = BufReader::new(cert);
    private_key(&mut reader).unwrap().unwrap()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let logger = Logger::new();

    let certificates = load_certificates();
    let key = load_key();

    let config = Arc::new(ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(certificates, key)
            .unwrap());

    let acceptor = TlsAcceptor::from(config.clone());

    let binding = "127.0.0.1:8080";
    let listener = TcpListener::bind(binding).await?;

    let account_manager = Arc::new(RwLock::new(AccountManager::new()));
    let database_manager = Arc::new(RwLock::new(DatabaseManager::default()));
    let session_manager = Arc::new(RwLock::new(SessionManager::new()));
    let ip_manager = Arc::new(RwLock::new(IpManager::default()));

    logger.system_log(LogType::Info, &format!("Started on binding: {}", binding)).await.unwrap();

    loop {
        let acceptor = acceptor.clone();

        match listener.accept().await {
            Ok((socket, addr)) => {
                let local_ip_manager = ip_manager.read().await;
                if local_ip_manager.is_blocked_addr(&addr) {
                    continue;
                }
                drop(local_ip_manager);
                match acceptor.accept(socket).await {
                    Ok(tls_socket) => {

                        logger.system_log(LogType::Info, format!("Receieved a connection from: {}", addr.ip())).await.unwrap();
                        
                        let local_account_manager = account_manager.clone();
                        let local_database_manager = database_manager.clone();
                        let local_session_manager = session_manager.clone();
                        let local_logger = logger.clone();
                        let mut session = Session::new(local_logger);
                        let session_thread = tokio::spawn(async move {
                            session.handle_client(tls_socket, local_account_manager, local_database_manager).await;
                        });

                        local_session_manager.write().await.add_session(SessionThread {
                            handle: session_thread
                        });
                    },
                    Err(err) =>  logger.system_log(LogType::Error, format!("Failed to do handshake for {} from {}", addr, err)).await.unwrap(),
                }
            },
            Err(_) => todo!(),
        }

    }

}
