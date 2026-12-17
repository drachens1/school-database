
#[derive(Clone, Copy)]
pub struct TablePointer(
    u32 //Tier = first 3, offset = last 29
);

impl TablePointer {
    pub fn new(tier: u32, offset: u32) -> Self {
        Self(
            tier << 29 | offset
        )
    }

    pub fn from_u8(d: &[u8]) -> (u32, u32) {
        todo!()   
    }

    pub fn to_u8(&self) -> [u8; 4] {
        self.0.to_le_bytes()
    }
}

