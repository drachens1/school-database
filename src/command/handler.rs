use school_database_common::command_response::CommandResponse;

use crate::{command::{accounts::{account::Account, account_manager::AccountManager}, response_writer::ResponseWriter, statement::Statement}, database::{database::Database, database_manager::DatabaseManager}};

pub struct CommandHandler;
impl CommandHandler {
    pub fn handle_command<'command>(statement: &'command Statement<'command>, account_manager: &mut AccountManager,  database_manager: &mut DatabaseManager, rw: &mut ResponseWriter) {
        match statement {
            Statement::Ping => {
                rw.add_str("pong")
            },
            Statement::Select(select) => todo!(),
            Statement::Create(create) => {
                if let Some(user) = &create.user_expr {
                    account_manager.add_account(Account::new(user.name.to_string(), user.password.to_string(), 0));
                    rw.add_string(format!("Created user {}", user.name));
                }
                if let Some(database) = &create.database_expr {
                    database_manager.add_database(Database {
                        name: database.name.to_string(),
                    });
                    rw.add_command_response(CommandResponse::Authorised);
                }
            },
            Statement::Delete(delete) => {
                if let Some(user) = &delete.user_expr {
                    account_manager.remove_account(user.name);
                }
            },
            Statement::Disable(disable) => {
                if let Some(user) = &disable.user_expr {
                    account_manager.set_account_disabled(user.name, true);
                }
            },
            Statement::Enable(enable) => {
                if let Some(user) = &enable.user_expr {
                    account_manager.set_account_disabled(user.name, false);
                }
            },
            Statement::Auth(auth) => {
                let authenticated = if let Some(password) = &auth.password_expr {
                    if let Some(account) = account_manager.get_account(password.name) {
                        account.is_password_correct(password.password)
                    } else {
                        false
                    }
                }
                else if let Some(key) = &auth.key_expr {
                    account_manager.verify_account_key(key.key)
                } else {
                    false
                };
                if authenticated {
                    rw.add_command_response(CommandResponse::Authorised);
                } else {
                    rw.add_command_response(CommandResponse::UnAuthorised);
                }
            },
            Statement::Drop(drop) => {
                if let Some(database) = &drop.database_expr && database_manager.remove_database(database.name) {
                    rw.add_command_response(CommandResponse::Authorised);
                } else {
                    rw.add_command_response(CommandResponse::UnAuthorised);
                }
            },
            Statement::Use(use_) => {
                
            }
        }
    }
}
