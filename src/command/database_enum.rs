use crate::data_types::data_type_enum::DataTypeEnum;


#[derive(Debug, Clone, Copy)]
pub enum DatabaseToken<'command> {
    Ping,
    Create,
    Delete,
    Disable,
    Enable,
    Auth,
    Drop,
    Use,

    Key,
    User,
    Database,
    Table,
    With,
    Not,
    Null,
    Primary,

    DataType(DataTypeEnum),

    Identifier(&'command str),
    Int(i32),
    Float(f32),
    Char(char),
    Str(&'command str),
    Bytes(&'command [u8]),

    Blank,
}

impl<'command> DatabaseToken<'command> {
    pub fn parse_token(text: &'command str) -> Result<Self, String> {
        Ok(match text {
            text if text.eq_ignore_ascii_case("ping") => Self::Ping,
            text if text.eq_ignore_ascii_case("create") => Self::Create,
            text if text.eq_ignore_ascii_case("delete") => Self::Delete,
            text if text.eq_ignore_ascii_case("disable") => Self::Disable,
            text if text.eq_ignore_ascii_case("enable") => Self::Enable,
            text if text.eq_ignore_ascii_case("auth") => Self::Auth,
            text if text.eq_ignore_ascii_case("drop") => Self::Drop,
            text if text.eq_ignore_ascii_case("use") => Self::Use,
            text if text.eq_ignore_ascii_case("user") => Self::User,
            text if text.eq_ignore_ascii_case("key") => Self::Key,
            text if text.eq_ignore_ascii_case("database") => Self::Database,
            text if text.eq_ignore_ascii_case("with") => Self::With,
            text if text.eq_ignore_ascii_case("table") => Self::Table,
            text if text.eq_ignore_ascii_case("Not") => Self::Not,
            text if text.eq_ignore_ascii_case("Null") => Self::Null,
            text if text.eq_ignore_ascii_case("Primary") => Self::Primary,

            text if (text.starts_with('\'') || text.starts_with('\"')) && (text.ends_with('\"') || text.ends_with('\'')) => {
                if text.len() == 1 {
                    DatabaseToken::Char(text.chars().next().unwrap())
                } else {
                    DatabaseToken::Str(text)
                }
            },

            _ => {
                if let Ok(i) = text.parse::<i32>() {
                    DatabaseToken::Int(i)
                } else if let Ok(f) = text.parse::<f32>() {
                    DatabaseToken::Float(f)
                } else {
                    DatabaseToken::Identifier(text)
                }
            }
        })
    }
}

#[derive(Copy, Clone)]
pub enum BlankDatabaseToken {
    Ping,
    Create,
    Delete,
    Disable,
    Enable,
    Auth,
    Drop,
    Use,

    Key,
    User,
    Database,
    With,

    Int,
    Float,
    Char,
    Str,
    Bytes,
}

impl<'command> PartialEq<BlankDatabaseToken> for DatabaseToken<'command> {
    fn eq(&self, other: &BlankDatabaseToken) -> bool {
        matches!(
            (self, other),
            (DatabaseToken::Ping, BlankDatabaseToken::Ping)
                | (DatabaseToken::Create, BlankDatabaseToken::Create)
                | (DatabaseToken::Delete, BlankDatabaseToken::Delete)
                | (DatabaseToken::Disable, BlankDatabaseToken::Disable)
                | (DatabaseToken::Enable, BlankDatabaseToken::Enable)
                | (DatabaseToken::Auth, BlankDatabaseToken::Auth)
                | (DatabaseToken::Drop, BlankDatabaseToken::Drop)
                | (DatabaseToken::Use, BlankDatabaseToken::Use)
                | (DatabaseToken::Key, BlankDatabaseToken::Key)
                | (DatabaseToken::User, BlankDatabaseToken::User)
                | (DatabaseToken::With, BlankDatabaseToken::With)
                | (DatabaseToken::Database, BlankDatabaseToken::Database)
                | (DatabaseToken::Int(_), BlankDatabaseToken::Int)
                | (DatabaseToken::Float(_), BlankDatabaseToken::Float)
                | (DatabaseToken::Char(_), BlankDatabaseToken::Char)
                | (DatabaseToken::Str(_), BlankDatabaseToken::Str)
                | (DatabaseToken::Bytes(_), BlankDatabaseToken::Bytes)
        )
    }
}

impl<'command> PartialEq<DatabaseToken<'command>> for BlankDatabaseToken {
    fn eq(&self, other: &DatabaseToken<'command>) -> bool {
        other == self
    }
}
