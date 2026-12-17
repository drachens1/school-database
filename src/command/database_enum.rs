use crate::command::expressions::where_::LogicalOperators;
use crate::data_types::data_type_enum::DataTypeEnum;

#[derive(Debug, PartialEq, Clone)]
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
    From,
    Bracket,
    Update,
    Set,
    Where,

    And,
    Or,
    Xor,
    Like,
    Between,
    In,

    Values,
    Insert,
    Into,

    Key,
    User,
    Database,
    Table,
    With,
    Not,
    Null,
    Primary,

    Logical(LogicalOperators),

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
            text if text.eq_ignore_ascii_case("Select") => Self::Select,
            text if text.eq_ignore_ascii_case("From") => Self::From,
            text if text.eq_ignore_ascii_case("Insert") => Self::Insert,
            text if text.eq_ignore_ascii_case("Into") => Self::Into,
            text if text.eq_ignore_ascii_case("Values") => Self::Values,
            text if text.eq_ignore_ascii_case("Where") => Self::Where,
            text if text.eq_ignore_ascii_case("Update") => Self::Update,
            text if text.eq_ignore_ascii_case("Set") => Self::Set,
            text if text.eq_ignore_ascii_case("And") => Self::And,
            text if text.eq_ignore_ascii_case("Or") => Self::Or,
            text if text.eq_ignore_ascii_case("Xor") => Self::Xor,
            text if text.eq_ignore_ascii_case("Like") => Self::Like,
            text if text.eq_ignore_ascii_case("In") => Self::In,
            text if text.eq_ignore_ascii_case("Between") => Self::Between,
            text if text.eq_ignore_ascii_case("(") || text.eq_ignore_ascii_case(")") || text.eq_ignore_ascii_case("),") => Self::Bracket,
            text if (text.starts_with('\'') || text.starts_with('\"')) && (text.ends_with('\"') || text.ends_with('\'')) => {
                if text.len() == 1 {
                    DatabaseToken::Char(text.chars().next().unwrap())
                } else {
                    DatabaseToken::Str(text.trim_matches(&['\"', '\''][..]))
                }
            },

            text if let Some(data_type) = DataTypeEnum::parse_entry_token(text) => 
                DatabaseToken::DataType(data_type),

            text => {
                match text {
                    "=" => DatabaseToken::Logical(LogicalOperators::Equal),
                    "<" => DatabaseToken::Logical(LogicalOperators::LessThan),
                    "<=" | "=<" => DatabaseToken::Logical(LogicalOperators::LessThanOrEqual),
                    ">" => DatabaseToken::Logical(LogicalOperators::GreaterThan),
                    ">=" | "=>" => DatabaseToken::Logical(LogicalOperators::GreaterThanOrEqual),
                    _ => DatabaseToken::Identifier(text.trim_matches(','))
                }
            }
        })
    }
}
