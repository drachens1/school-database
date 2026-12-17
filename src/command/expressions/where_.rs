use crate::command::{database_enum::DatabaseToken, database_token_reader::DatabaseTokenReader};

#[derive(Debug)]
pub struct WhereExpr<'command> {
    query: Query<'command>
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
    if let [ DatabaseToken::Between, DatabaseToken::DataType(a), DatabaseToken::And, DatabaseToken::DataType(a) ] = token_reader.remaining_num_advance(4) {

    }
    else if let [ DatabaseToken::Str(regex) ] = token_reader.remaining_num(1) {

    }
    else if let [ DatabaseToken::In, DatabaseToken::Bracket, DatabaseToken::DataType(left), DatabaseToken::DataType(right), DatabaseToken::Bracket ] = token_reader.remaining_num(5) {

    }
    else if let [ DatabaseToken::And ] = token_reader.remaining_num(1) {

    }
    else if let [ DatabaseToken::Or ] = token_reader.remaining_num(1) {

    }
    else if let [ DatabaseToken::Not ] = token_reader.remaining_num(1) {

    }
    else if let [ DatabaseToken::Xor ] = token_reader.remaining_num(1) {

    }
    else if let [ DatabaseToken::Blank, DatabaseToken::Logical(log), DatabaseToken::Blank ]= token_reader.remaining_num(3) {

    }

    None
}

