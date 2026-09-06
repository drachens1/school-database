use std::f32::NAN;

use crate::command::database_enum::BlankDatabaseToken;
use crate::command::{database_enum::DatabaseToken, database_token_reader::DatabaseTokenReader, expressions::create::{CreateExpr, UserExpr}};

#[derive(Debug)]
pub enum Statement<'command> {
    Ping,
    Select(Select),
    Create(CreateExpr<'command>),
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
