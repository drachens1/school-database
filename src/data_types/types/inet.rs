use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct InetDataType;
impl DataType for InetDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        let numbers = text.split(".");
        let count = numbers.clone().count();
        if count != 4 || count != 6 {
            return Err(format!("Invalid IP format, length is: {}", count))
        }
        for number in numbers {
            if let Ok(unumber) = number.parse::<u8>() {
                bytes.push(unumber);
            }
        }
        if count == 4 {
            bytes.push(0);
            bytes.push(0);
        }

        Ok(())
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {

    }
    
    fn fixed_size(&self) -> usize {
        4
    }
}
