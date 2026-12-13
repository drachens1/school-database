use crate::command::{database_enum::DatabaseToken, database_token_reader::DatabaseTokenReader};


#[derive(Debug)]
pub struct WhereExpr<'command> {
    to_be_named: Query<'command>
}

#[derive(Debug)]
pub enum Query<'command> {
    Compare(&'command str, LogicalOperators, &'command str),
    Like(&'command str),
    In(Vec<&'command str>),
    Between(&'command str, &'command str),
    And(Box<Query<'command>>, Box<Query<'command>>),
    Or(Box<Query<'command>>, Box<Query<'command>>),
    Not(Box<Query<'command>>),
    Xor(Box<Query<'command>>, Box<Query<'command>>),
    Is(Box<Query<'command>>),
}

#[derive(Debug, PartialEq, Clone)]
pub enum LogicalOperators {
    Equal,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
}

pub fn create_where_expr<'command>(token_reader: &mut DatabaseTokenReader) -> Option<WhereExpr<'command>> {
    if let [  ] = token_reader.remaining_num_advance(3) {
        
    }


    None
}

