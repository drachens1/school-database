
pub trait DataType<'command> {
    fn parse_from(text: &'command str) -> Result<Self, String> 
    where 
        Self: std::marker::Sized;
    
    fn add_to(&self, s: &mut String);
}

