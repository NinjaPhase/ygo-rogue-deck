//! Smart shorts (rule `smart-shorts`): 0..=127 in one byte; 128..=32767 in two, big
//! end first, with the top bit of the first byte set.

/// The largest value a smart short holds.
pub const SMART_MAX: u16 = 0x7FFF;

/// Append `v` as a smart short.
pub fn put_smart(out: &mut Vec<u8>, v: u16) {
    assert!(v <= SMART_MAX, "smart short out of range: {v}");
    if v < 0x80 {
        out.push(v as u8);
    } else {
        out.push(0x80 | (v >> 8) as u8);
        out.push(v as u8);
    }
}

/// Read a smart short at `*pos`, moving past it.
pub fn get_smart(code: &[u8], pos: &mut usize) -> Result<u16, String> {
    let b = *code.get(*pos).ok_or("smart short past the end")?;
    if b < 0x80 {
        *pos += 1;
        return Ok(b as u16);
    }
    let lo = *code.get(*pos + 1).ok_or("smart short past the end")?;
    *pos += 2;
    Ok((((b & 0x7F) as u16) << 8) | lo as u16)
}

pub fn put_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

pub fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

pub fn put_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// A string: its UTF-8 length as a smart short, then the bytes.
pub fn put_str(out: &mut Vec<u8>, s: &str) {
    let len = u16::try_from(s.len()).ok().filter(|&n| n <= SMART_MAX).expect("string too long for bytecode");
    put_smart(out, len);
    out.extend_from_slice(s.as_bytes());
}

fn take<'a>(code: &'a [u8], pos: &mut usize, n: usize) -> Result<&'a [u8], String> {
    let s = code.get(*pos..*pos + n).ok_or("read past the end")?;
    *pos += n;
    Ok(s)
}

pub fn get_u16(code: &[u8], pos: &mut usize) -> Result<u16, String> {
    Ok(u16::from_le_bytes(take(code, pos, 2)?.try_into().expect("2 bytes")))
}

pub fn get_u32(code: &[u8], pos: &mut usize) -> Result<u32, String> {
    Ok(u32::from_le_bytes(take(code, pos, 4)?.try_into().expect("4 bytes")))
}

pub fn get_u64(code: &[u8], pos: &mut usize) -> Result<u64, String> {
    Ok(u64::from_le_bytes(take(code, pos, 8)?.try_into().expect("8 bytes")))
}

pub fn get_str(code: &[u8], pos: &mut usize) -> Result<String, String> {
    let n = get_smart(code, pos)? as usize;
    String::from_utf8(take(code, pos, n)?.to_vec()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smart_round_trips() {
        for v in [0u16, 1, 127, 128, 255, 256, 4000, 32767] {
            let mut out = Vec::new();
            put_smart(&mut out, v);
            assert_eq!(out.len(), if v < 128 { 1 } else { 2 }, "{v}");
            let mut pos = 0;
            assert_eq!(get_smart(&out, &mut pos).unwrap(), v);
            assert_eq!(pos, out.len());
        }
    }

    #[test]
    #[should_panic]
    fn smart_rejects_past_max() {
        put_smart(&mut Vec::new(), 32768);
    }
}
