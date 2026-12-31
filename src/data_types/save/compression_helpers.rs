

fn create_lit(byte_code: u8) -> u8 {
    byte_code & 0b0111_1111
}

// fn create_match(len: u8, dist: u8) -> u8 {

// }

fn create_short_rep() -> u8 {
    0b1100_0000
}

fn create_rep(i: u8, length: u16) -> (u16, u16) {
    let suffix = encode_length(length);

    (match i {
        0 => // SHORT REP
            0b1100<<12 | suffix,
        1 => // LONG REP
            0b1101<<12 | suffix,
        2 => 0b1110<<12 | suffix,
        3 => 0b11110<<11 | suffix >> 1,
        4 => 0b11111<<11 | suffix >> 1,
        _ => unreachable!()
    }, suffix)
}

fn encode_length(length: u16) -> u16 {
    if length < 10 {
        (length - 2) << 9
    } else if length < 18 {
        (0b10 << 10) | ((length - 10) << 7)
    } else if length < 274 {
        0b11 << 10 | ((length - 18) << 5)
    } else {
        unreachable!()
    }
}

// fn encode_distance(distance: u32) -> u32 {

// }

#[cfg(test)]
mod test {
    use crate::data_types::save::compression_helpers::{create_rep, create_short_rep};

    #[test]
    fn encoding_testing() {
        for i in 0..5 {
            for poss in [4, 15, 255] {
                let out = create_rep(i, poss);
                println!("{} {}: {:016b} {:016b}", i, poss, out.0, out.1);
            } 
        }

        println!("{:08b}", create_short_rep());
    }
}

