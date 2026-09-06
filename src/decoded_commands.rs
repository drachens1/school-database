
pub struct DecodedCommand<'command> {
    opcode: u16,
    args: Option<&'command [u8]>
}

pub struct DecodedCommand2<'command> {
    opcode: u16,
    args: Vec<CommandArg<'command>>,
}

pub enum CommandArg<'command> {
    Bytes(&'command [u8]),
    Command(DecodedCommand2<'command>)
}

