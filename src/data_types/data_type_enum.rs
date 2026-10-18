use crate::data_types::{data_type::DataType, types::{bytea::Bytea, json::JsonDataType}};

#[derive(Clone, Copy, Debug)]
pub enum DataTypeEnum {
    JSON,
    BYTEA,
}

impl DataTypeEnum {
    pub fn parse_from<T>(&self, text: &str) -> Result<Vec<u8>, String> {
        match self {
            DataTypeEnum::JSON => JsonDataType::parse_from(text),
            DataTypeEnum::BYTEA => Bytea::parse_from(text),
        }
    }
}
