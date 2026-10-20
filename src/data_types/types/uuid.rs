use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct UuidDataType;
impl DataType for UuidDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {

    }
}
