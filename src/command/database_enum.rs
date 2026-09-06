
#[derive(Debug)]
pub enum DatabaseToken<'command> {
    Ping,
    Create,
    User,
    With,

    Int(i32),
    Float(f32),
    Char(char),
    Str(&'command str),
    Bytes(&'command [u8]),
}

impl<'command> DatabaseToken<'command> {
    pub fn parse_token(text: &'command str) -> Result<Self, String> {
        Ok(match text {
            text if text.eq_ignore_ascii_case("ping") => Self::Ping,
            text if text.eq_ignore_ascii_case("create") => Self::Create,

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
                    return Err(format!("Unknown token {}", text));
                }
            }
        })
    }
}

#[derive(Copy, Clone)]
pub enum BlankDatabaseToken {
    Ping,
    Create,
    User,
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
