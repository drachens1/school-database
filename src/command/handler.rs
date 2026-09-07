use std::sync::{Arc};
use tokio::sync::RwLock;
use crate::command::{accounts::{account::Account, account_manager::AccountManager}, response_writer::ResponseWriter, statement::Statement};


pub struct CommandHandler;
impl CommandHandler {
    pub fn handle_command<'command>(statement: &'command Statement<'command>, account_manager: &mut AccountManager, rw: &mut ResponseWriter) {
        match statement {
            Statement::Ping => {
                rw.add_str("pong")
            },
            Statement::Select(select) => todo!(),
            Statement::Create(create) => {
                if let Some(user) = &create.user_expr {
                    account_manager.add_account(Account {
                        name: user.name.to_string(),
                        password: user.password.to_string()
                    });
                    rw.add_string(format!("Created user {}", user.name));
                }
            }
        }
    }
}
