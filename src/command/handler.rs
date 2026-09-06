use crate::command::statement::Statement;


pub struct CommandHandler;
impl CommandHandler {
    pub fn handle_command(statement: &'_ Statement) -> Vec<u8> {
        match statement {
            Statement::Ping => b"Pong".to_vec(),
            Statement::Select(select) => todo!(),
            Statement::Create(create) => todo!()
        }
    }
}
