use crate::data_types::{data_type::DataType, data_type_enum::DataTypeEnum};

pub struct Table {
    column: Vec<Column>,
    row_size: usize,
    fixed_data: Vec<u8>, 
    tiers: [Tier; 6]
}

pub struct Column {
    name: String,
    data_type: DataTypeEnum,
}

pub struct Tier {
    data_size: usize,
    data: Vec<u8>,
}

pub struct Pointer {
    location: u32, //Tier = first 3, offset = last 29
}

