
pub trait DataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> 
    where 
        Self: Sized;
    
    fn add_to(&self, raw_bytes: &[u8], s: &mut String);

    fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String>;

    fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String>;

    fn fixed_size(&self) -> usize;

    fn as_data_type(self) -> Box<dyn DataType + Send + Sync> 
    where
        Self: Clone + Send + Sync + 'static,
    {
        Box::new(self)
    }
}

