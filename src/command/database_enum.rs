use crate::data_types::data_type_enum::DataTypeEnum;

#[derive(Debug, Clone)]
pub enum DatabaseToken<'command> {
    Ping,
    Create,
    Delete,
    Disable,
    Enable,
    Auth,
    Drop,
    Use,
    Select,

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
    Char(char),
    Str(&'command str),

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
                    DatabaseToken::Str(text.retain(|c| {!['\"', '\''].contains(&c)}))
                }
            },

            text if let Some(data_type) = DataTypeEnum::parse_entry_token(text) => 
                DatabaseToken::DataType(data_type),

            text => {
                DatabaseToken::Identifier(text)
            }
        })
    }
}
