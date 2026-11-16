use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct InetDataType;
impl DataType for InetDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        todo!("add actual support for ipv6");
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
        let first = raw_bytes[0];
        let second = raw_bytes[1];
        let third = raw_bytes[2];
        let fourth = raw_bytes[3];
        let fifth = raw_bytes[4];
        let sixth = raw_bytes[5];

        if fifth==0 && sixth==0 {
            s.push_str(&format!("{}.{}.{}.{}", first, second, third, fourth));
        } else {
            s.push_str(&format!("{}.{}.{}.{}.{}.{}", first, second, third, fourth, fifth, sixth));
        }
    }
    
    fn fixed_size(&self) -> usize {
        6
    }
    
    fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
