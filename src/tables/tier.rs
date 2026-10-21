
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


