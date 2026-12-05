use crate::data_types::types::bigint::BigIntDataType;
use crate::data_types::types::boolean::BooleanDataType;
use crate::data_types::types::decimal::DecimalDataType;
use crate::data_types::types::double::DoubleDataType;
use crate::data_types::types::enum_type::{EnumDataType, EnumRepresentation};
use crate::data_types::types::inet::InetDataType;
use crate::data_types::types::int::IntDataType;
use crate::data_types::types::jsonb::JsonbDataType;
use crate::data_types::types::money::MoneyDataType;
use crate::data_types::types::smallint::SmallIntDataType;
use crate::data_types::types::text::TextDataType;
use crate::data_types::types::time::TimeDataType;
use crate::data_types::types::timestamp::TimeStampDataType;
use crate::data_types::types::unsignedinteger::UIntDataType;
use crate::data_types::types::uuid::UuidDataType;
use crate::data_types::types::xml::XmlDataType;
use crate::data_types::types::yaml::YamlDataType;
use crate::data_types::{types::{bytea::Bytea, json::JsonDataType}};

#[derive(Clone, PartialEq, Debug)]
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
            text if text.eq_ignore_ascii_case("text") || text.to_lowercase().contains("varchar") => Some(Self::Text),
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
    
pub fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String>
    where
        Self: Sized,
    {
        match self {
            DataTypeEnum::Bigint => BigIntDataType::parse_from(text, bytes),
            DataTypeEnum::Boolean => BooleanDataType::parse_from(text, bytes),
            DataTypeEnum::Bytea => Bytea::parse_from(text, bytes),
            DataTypeEnum::Decimal => DecimalDataType::parse_from(text, bytes),
            DataTypeEnum::Double => DoubleDataType::parse_from(text, bytes),
            DataTypeEnum::EnumType(enum_representation) => {
                EnumDataType::parse_from(&enum_representation.options, text, bytes)
            }
            DataTypeEnum::Inet => InetDataType::parse_from(text, bytes),
            DataTypeEnum::Int => IntDataType::parse_from(text, bytes),
            DataTypeEnum::Json => JsonDataType::parse_from(text, bytes),
            DataTypeEnum::Jsonb => JsonbDataType::parse_from(text, bytes),
            DataTypeEnum::Money => MoneyDataType::parse_from(text, bytes),
            DataTypeEnum::Smallint => SmallIntDataType::parse_from(text, bytes),
            DataTypeEnum::Text => TextDataType::parse_from(text, bytes),
            DataTypeEnum::Time => TimeDataType::parse_from(text, bytes),
            DataTypeEnum::Timestamp => TimeStampDataType::parse_from(text, bytes),
            DataTypeEnum::Unsignedinteger => UIntDataType::parse_from(text, bytes),
            DataTypeEnum::Uuid => UuidDataType::parse_from(text, bytes),
            DataTypeEnum::Xml => XmlDataType::parse_from(text, bytes),
            DataTypeEnum::Yaml => YamlDataType::parse_from(text, bytes),
        }
    }

    pub fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        match self {
            DataTypeEnum::Bigint => BigIntDataType::add_to(raw_bytes, s),
            DataTypeEnum::Boolean => BooleanDataType::add_to(raw_bytes, s),
            DataTypeEnum::Bytea => Bytea::add_to(raw_bytes, s),
            DataTypeEnum::Decimal => DecimalDataType::add_to(raw_bytes, s),
            DataTypeEnum::Double => DoubleDataType::add_to(raw_bytes, s),
            DataTypeEnum::EnumType(enum_representation) => {
                EnumDataType::add_to(&enum_representation.options, raw_bytes, s)
            }
            DataTypeEnum::Inet => InetDataType::add_to(raw_bytes, s),
            DataTypeEnum::Int => IntDataType::add_to(raw_bytes, s),
            DataTypeEnum::Json => JsonDataType::add_to(raw_bytes, s),
            DataTypeEnum::Jsonb => JsonbDataType::add_to(raw_bytes, s),
            DataTypeEnum::Money => MoneyDataType::add_to(raw_bytes, s),
            DataTypeEnum::Smallint => SmallIntDataType::add_to(raw_bytes, s),
            DataTypeEnum::Text => TextDataType::add_to(raw_bytes, s),
            DataTypeEnum::Time => TimeDataType::add_to(raw_bytes, s),
            DataTypeEnum::Timestamp => TimeStampDataType::add_to(raw_bytes, s),
            DataTypeEnum::Unsignedinteger => UIntDataType::add_to(raw_bytes, s),
            DataTypeEnum::Uuid => UuidDataType::add_to(raw_bytes, s),
            DataTypeEnum::Xml => XmlDataType::add_to(raw_bytes, s),
            DataTypeEnum::Yaml => YamlDataType::add_to(raw_bytes, s),
        }
    }

    pub fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        match self {
            DataTypeEnum::Bigint => BigIntDataType::save_to(data, output),
            DataTypeEnum::Boolean => BooleanDataType::save_to(data, output),
            DataTypeEnum::Bytea => Bytea::save_to(data, output),
            DataTypeEnum::Decimal => DecimalDataType::save_to(data, output),
            DataTypeEnum::Double => DoubleDataType::save_to(data, output),
            DataTypeEnum::EnumType(enum_representation) => {
                EnumDataType::save_to(&enum_representation.options, data, output)
            }
            DataTypeEnum::Inet => InetDataType::save_to(data, output),
            DataTypeEnum::Int => IntDataType::save_to(data, output),
            DataTypeEnum::Json => JsonDataType::save_to(data, output),
            DataTypeEnum::Jsonb => JsonbDataType::save_to(data, output),
            DataTypeEnum::Money => MoneyDataType::save_to(data, output),
            DataTypeEnum::Smallint => SmallIntDataType::save_to(data, output),
            DataTypeEnum::Text => TextDataType::save_to(data, output),
            DataTypeEnum::Time => TimeDataType::save_to(data, output),
            DataTypeEnum::Timestamp => TimeStampDataType::save_to(data, output),
            DataTypeEnum::Unsignedinteger => UIntDataType::save_to(data, output),
            DataTypeEnum::Uuid => UuidDataType::save_to(data, output),
            DataTypeEnum::Xml => XmlDataType::save_to(data, output),
            DataTypeEnum::Yaml => YamlDataType::save_to(data, output),
        }
    }

    pub fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        match self {
            DataTypeEnum::Bigint => BigIntDataType::load_from(input, data),
            DataTypeEnum::Boolean => BooleanDataType::load_from(input, data),
            DataTypeEnum::Bytea => Bytea::load_from(input, data),
            DataTypeEnum::Decimal => DecimalDataType::load_from(input, data),
            DataTypeEnum::Double => DoubleDataType::load_from(input, data),
            DataTypeEnum::EnumType(enum_representation) => {
                EnumDataType::load_from(&enum_representation.options, input, data)
            }
            DataTypeEnum::Inet => InetDataType::load_from(input, data),
            DataTypeEnum::Int => IntDataType::load_from(input, data),
            DataTypeEnum::Json => JsonDataType::load_from(input, data),
            DataTypeEnum::Jsonb => JsonbDataType::load_from(input, data),
            DataTypeEnum::Money => MoneyDataType::load_from(input, data),
            DataTypeEnum::Smallint => SmallIntDataType::load_from(input, data),
            DataTypeEnum::Text => TextDataType::load_from(input, data),
            DataTypeEnum::Time => TimeDataType::load_from(input, data),
            DataTypeEnum::Timestamp => TimeStampDataType::load_from(input, data),
            DataTypeEnum::Unsignedinteger => UIntDataType::load_from(input, data),
            DataTypeEnum::Uuid => UuidDataType::load_from(input, data),
            DataTypeEnum::Xml => XmlDataType::load_from(input, data),
            DataTypeEnum::Yaml => YamlDataType::load_from(input, data),
        }
    }

    pub fn fixed_size(&self) -> usize {
        match self {
            DataTypeEnum::Bigint => BigIntDataType::fixed_size(),
            DataTypeEnum::Boolean => BooleanDataType::fixed_size(),
            DataTypeEnum::Bytea => Bytea::fixed_size(),
            DataTypeEnum::Decimal => DecimalDataType::fixed_size(),
            DataTypeEnum::Double => DoubleDataType::fixed_size(),
            DataTypeEnum::EnumType(enum_representation) => {
                EnumDataType::fixed_size(&enum_representation.options)
            }
            DataTypeEnum::Inet => InetDataType::fixed_size(),
            DataTypeEnum::Int => IntDataType::fixed_size(),
            DataTypeEnum::Json => JsonDataType::fixed_size(),
            DataTypeEnum::Jsonb => JsonbDataType::fixed_size(),
            DataTypeEnum::Money => MoneyDataType::fixed_size(),
            DataTypeEnum::Smallint => SmallIntDataType::fixed_size(),
            DataTypeEnum::Text => TextDataType::fixed_size(),
            DataTypeEnum::Time => TimeDataType::fixed_size(),
            DataTypeEnum::Timestamp => TimeStampDataType::fixed_size(),
            DataTypeEnum::Unsignedinteger => UIntDataType::fixed_size(),
            DataTypeEnum::Uuid => UuidDataType::fixed_size(),
            DataTypeEnum::Xml => XmlDataType::fixed_size(),
            DataTypeEnum::Yaml => YamlDataType::fixed_size(),
        }
    }
}

