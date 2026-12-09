use tokio::select;
use rustc_hash::FxHashMap;
use school_database_common::command_response::CommandResponse;

use crate::{command::{accounts::{account::{Account, AccountSession}, account_manager::AccountManager}, response_writers::{response_writer::ResponseWriter, table_response_writer::{self, TableResponseWriter}}, statement::Statement}, database::{database::Database, database_manager::DatabaseManager}, logging::logger::Logger, tables::table::Table};

pub struct CommandHandler;
impl CommandHandler {
    pub fn handle_command<'command>(statement: &'command Statement<'command>, account_manager: &mut AccountManager,  database_manager: &mut DatabaseManager, rw: &mut ResponseWriter, current_database: &mut Option<String>, current_account: &mut Option<AccountSession>, logger: &Logger) {
        if current_account.is_none() {
            match statement {
                Statement::Create(create) => {
                    if let Some(user) = &create.user_expr {
                        let account = Account::new(user.name.to_string(), user.password.to_string(), 0);
                        rw.add_string(format!("Created user {}", user.name));
                        *current_account = Some(account.to_account_session());
                        account_manager.add_account(account);
                    }
                },
                Statement::Auth(auth) => {
                    let (authenticated, account) = if let Some(password) = &auth.password_expr {
                        if let Some(account) = account_manager.get_account(password.name) {
                            (account.is_password_correct(password.password), Some(account))
                        } else {
                            (false, None)
                        }
                    }
                    else if let Some(key) = &auth.key_expr {
                        account_manager.verify_account_key(key.key)
                    } else {
                        (false, None)
                    };

                    if authenticated && let Some(account_s) = account {
                        rw.add_command_response(CommandResponse::Authorised);
                        *current_account = Some(account_s.to_account_session());
                    } else {
                        rw.add_command_response(CommandResponse::UnAuthorised);
                    }
                },
                _ => {
                    rw.add_command_response(CommandResponse::UnAuthorised);
                }
            }
        }
        else if let Some(account) = current_account {
            match statement {
                Statement::Ping => {
                    rw.add_str("pong");
                },
                Statement::Select(select) => {
                    if let Some(database_s) = current_database {
                        if let Some(database) = database_manager.get_database_mut(database_s) {
                            if let Some(table) = database.get_table_mut(select.table) {
                                if let Some(columns) = &select.columns_return_expr.columns {
                                    let mut table_response_writer: TableResponseWriter<'_> = TableResponseWriter::new();
                                    for &column in columns.into_iter() {
                                        if column=="*" {
                                            break;
                                        }
                                    
                                        for data in table.get_all_data_from_column(column) {
                                            table_response_writer.add_data(column, data);
                                        }
                                        
                                    }

                                    table_response_writer.write_to_response_writer(rw);
                                }
                            }
                        }
                    }
                },
                Statement::Create(create) => {
                    if let Some(user) = &create.user_expr {
                        let account = Account::new(user.name.to_string(), user.password.to_string(), 0);
                        rw.add_string(format!("Created user {}", user.name));
                        *current_account = Some(account.to_account_session());
                        account_manager.add_account(account);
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
                            database.table_names.insert(table.name.to_string(), Table::new(table.name, table.columns.clone()));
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
                    let (authenticated, account) = if let Some(password) = &auth.password_expr {
                        if let Some(account) = account_manager.get_account(password.name) {
                            (account.is_password_correct(password.password), Some(account))
                        } else {
                            (false, None)
                        }
                    }
                    else if let Some(key) = &auth.key_expr {
                        account_manager.verify_account_key(key.key)
                    } else {
                        (false, None)
                    };

                    if authenticated && let Some(account_s) = account {
                        rw.add_command_response(CommandResponse::Authorised);
                        *current_account = Some(account_s.to_account_session());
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
                Statement::Insert(insert_expr) => {
                    if let Some(database_s) = current_database {
                        if let Some(database) = database_manager.get_database_mut(database_s) {
                            if let Some(table) = database.get_table_mut(insert_expr.table) {
                                let len = insert_expr.columns.len();
                                let rows = insert_expr.values.len() / insert_expr.width;
                                if insert_expr.columns.is_empty() {
                                    if len == table.columns.len() {
                                        for row in 0..rows {
                                            let data = &insert_expr.values[len*row..(len+1)*row];
                                            for (i, column) in table.columns.iter().enumerate() {
                                                let mut out_bytes = vec![];
                                                let encoded = column.data_type.parse_from(data[i], &mut out_bytes).unwrap();
                                                

                                            }
                                        }
                                    }
                                } else {

                                }
                            }
                        }
                    }
                },
                Statement::Update(update_expr) => {
                    
                },
            }
        }
    }
}
