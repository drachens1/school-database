use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct InetDataType;
impl DataType for InetDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        for number in text.replace("\'", "").split(".") {
            if let Ok(unumber) = number.parse::<u8>() {
                bytes.push(unumber);
            }
        }

        Ok(())
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {

    }
}
