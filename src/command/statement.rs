use crate::command::expressions::auth::{AuthExpr, KeyExpr, PasswordExpr};
use crate::command::expressions::create::DatabaseExpr;
use crate::command::expressions::delete::{DUserExpr, DeleteExpr};
use crate::command::expressions::disable::DisableExpr;
use crate::command::expressions::drop::DropExpr;
use crate::command::expressions::enable::EnableExpr;
use crate::command::expressions::insert::{InsertExpr};
use crate::command::expressions::select::{ColumnsReturnExpr, SelectExpr};
use crate::command::expressions::table::{ColumnTypeExpr, TableExpr};
use crate::command::expressions::update::UpdateExpr;
use crate::command::expressions::use_::UseExpr;
use crate::command::{database_enum::DatabaseToken, database_token_reader::DatabaseTokenReader, expressions::create::{CreateExpr, UserExpr}};

#[derive(Debug)]
pub enum Statement<'command> {
    Ping,
    Create(CreateExpr<'command>),
    Delete(DeleteExpr<'command>),
    Disable(DisableExpr<'command>),
    Auth(AuthExpr<'command>),
    Enable(EnableExpr<'command>),
    Drop(DropExpr<'command>),
    Use(UseExpr<'command>),
    Select(SelectExpr<'command>),
    Insert(InsertExpr<'command>),
    Update(UpdateExpr<'command>),
}

impl<'command> Statement<'command> {
    pub fn from_token(cmd_tokens: &'command Vec<DatabaseToken<'command>>) -> Option<Self> {
        let mut token_reader = DatabaseTokenReader::new(cmd_tokens);
        let database_token = token_reader.next();
        match database_token.unwrap() {
            DatabaseToken::Ping => Some(Self::Ping),
            DatabaseToken::Create => Some(Self::Create(CreateExpr {
                user_expr: if let [
                    DatabaseToken::User,
                    DatabaseToken::Str(name),
                    DatabaseToken::With,
                    DatabaseToken::Str(password),
                ] = token_reader.remaining_num(4) {
                    Some(UserExpr {
                        name,
                        password,
                    })
                } else {
                    None
                },
                database_expr: if let [
                    DatabaseToken::Database,
                    DatabaseToken::Identifier(name)
                ] = token_reader.remaining_num(2) {
                    Some(DatabaseExpr {
                        name
                    })
                } else {
                    None
                },
                table_expr: if let [
                    DatabaseToken::Table,
                    DatabaseToken::Identifier(name),
                    DatabaseToken::Bracket,
                ] = token_reader.remaining_num(3) {
                    Some(TableExpr {
                        name,
                        columns: {
                            let mut columns = vec![];
                            token_reader.advance(3);
                            while let [
                                DatabaseToken::Identifier(name),
                                DatabaseToken::DataType(data_type),
                            ] = token_reader.remaining_num_advance(2) {
                                let primary_key: bool = matches!(token_reader.remaining_num(2), [
                                    DatabaseToken::Primary,
                                    DatabaseToken::Key,
                                ]);
                                if primary_key {
                                    token_reader.advance(2);
                                }
                                let not_null: bool = matches!(token_reader.remaining_num(2), [
                                    DatabaseToken::Not,
                                    DatabaseToken::Null,
                                ]);

                                if not_null {
                                    token_reader.advance(2);
                                }
                                columns.push(ColumnTypeExpr {
                                    name,
                                    data_type: data_type.clone(),
                                    primary_key,
                                    not_null,
                                    default_value: None,
                                })
                            };
                            columns
                        }
                    })
                } else {
                    None
                },
            })),
            DatabaseToken::Delete => Some(Self::Delete(DeleteExpr { 
                user_expr: if let [
                    DatabaseToken::User,
                    DatabaseToken::Str(name),
                ] = token_reader.remaining_num(2) {
                    Some(DUserExpr {
                        name
                    })
                } else {
                    None
                }
            })),
            DatabaseToken::Disable => Some(Self::Disable(DisableExpr { 
                user_expr: if let [
                    DatabaseToken::User,
                    DatabaseToken::Str(name),
                ] = token_reader.remaining_num(2) {
                    Some(DUserExpr {
                        name
                    })
                } else {
                    None
                }
            })),
            DatabaseToken::Enable => Some(Self::Enable(EnableExpr { 
                user_expr: if let [
                    DatabaseToken::User,
                    DatabaseToken::Str(name),
                ] = token_reader.remaining_num(2) {
                    Some(DUserExpr {
                        name
                    })
                } else {
                    None
                }                                                                                         
            })),
            DatabaseToken::Auth => Some(Self::Auth(AuthExpr { 
                password_expr: if let [
                    DatabaseToken::User,
                    DatabaseToken::Str(name),
                    DatabaseToken::With,
                    DatabaseToken::Str(password),
                ] = token_reader.remaining_num(4) {
                    Some(PasswordExpr {
                        name,
                        password,
                    })
                } else {
                    None
                },
                key_expr: if let [
                    DatabaseToken::Key,
                    DatabaseToken::Str(key)
                ] = token_reader.remaining_num(2) {
                    Some(KeyExpr {
                        key
                    })
                } else {
                    None
                }
            })),
            DatabaseToken::Drop => Some(Self::Drop(DropExpr {
                database_expr: if let [
                    DatabaseToken::Database,
                    DatabaseToken::Str(name)
                ] = token_reader.remaining_num(2) {
                    Some(DatabaseExpr {
                        name
                    })
                } else {
                    None
                }
            })),
            DatabaseToken::Use => Some(Self::Use(UseExpr {
                name: if let [
                    DatabaseToken::Identifier(name)
                ] = token_reader.remaining_num(1) {
                    Some(name)
                } else {
                    None
                }
            })),
            DatabaseToken::Select => Some(Self::Select(SelectExpr {
                columns_return_expr: ColumnsReturnExpr {
                    columns: {
                        let mut columns = vec![];
                        while let [ DatabaseToken::Identifier(name) ] = token_reader.remaining_num(1) {
                            token_reader.advance(1);
                            columns.push(*name)
                        }
                        token_reader.advance(1);
                        Some(columns)
                    },
                },
                table: if let [ DatabaseToken::Identifier(name) ] = token_reader.remaining_num(1) {
                    name
                } else {
                    unimplemented!()
                },
            })),
            DatabaseToken::Insert => Some(Self::Insert({
                let mut width = 0;
                let insert = InsertExpr {
                table: {
                    token_reader.advance(1);
                    if let [ DatabaseToken::Identifier(name) ] = token_reader.remaining_num(1) {
                        name
                    } else {
                        unimplemented!()
                    }
                },
                columns: {
                    let mut columns = Vec::new();
                    token_reader.advance(1);
                    while let [ DatabaseToken::Identifier(column_name) ] = token_reader.remaining_num(1) {
                        columns.push(*column_name);   
                    }
                    token_reader.advance(1);
                    columns
                },
                values: {
                    token_reader.advance(1);
                    let mut values = Vec::new();
                    let mut done = false;
                    while let [DatabaseToken::Bracket ] = token_reader.remaining_num(1) {
                        token_reader.advance(1);
                        while [ DatabaseToken::Bracket ] != token_reader.remaining_num(1) 
                        && let [ DatabaseToken::Str(data) ] = token_reader.remaining_num(1) {
                            values.push(*data);
                            if !done {
                                width+=1
                            }
                        }
                        done = true
                    }

                    values
                },
                width,
            };
            insert})),
            DatabaseToken::Update => Some(Self::Update(UpdateExpr {
                table: if let [ DatabaseToken::Identifier(name) ] = token_reader.remaining_num(1) {
                    name 
                } else {
                    unimplemented!()
                },
                updates: vec![],
                where_expr: todo!(),
            })),
            _ => None
        }
    }
}
