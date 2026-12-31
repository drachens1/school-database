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
    None,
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
    let mut current_query = Query::None;
    if let [ DatabaseToken::Like ] = token_reader.remaining_num(1) {
        //current_query = Query::Like(())
    }
    else if let [ DatabaseToken::In ] = token_reader.remaining_num(1) {
        if let [ DatabaseToken::Bracket ] = token_reader.remaining_num(1) {
            //current_query = Query::In(())

        }
    }
    else if let [ DatabaseToken::Between ] = token_reader.remaining_num(1) {
        //current_query = Query::Between((), ())
    }
    else if let [ DatabaseToken::And ] = token_reader.remaining_num(1) {
        //current_query = Query::And((), ())
    }
    else if let [ DatabaseToken::Or ] = token_reader.remaining_num(1) {
        //current_query = Query::Xor((), ())
    }
    else if let [ DatabaseToken::Not ] = token_reader.remaining_num(1) {
        //current_query = Query::Not(())
    }
    else if let [ DatabaseToken::Xor ] = token_reader.remaining_num(1) {
        //current_query = Query::Xor((), ())
    }

    None
}

