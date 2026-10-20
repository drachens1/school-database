
pub trait DataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> 
    where 
        Self: Sized;
    
    fn add_to(&self, raw_bytes: &[u8], s: &mut String);
}

