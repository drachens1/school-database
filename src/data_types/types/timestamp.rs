use crate::data_types::data_type::DataType;
use crate::data_types::types::int::IntDataType;

#[derive(Clone)]
pub struct TimeStampDataType;
impl DataType for TimeStampDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {

    }
    
    fn fixed_size(&self) -> usize {
        todo!()
    }
}
