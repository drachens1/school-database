
const MIN_MATCH: usize = 3;
const MIN_MATCH_U32: u32 = 3;
const MAX_MATCH: usize = u8::MAX as usize;
const TABLE_SIZE: usize = 1 << HASH_SIZE;
const HASH_SIZE: u32 = 15;
const HASH_MASK: u32 = TABLE_SIZE as u32 - 1;

fn compress_data(data: &[u8]) -> Vec<u8> {
    let mut pos = 0;
    let mut count = 0;
    let mut out_data = Vec::new();
    let mut table: [usize; TABLE_SIZE] = [usize::MAX; TABLE_SIZE];
    let mut last_flag = 0;
    let mut last_flag_index = 0;
    let mut last_flag_data = [false; 8];
    let mut is_flag = true;

    while pos < data.len() {
        if count % 8 == 0 && is_flag {
            if !out_data.is_empty() {
                out_data[last_flag] = create_flag(last_flag_data);
            }
            last_flag = out_data.len();
            out_data.push(0);
            last_flag_index = 0;
            is_flag = false;
            continue;
        } else {
            is_flag = true;
        }
        count += 1;

        if pos + MIN_MATCH > data.len() {
            last_flag_data[last_flag_index..].fill(false);
            out_data.extend_from_slice(&data[pos..data.len()]);
            break;
        }
        let current_pos = pos;
        let hash = get_hash(data, pos);
        let old_pos = table[hash];
        if old_pos != usize::MAX && data[old_pos..old_pos+MIN_MATCH] == data[pos..pos+MIN_MATCH]{
            let distance = (pos - old_pos) as u32;
            let mut length = MIN_MATCH;
            for offset in MIN_MATCH..MAX_MATCH {
                let old_offset = old_pos+offset;
                let pos_offset = pos+offset;
                if pos_offset+MIN_MATCH>data.len() {
                    break;
                }
                if data[old_offset..old_offset+MIN_MATCH] != data[pos_offset..pos_offset+MIN_MATCH] {
                    break;
                }
                length+=1;
            }
            create_match_byte(length as u32, distance, &mut out_data);
            pos+=length;
            last_flag_data[last_flag_index] = true;
        } else {
            out_data.push(data[pos]);
            last_flag_data[last_flag_index] = false;
            pos+=1;
        }

        table[hash] = current_pos;
        last_flag_index+=1;
    }

    if !out_data.is_empty() && is_flag {
        out_data[last_flag] = create_flag(last_flag_data);
    }

    out_data
}

fn decompress_data(data: &[u8]) -> Vec<u8> {
    let mut pos = 0;
    let mut count = 0;
    let mut out = Vec::new();
    let mut flag = [false; 8];
    let mut flag_i = 0;
    let mut is_flag = true;
    
    while pos < data.len() {
        if count % 8 == 0 && is_flag {
            flag = extract_flag(data[pos]);
            flag_i = 0;
            pos+=1;
            is_flag = false;
            continue;
        } else {
            is_flag = true;
        }

        if flag[flag_i] { // Match
            let (length, distance, new_pos) = read_match_byte(pos, data);
            let copy_pos = out.len() - distance as usize;
            pos = new_pos;
            let new_data = out[copy_pos..copy_pos+length as usize].to_vec();
            out.extend_from_slice(&new_data);
        } else { // Literal
            out.push(data[pos]);
            pos+=1;
        }

        flag_i+=1;
        count+=1;
    }

    out
}

fn extract_flag(data: u8) -> [bool; 8] {
    let mut out = [false; 8];
    for bit in 0..8 {
        out[bit as usize] = (data >> bit) & 1 == 1;
    }
    out
}

fn create_flag(data: [bool; 8]) -> u8 {
    let mut byte = 0;
    for bit in 0..8 {
        byte |= if data[bit] { 1 } else { 0 } << bit;
    }
    byte
}

fn create_match_byte(length: u32, distance: u32, out: &mut Vec<u8>) {
    write_varint(length - MIN_MATCH_U32, out);
    write_varint(distance, out);
}

fn read_match_byte(pos: usize, data: &[u8]) -> (u32, u32, usize) {
    let (length, pos) = read_varint(pos, data);
    let (distance, pos) = read_varint(pos, data);
    (length+MIN_MATCH_U32, distance, pos)
}

fn get_hash(data: &[u8], pos: usize) -> usize {
    let key = ((data[pos] as u32) << 16) | ((data[pos + 1] as u32) << 8) | (data[pos + 2] as u32);
    let index = (key.wrapping_mul(0x9E37_79B1) >> (32 - HASH_SIZE)) & HASH_MASK;

    index as usize
}

fn write_varint(mut v: u32, out: &mut Vec<u8>) {
    loop {
        let b = v as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            break
        }
        out.push(b | 0x80)
    }
}

fn read_varint(mut pos: usize, out: &[u8]) -> (u32, usize) {
    let mut value = 0;
    let mut shift = 0;
    loop {
        let b = out[pos];
        value += ((b & 0x7F) as u32) << shift;
        if b & 0x80 == 0 {
            break;
        }
        shift+=7;
        pos+=1;
    }
    (value, pos + 1)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn var_test() {
        let bytes = b"Hi my name is Tom and I am doing my computer science NEA, Hi my name is Tom and I am doing my computer science NEA, ";
        let out = compress_data(bytes);
        let saved = (out.len() as f32 / bytes.len() as f32) * 100.0;
        println!("Length {} so thats {:.2}%, {}", out.len(), saved, bytes.len());
        let decomp = decompress_data(&out);
        println!("Length A {} B {}", bytes.len(), decomp.len());

        let left = String::from_utf8_lossy(bytes);
        let right = String::from_utf8_lossy(&decomp);
        assert_eq!(left, right, "\nraw left:  {:?}\nraw right: {:?}", bytes, decomp);
    }
}

