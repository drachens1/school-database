use rustc_hash::FxHashMap;
use school_database_common::command_response::CommandResponse;

use crate::{command::{accounts::{account::Account, account_manager::AccountManager}, response_writer::ResponseWriter, statement::Statement}, database::{database::Database, database_manager::DatabaseManager}, tables::table::Table};

pub struct CommandHandler;
impl CommandHandler {
    pub fn handle_command<'command>(statement: &'command Statement<'command>, account_manager: &mut AccountManager,  database_manager: &mut DatabaseManager, rw: &mut ResponseWriter, current_database: &mut Option<String>) {
        match statement {
            Statement::Ping => {
                rw.add_str("pong")
            },
            Statement::Select(select) => {
                if let Some(database_s) = current_database {
                    if let Some(database) = database_manager.get_database_mut(database_s) {
                        if let Some(table) = database.get_table_mut(select.table) {
                            if let Some(columns) = &select.columns_return_expr.columns {
                                for column in columns.iter() {
                                    if column=="*" {
                                        continue;
                                    }
                                }
                            }

                            
                        }
                    }
                }
            },
            Statement::Create(create) => {
                if let Some(user) = &create.user_expr {
                    account_manager.add_account(Account::new(user.name.to_string(), user.password.to_string(), 0));
                    rw.add_string(format!("Created user {}", user.name));
                }
                if let Some(database) = &create.database_expr {
                    database_manager.add_database(Database {
                        name: database.name.to_string(),
                        table_names: FxHashMap::default(),
                    });
                    rw.add_command_response(CommandResponse::Authorised);
                }
                if let Some(table) = &create.table_expr && let Some(current_database_name) = current_database {
                    if let Some(database) = database_manager.get_database_mut(current_database_name) {
                        database.table_names.insert(table.name.to_string(), Table::new(table.name, table.columns));
                    }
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
                if let Some(use_name) = use_.name {
                    if let Some(database) = database_manager.get_database(use_name) {
                        *current_database = Some(database.name.clone())
                    }
                }
            }
        }
    }
}
