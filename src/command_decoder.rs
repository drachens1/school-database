
use crate::command::{database_enum::DatabaseToken, statement::Statement};

pub struct CommandDecoder;
impl CommandDecoder {
    pub fn tokenise_string<'command>(cmd: &'command str) -> Result<Vec<Vec<DatabaseToken<'command>>>, String> {
        if !cmd.contains(";") {
            return Err("No ; found".to_string());
        }

        cmd.split(";")
            .filter(|command| !command.trim().is_empty())
            .map(|command| {
                command.split_whitespace()
                .map(
                    DatabaseToken::parse_token
                )
                .collect()
            }).collect()
    }

    pub fn turn_the_tokens_into_a_command<'command>(cmd_tokens: &'command Vec<DatabaseToken<'command>>) -> Result<Statement<'command>, String> {
        if cmd_tokens.is_empty() {
            return Err("Commands is empty nothing to turn into a command".to_string());
        }
        if let Some(statement) = Statement::from_token(cmd_tokens) {
            println!("Found statement {:?}", statement);
            return Ok(statement)
        }
        Err(format!("No statement found, found {:?} instead", cmd_tokens))
    }
}
