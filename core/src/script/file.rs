//! `cards.dat` and `cards.idx` (`COMPILE.md`).
//!
//! `cards.idx`: "YGOI", the version (3 bytes), the key type (0: card
//! codes), the entry count (`u32`), padded to 16 bytes; then 12-byte
//! entries `{code u32, offset u64}` sorted by code, for a binary search.
//!
//! `cards.dat`: "YGOD", the version, the source map (the `.ygo` files, then
//! spans `{start u64, end u64, file u16, line u32}`), then the entries,
//! each its length (`u32`) and its bytecode. Numbers are little end first.

use super::compile::CardCode;
use super::smart::*;

pub const DAT_MAGIC: &[u8; 4] = b"YGOD";
pub const IDX_MAGIC: &[u8; 4] = b"YGOI";
const IDX_HEADER: usize = 16;
const IDX_ENTRY: usize = 12;
const SPAN_SIZE: usize = 8 + 8 + 2 + 4;

/// The game's version as the files carry it (rule `file-version`).
pub fn game_version() -> [u8; 3] {
    let mut v = env!("CARGO_PKG_VERSION").split('.').map(|p| p.parse::<u8>().unwrap_or(0));
    [v.next().unwrap_or(0), v.next().unwrap_or(0), v.next().unwrap_or(0)]
}

/// One source-map span: the bytes `start..end` of `cards.dat` came from
/// line `line` of `files[file]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: u64,
    pub end: u64,
    pub file: u16,
    pub line: u32,
}

/// Write the two files for `cards` (each with the index of its source in
/// `files`), sorted by card code.
pub fn write(version: [u8; 3], files: &[String], cards: &[(CardCode, u16)]) -> (Vec<u8>, Vec<u8>) {
    let mut cards: Vec<&(CardCode, u16)> = cards.iter().collect();
    cards.sort_by_key(|(c, _)| c.code);
    let span_count: usize = cards.iter().map(|(c, _)| c.spans.len()).sum();
    let header_len = 4 + 3 + 2 + files.iter().map(|f| 2 + f.len()).sum::<usize>() + 4 + span_count * SPAN_SIZE;
    let mut dat = Vec::new();
    dat.extend_from_slice(DAT_MAGIC);
    dat.extend_from_slice(&version);
    put_u16(&mut dat, files.len() as u16);
    for f in files {
        put_u16(&mut dat, f.len() as u16);
        dat.extend_from_slice(f.as_bytes());
    }
    put_u32(&mut dat, span_count as u32);
    let mut offsets = Vec::new();
    let mut at = header_len as u64;
    for (c, file) in &cards {
        offsets.push((c.code, at));
        let code_at = at + 4;
        for &(s, e, line) in &c.spans {
            put_u64(&mut dat, code_at + s as u64);
            put_u64(&mut dat, code_at + e as u64);
            put_u16(&mut dat, *file);
            put_u32(&mut dat, line);
        }
        at += 4 + c.bytes.len() as u64;
    }
    debug_assert_eq!(dat.len(), header_len);
    for (c, _) in &cards {
        put_u32(&mut dat, c.bytes.len() as u32);
        dat.extend_from_slice(&c.bytes);
    }
    let mut idx = Vec::new();
    idx.extend_from_slice(IDX_MAGIC);
    idx.extend_from_slice(&version);
    idx.push(0);
    put_u32(&mut idx, offsets.len() as u32);
    idx.resize(IDX_HEADER, 0);
    for (code, off) in offsets {
        put_u32(&mut idx, code);
        put_u64(&mut idx, off);
    }
    (dat, idx)
}

/// `cards.dat` and `cards.idx`, read.
#[derive(Debug, Clone, Default)]
pub struct DatFile {
    pub version: [u8; 3],
    pub files: Vec<String>,
    pub spans: Vec<Span>,
    dat: Vec<u8>,
    idx: Vec<u8>,
}

impl DatFile {
    /// Read the files, refusing another game version's (rule `file-version`).
    pub fn read(dat: Vec<u8>, idx: Vec<u8>, version: [u8; 3]) -> Result<Self, String> {
        if dat.get(..4) != Some(DAT_MAGIC) || idx.get(..4) != Some(IDX_MAGIC) {
            return Err("not a cards.dat / cards.idx pair".into());
        }
        let dv = [dat[4], dat[5], dat[6]];
        let iv = [idx[4], idx[5], idx[6]];
        if dv != version || iv != version {
            return Err(format!(
                "compiled for version {}.{}.{}, the game is {}.{}.{}: recompile the scripts (ygoc)",
                dv[0], dv[1], dv[2], version[0], version[1], version[2]
            ));
        }
        if idx.get(7) != Some(&0) {
            return Err("cards.idx is not keyed by card code".into());
        }
        let mut pos = 8;
        let count = get_u32(&idx, &mut pos)? as usize;
        if idx.len() != IDX_HEADER + count * IDX_ENTRY {
            return Err("cards.idx has the wrong length".into());
        }
        let mut pos = 7;
        let nfiles = get_u16(&dat, &mut pos)? as usize;
        let mut files = Vec::with_capacity(nfiles);
        for _ in 0..nfiles {
            let n = get_u16(&dat, &mut pos)? as usize;
            let s = dat.get(pos..pos + n).ok_or("cards.dat ends in its file list")?;
            files.push(String::from_utf8(s.to_vec()).map_err(|e| e.to_string())?);
            pos += n;
        }
        let nspans = get_u32(&dat, &mut pos)? as usize;
        let mut spans = Vec::with_capacity(nspans);
        for _ in 0..nspans {
            spans.push(Span {
                start: get_u64(&dat, &mut pos)?,
                end: get_u64(&dat, &mut pos)?,
                file: get_u16(&dat, &mut pos)?,
                line: get_u32(&dat, &mut pos)?,
            });
        }
        let me = Self { version: dv, files, spans, dat, idx };
        let codes = me.codes();
        if codes.windows(2).any(|w| w[0] >= w[1]) {
            return Err("cards.idx is not sorted".into());
        }
        for code in codes {
            me.entry(code).ok_or_else(|| format!("cards.idx points past cards.dat for {code}"))?;
        }
        Ok(me)
    }

    fn idx_entry(&self, i: usize) -> (u32, u64) {
        let mut pos = IDX_HEADER + i * IDX_ENTRY;
        (get_u32(&self.idx, &mut pos).expect("checked"), get_u64(&self.idx, &mut pos).expect("checked"))
    }

    fn count(&self) -> usize {
        (self.idx.len() - IDX_HEADER) / IDX_ENTRY
    }

    /// Every card code with an entry, in order.
    pub fn codes(&self) -> Vec<u32> {
        (0..self.count()).map(|i| self.idx_entry(i).0).collect()
    }

    /// Where `code`'s bytecode starts in `cards.dat`, by binary search.
    fn offset(&self, code: u32) -> Option<usize> {
        let (mut lo, mut hi) = (0, self.count());
        while lo < hi {
            let mid = (lo + hi) / 2;
            let (c, off) = self.idx_entry(mid);
            match c.cmp(&code) {
                std::cmp::Ordering::Equal => return Some(off as usize + 4),
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
            }
        }
        None
    }

    /// `code`'s bytecode.
    pub fn entry(&self, code: u32) -> Option<&[u8]> {
        let at = self.offset(code)?;
        let mut pos = at - 4;
        let len = get_u32(&self.dat, &mut pos).ok()? as usize;
        self.dat.get(at..at + len)
    }

    /// The `.ygo` file and line `pc` of `code`'s bytecode came from.
    pub fn line_of(&self, code: u32, pc: usize) -> Option<(&str, u32)> {
        let at = (self.offset(code)? + pc) as u64;
        self.spans
            .iter()
            .filter(|s| s.start <= at && at < s.end)
            .min_by_key(|s| s.end - s.start)
            .map(|s| (self.files.get(s.file as usize).map_or("?", String::as_str), s.line))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(code: u32, bytes: &[u8]) -> CardCode {
        CardCode { code, bytes: bytes.to_vec(), spans: vec![(0, bytes.len() as u32, code)] }
    }

    #[test]
    fn write_then_read() {
        let cards = vec![(card(30, &[1, 2, 3]), 0), (card(10, &[4]), 1), (card(20, &[5, 6]), 0)];
        let files = vec!["a.ygo".to_string(), "b.ygo".to_string()];
        let (dat, idx) = write([1, 2, 3], &files, &cards);
        assert_eq!(idx.len(), 16 + 3 * 12);
        let f = DatFile::read(dat, idx, [1, 2, 3]).unwrap();
        assert_eq!(f.codes(), vec![10, 20, 30]);
        assert_eq!(f.entry(30), Some(&[1u8, 2, 3][..]));
        assert_eq!(f.entry(10), Some(&[4u8][..]));
        assert_eq!(f.entry(15), None);
        assert_eq!(f.line_of(20, 1), Some(("a.ygo", 20)));
        assert_eq!(f.line_of(10, 0), Some(("b.ygo", 10)));
    }

    #[test]
    fn another_version_is_refused() {
        let (dat, idx) = write([1, 2, 3], &[], &[(card(1, &[0]), 0)]);
        let e = DatFile::read(dat, idx, [1, 2, 4]).unwrap_err();
        assert!(e.contains("recompile"), "{e}");
    }
}
