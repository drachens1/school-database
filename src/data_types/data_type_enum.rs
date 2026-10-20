use crate::data_types::{data_type::DataType, types::{bytea::Bytea, json::JsonDataType}};

#[derive(Clone, Copy, Debug)]
pub enum DataTypeEnum {
    BIGINT,
    BOOLEAN,
    BYTEA,
    DECIMAL,
    DOUBLE,
    ENUM_TYPE,
    INET,
    INT,
    JSON,
    JSONB,
    MONEY,
    SMALLINT,
    TEXT,
    TIME,
    TIMESTAMP,
    UNSIGNEDINTEGER,
    UUID,
    XML,
    YAML
}

impl DataTypeEnum {
    pub fn parse_from<T>(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        match self {
            DataTypeEnum::JSON => JsonDataType::parse_from(text, bytes),
            DataTypeEnum::BYTEA => Bytea::parse_from(text, bytes),
        }
    }
}
