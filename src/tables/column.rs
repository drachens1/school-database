use crate::data_types::data_type_enum::DataTypeEnum;

pub struct Column {
    pub name: String,
    pub relative_offset: usize,
    pub relative_end: usize,
    pub data_type: DataTypeEnum,
}
