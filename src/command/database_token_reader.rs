use crate::command::database_enum::{BlankDatabaseToken, DatabaseToken};

pub struct DatabaseTokenReader<'command> {
    cmd_tokens: &'command Vec<DatabaseToken<'command>>,
    index: usize,
}

impl<'command> DatabaseTokenReader<'command> {
    pub fn new(cmd_tokens: &'command Vec<DatabaseToken<'command>>) -> Self {
        Self {
            cmd_tokens,
            index: 0
        }
    }

    pub fn next(&mut self) -> Option<&'command DatabaseToken<'command>> {
        let token = self.cmd_tokens.get(self.index);
        self.index += 1;
        token
    }

    pub fn remaining(&self) -> &'command [DatabaseToken<'command>] {
        &self.cmd_tokens[self.index..]
    }

    pub fn remaining_num(&self, count: usize) -> &'command [DatabaseToken<'command>] {
        let start = self.index.min(self.cmd_tokens.len());
        let end = (self.index + count).min(self.cmd_tokens.len());
        
        &self.cmd_tokens[start..end]
    }

    pub fn remaining_num_advance(&mut self, count: usize) -> &'command [DatabaseToken<'command>] {
        let tokens = &self.cmd_tokens[self.index..self.index+count];
        self.advance(count);
        tokens
    }

    pub fn cmd_tokens(&self) -> &'command Vec<DatabaseToken<'command>> {
        self.cmd_tokens
    }

    pub fn advance(&mut self, count: usize) {
        self.index = (self.index + count).min(self.cmd_tokens.len());
    }

    pub fn is_next(&self, db_token: BlankDatabaseToken) -> bool {
        if let Some(cmd_token) = self.cmd_tokens.get(self.index) {
            return &db_token == cmd_token
        }
        false
    }
}
