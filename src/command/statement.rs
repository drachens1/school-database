use crate::command::expressions::auth::{AuthExpr, KeyExpr, PasswordExpr};
use crate::command::expressions::delete::{DUserExpr, DeleteExpr};
use crate::command::expressions::disable::DisableExpr;
use crate::command::expressions::enable::EnableExpr;
use crate::command::{database_enum::DatabaseToken, database_token_reader::DatabaseTokenReader, expressions::create::{CreateExpr, UserExpr}};

#[derive(Debug)]
pub enum Statement<'command> {
    Ping,
    Select(Select),
    Create(CreateExpr<'command>),
    Delete(DeleteExpr<'command>),
    Disable(DisableExpr<'command>),
    Auth(AuthExpr<'command>),
    Enable(EnableExpr<'command>),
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
                }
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
            _ => None
        }
    }
}

#[derive(Debug)]
pub struct Select {
    where_expr: Option<WhereExpr>
}

#[derive(Debug)]
pub struct WhereExpr {

}
