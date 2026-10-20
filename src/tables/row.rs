use crate::data_types::{data_type::DataType, data_type_enum::DataTypeEnum};

pub struct Table {
    pub column: Vec<Column>,
    pub row_size: usize,
    pub fixed_data: Vec<u8>, 
    pub tiers: [Tier; 6]
}

pub struct Column {
    pub name: String,
    pub data_type: Box<dyn DataType + Send + Sync>,
}

pub struct Tier {
    pub data_size: usize,
    pub data: Vec<u8>,
}

pub fn create_default_tiers() -> [Tier; 6] {
    [
        Tier {
            data_size: 4,
            data: vec![],
        },
        Tier {
            data_size: 8,
            data: vec![],
        },
        Tier {
            data_size: 16,
            data: vec![],
        },
        Tier {
            data_size: 32,
            data: vec![],
        },
        Tier {
            data_size: 64,
            data: vec![],
        },
        Tier {
            data_size: 128,
            data: vec![],
        },
    ]
}

pub struct Pointer {
    pub location: u32, //Tier = first 3, offset = last 29
}

