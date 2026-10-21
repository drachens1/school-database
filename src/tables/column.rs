use crate::data_types::{data_type::DataType, data_type_enum::DataTypeEnum};

pub struct Column {
    pub name: String,
    pub relative_offset: usize,
    pub data_type: Box<dyn DataType + Send + Sync>,
}
