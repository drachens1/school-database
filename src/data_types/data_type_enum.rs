use crate::data_types::types::inet::InetDataType;
use crate::data_types::types::money::MoneyDataType;
use crate::data_types::types::time::TimeDataType;
use crate::data_types::types::timestamp::TimeStampDataType;
use crate::data_types::types::unsignedinteger::UIntDataType;
use crate::data_types::data_type_enum::DataTypeEnum::{Decimal, Unsignedinteger};
use crate::data_types::types::bigint::BigIntDataType;
use crate::data_types::types::boolean::BooleanDataType;
use crate::data_types::types::decimal::DecimalDataType;
use crate::data_types::types::double::DoubleDataType;
use crate::data_types::types::enum_type::{EnumDataType, EnumRepresentation};
use crate::data_types::types::int::IntDataType;
use crate::data_types::types::smallint::SmallIntDataType;
use crate::data_types::types::text::TextDataType;
use crate::data_types::types::uuid::UuidDataType;
use crate::data_types::types::xml::XmlDataType;
use crate::data_types::types::yaml::YamlDataType;
use crate::data_types::{data_type::DataType, types::{bytea::Bytea, json::JsonDataType}};

#[derive(Clone, Debug)]
pub enum DataTypeEnum {
    Bigint,
    Boolean,
    Bytea,
    Decimal,
    Double,
    EnumType(EnumRepresentation),
    Inet,
    Int,
    Json,
    Jsonb,
    Money,
    Smallint,
    Text,
    Time,
    Timestamp,
    Unsignedinteger,
    Uuid,
    Xml,
    Yaml
}

impl DataTypeEnum {
    pub fn to_data_type(self) -> Box<dyn DataType + Send + Sync> {
        match self {
            DataTypeEnum::Bigint => BigIntDataType.as_data_type(),
            DataTypeEnum::Boolean => BooleanDataType.as_data_type(),
            DataTypeEnum::Bytea => Bytea.as_data_type(),
            DataTypeEnum::Decimal => DecimalDataType.as_data_type(),
            DataTypeEnum::Double => DoubleDataType.as_data_type(),
            DataTypeEnum::EnumType(enum_representation) => EnumDataType { options: enum_representation.options }.as_data_type(),
            DataTypeEnum::Inet => InetDataType.as_data_type(),
            DataTypeEnum::Int => IntDataType.as_data_type(),
            DataTypeEnum::Json => JsonDataType.as_data_type(),
            DataTypeEnum::Jsonb => todo!(),
            DataTypeEnum::Money => MoneyDataType.as_data_type(),
            DataTypeEnum::Smallint => SmallIntDataType.as_data_type(),
            DataTypeEnum::Text => TextDataType.as_data_type(),
            DataTypeEnum::Time => TimeDataType.as_data_type(),
            DataTypeEnum::Timestamp => TimeStampDataType.as_data_type(),
            DataTypeEnum::Unsignedinteger => UIntDataType.as_data_type(),
            DataTypeEnum::Uuid => UuidDataType.as_data_type(),
            DataTypeEnum::Xml => XmlDataType.as_data_type(),
            DataTypeEnum::Yaml => YamlDataType.as_data_type(),
        }
    }

    pub fn parse_entry_token(text: &str) -> Option<Self> {
        match text {
            text if text.eq_ignore_ascii_case("bigint") => Some(Self::Bigint),
            text if text.eq_ignore_ascii_case("boolean") || text.eq_ignore_ascii_case("bool") => Some(Self::Boolean),
            text if text.eq_ignore_ascii_case("bytea") => Some(Self::Bytea),
            text if text.eq_ignore_ascii_case("decimal") || text.eq_ignore_ascii_case("numeric") => Some(Self::Decimal),
            text if text.eq_ignore_ascii_case("double") || text.eq_ignore_ascii_case("double precision") => Some(Self::Double),
            text if text.eq_ignore_ascii_case("inet") => Some(Self::Inet),
            text if text.eq_ignore_ascii_case("int") || text.eq_ignore_ascii_case("integer") => Some(Self::Int),
            text if text.eq_ignore_ascii_case("json") => Some(Self::Json),
            text if text.eq_ignore_ascii_case("jsonb") => Some(Self::Jsonb),
            text if text.eq_ignore_ascii_case("money") => Some(Self::Money),
            text if text.eq_ignore_ascii_case("smallint") => Some(Self::Smallint),
            text if text.eq_ignore_ascii_case("text") || text.eq_ignore_ascii_case("varchar") => Some(Self::Text),
            text if text.eq_ignore_ascii_case("time") => Some(Self::Time),
            text if text.eq_ignore_ascii_case("timestamp") => Some(Self::Timestamp),
            text if text.eq_ignore_ascii_case("unsignedinteger") || text.eq_ignore_ascii_case("int unsigned") => Some(Self::Unsignedinteger),
            text if text.eq_ignore_ascii_case("uuid") => Some(Self::Uuid),
            text if text.eq_ignore_ascii_case("xml") => Some(Self::Xml),
            text if text.eq_ignore_ascii_case("yaml") => Some(Self::Yaml),
            text => {
                if let Some(text) = text.strip_prefix("enum(").and_then(|s| s.strip_suffix(')')) {
                    let options: Vec<String> = text.replace("'", "").split(',').map(|t| t.to_string()).collect();

                    Some(Self::EnumType(EnumRepresentation {
                        options,
                    }))
                } else {
                    None
                }
            }
        }
    }
}

