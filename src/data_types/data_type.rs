
pub trait DataType {
    fn parse_from(text: &str) -> Result<Vec<u8>, String> 
    where 
        Self: Sized;
    
    fn add_to(raw_bytes: &[u8], s: &mut String);
}

