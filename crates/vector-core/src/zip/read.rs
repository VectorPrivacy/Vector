use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;

use flate2::{Decompress, FlushDecompress, Status};

use super::*;

/// A directory this large holds around a million entries; past it is only a way to spend memory.
const MAX_DIRECTORY: u64 = 64 * 1024 * 1024;
/// What a declared size may reserve before the bytes prove it.
const MAX_RESERVE: u64 = 64 * 1024 * 1024;
const CHUNK: usize = 64 * 1024;

#[derive(Debug)]
pub struct Entry {
    name: Box<str>,
    raw_name: Box<[u8]>,
    method: u16,
    flags: u16,
    crc: u32,
    size: u64,
    compressed: u64,
    header: u64,
}

impl Entry {
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Bytes once inflated, as the directory declares it.
    pub fn size(&self) -> u64 {
        self.size
    }

    pub fn is_dir(&self) -> bool {
        self.name.ends_with(['/', '\\'])
    }

    fn method(&self) -> Result<Method> {
        if self.flags & FLAG_ENCRYPTED != 0 {
            return Err(Error::Unsupported("encrypted entry"));
        }
        match self.method {
            0 if self.size == self.compressed => Ok(Method::Stored),
            0 => Err(Error::Invalid("stored entry with two sizes")),
            8 => Ok(Method::Deflated),
            _ => Err(Error::Unsupported("compression method")),
        }
    }
}

#[derive(Debug)]
struct Directory {
    entries: Vec<Entry>,
    names: HashMap<Box<str>, usize>,
    /// Bytes ahead of the archive proper, as a self-extracting one has.
    base: u64,
    /// Where entry data has to stop.
    end: u64,
}

/// An open archive. The directory is read once and shared by clones, each with its own cursor.
#[derive(Debug, Clone)]
pub struct ZipArchive<R> {
    reader: R,
    directory: Arc<Directory>,
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().expect("four bytes"))
}

fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().expect("eight bytes"))
}

impl<R: Read + Seek> ZipArchive<R> {
    pub fn new(mut reader: R) -> Result<Self> {
        let directory = Arc::new(read_directory(&mut reader)?);
        Ok(Self { reader, directory })
    }

    pub fn len(&self) -> usize {
        self.directory.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.directory.entries.is_empty()
    }

    pub fn file_names(&self) -> impl Iterator<Item = &str> {
        self.directory.entries.iter().map(Entry::name)
    }

    pub fn index_for_name(&self, name: &str) -> Option<usize> {
        self.directory.names.get(name).copied()
    }

    /// What the directory says of one entry, without touching its data.
    pub fn entry(&self, index: usize) -> Option<&Entry> {
        self.directory.entries.get(index)
    }

    /// Stream one entry. The last read checks the length and checksum.
    pub fn by_index(&mut self, index: usize) -> Result<EntryReader<'_, R>> {
        let (start, method) = self.locate(index)?;
        self.reader.seek(SeekFrom::Start(start))?;
        let entry = &self.directory.entries[index];
        let inflate = match method {
            Method::Stored => None,
            // No larger than the entry: most are a few kilobytes.
            Method::Deflated => {
                let chunk = entry.compressed.clamp(1, CHUNK as u64) as usize;
                Some(Inflate { state: Decompress::new(false), buf: vec![0; chunk].into(), at: 0, len: 0 })
            }
        };
        Ok(EntryReader {
            reader: &mut self.reader,
            entry,
            input_left: entry.compressed,
            produced: 0,
            crc: crc32fast::Hasher::new(),
            inflate,
            done: false,
        })
    }

    pub fn by_name(&mut self, name: &str) -> Result<EntryReader<'_, R>> {
        let index = self.index_for_name(name).ok_or(Error::NotFound)?;
        self.by_index(index)
    }

    /// One whole entry, refused past `cap` bytes. One read and one inflate, no copies between.
    pub fn read(&mut self, index: usize, cap: u64) -> Result<Vec<u8>> {
        let (start, method) = self.locate(index)?;
        let entry = &self.directory.entries[index];
        if entry.size > cap {
            return Err(Error::TooLarge);
        }
        let size = usize::try_from(entry.size).map_err(|_| Error::TooLarge)?;
        if method == Method::Deflated && entry.size > MAX_RESERVE {
            // Too big to trust unseen: grow with what actually inflates.
            let mut out = Vec::new();
            self.by_index(index)?.read_to_end(&mut out)?;
            return Ok(out);
        }
        self.reader.seek(SeekFrom::Start(start))?;
        let compressed = usize::try_from(entry.compressed).map_err(|_| Error::TooLarge)?;
        let out = match method {
            Method::Stored => read_exactly(&mut self.reader, compressed)?,
            Method::Deflated => {
                let input = read_exactly(&mut self.reader, compressed)?;
                // One spare byte shows a stream that runs past what it declared.
                let mut out = Vec::with_capacity(size + 1);
                let mut state = Decompress::new(false);
                let status = state
                    .decompress_vec(&input, &mut out, FlushDecompress::Finish)
                    .map_err(|_| Error::Invalid("bad deflate stream"))?;
                if status != Status::StreamEnd {
                    return Err(Error::Invalid("deflate stream does not fit its size"));
                }
                out
            }
        };
        if out.len() != size || crc32fast::hash(&out) != entry.crc {
            return Err(Error::Invalid("entry fails its checksum"));
        }
        Ok(out)
    }

    /// Where an entry's data starts, once its local header agrees with the directory.
    fn locate(&mut self, index: usize) -> Result<(u64, Method)> {
        let Directory { entries, base, end, .. } = &*self.directory;
        let entry = entries.get(index).ok_or(Error::NotFound)?;
        let method = entry.method()?;
        let header = base.checked_add(entry.header).ok_or(Error::Invalid("entry offset"))?;
        self.reader.seek(SeekFrom::Start(header))?;
        let mut fixed = [0u8; LOCAL_LEN as usize];
        self.reader.read_exact(&mut fixed)?;
        if u32_at(&fixed, 0) != LOCAL_SIG {
            return Err(Error::Invalid("no local header"));
        }
        // Two names for one entry would let a scanner and a reader see different files.
        let name_len = u16_at(&fixed, 26) as usize;
        if name_len != entry.raw_name.len() || read_exactly(&mut self.reader, name_len)? != *entry.raw_name {
            return Err(Error::Invalid("local header names another file"));
        }
        let start = header + LOCAL_LEN + name_len as u64 + u16_at(&fixed, 28) as u64;
        if start.checked_add(entry.compressed).is_none_or(|stop| stop > *end) {
            return Err(Error::Invalid("entry runs past its data"));
        }
        Ok((start, method))
    }
}

fn read_exactly(reader: &mut impl Read, len: usize) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(len);
    reader.take(len as u64).read_to_end(&mut out)?;
    if out.len() != len {
        return Err(Error::Invalid("truncated"));
    }
    Ok(out)
}

/// The end record, searched for backwards through the longest comment it may carry.
fn find_end(reader: &mut (impl Read + Seek), len: u64) -> Result<(u64, [u8; END_LEN])> {
    let span = len.min((END_LEN + u16::MAX as usize) as u64);
    reader.seek(SeekFrom::Start(len - span))?;
    let tail = read_exactly(reader, span as usize)?;
    for at in (0..=tail.len().saturating_sub(END_LEN)).rev() {
        if tail.len() >= END_LEN
            && u32_at(&tail, at) == END_SIG
            && at + END_LEN + u16_at(&tail, at + 20) as usize <= tail.len()
        {
            let record = tail[at..at + END_LEN].try_into().expect("END_LEN bytes");
            return Ok((len - span + at as u64, record));
        }
    }
    Err(Error::Invalid("no end of directory"))
}

/// The ZIP64 end record behind `end`, when there is one: (where it sits, count, size, offset).
fn find_end64(reader: &mut (impl Read + Seek), end: u64) -> Result<Option<(u64, u64, u64, u64)>> {
    let Some(locator_at) = end.checked_sub(LOCATOR64_LEN) else { return Ok(None) };
    reader.seek(SeekFrom::Start(locator_at))?;
    let locator = read_exactly(reader, LOCATOR64_LEN as usize)?;
    if u32_at(&locator, 0) != LOCATOR64_SIG {
        return Ok(None);
    }
    // The locator's offset ignores prepended bytes, so the record just before it is tried too.
    let adjacent = locator_at.checked_sub(END64_LEN as u64);
    for at in [Some(u64_at(&locator, 8)), adjacent].into_iter().flatten() {
        if at.checked_add(END64_LEN as u64).is_none_or(|stop| stop > locator_at) {
            continue;
        }
        reader.seek(SeekFrom::Start(at))?;
        let record = read_exactly(reader, END64_LEN)?;
        if u32_at(&record, 0) == END64_SIG {
            return Ok(Some((at, u64_at(&record, 32), u64_at(&record, 40), u64_at(&record, 48))));
        }
    }
    Err(Error::Invalid("no ZIP64 end of directory"))
}

fn read_directory(reader: &mut (impl Read + Seek)) -> Result<Directory> {
    let len = reader.seek(SeekFrom::End(0))?;
    let (end_at, end) = find_end(reader, len)?;
    let (stop, count, size, offset) = match find_end64(reader, end_at)? {
        Some(found) => found,
        None => (end_at, u16_at(&end, 10) as u64, u32_at(&end, 12) as u64, u32_at(&end, 16) as u64),
    };
    if size > MAX_DIRECTORY || count > size / CENTRAL_LEN as u64 {
        return Err(Error::Invalid("directory size"));
    }
    let start = stop.checked_sub(size).ok_or(Error::Invalid("directory size"))?;
    let base = start.checked_sub(offset).ok_or(Error::Invalid("directory offset"))?;
    reader.seek(SeekFrom::Start(start))?;
    let raw = read_exactly(reader, size as usize)?;

    let mut entries: Vec<Entry> = Vec::with_capacity(count as usize);
    let mut names: HashMap<Box<str>, usize> = HashMap::with_capacity(count as usize);
    let mut spans = Vec::with_capacity(count as usize);
    let mut at = 0;
    for _ in 0..count {
        let fixed = raw.get(at..at + CENTRAL_LEN).ok_or(Error::Invalid("short directory"))?;
        if u32_at(fixed, 0) != CENTRAL_SIG {
            return Err(Error::Invalid("bad directory record"));
        }
        let name_len = u16_at(fixed, 28) as usize;
        let extra_len = u16_at(fixed, 30) as usize;
        let comment_len = u16_at(fixed, 32) as usize;
        let name_at = at + CENTRAL_LEN;
        let extra_at = name_at + name_len;
        at = extra_at + extra_len + comment_len;
        if at > raw.len() {
            return Err(Error::Invalid("short directory"));
        }
        let raw_name: Box<[u8]> = raw[name_at..extra_at].into();
        let mut entry = Entry {
            name: decode_name(&raw_name),
            raw_name,
            flags: u16_at(fixed, 8),
            method: u16_at(fixed, 10),
            crc: u32_at(fixed, 16),
            compressed: u32_at(fixed, 20) as u64,
            size: u32_at(fixed, 24) as u64,
            header: u32_at(fixed, 42) as u64,
        };
        widen(&mut entry, &raw[extra_at..extra_at + extra_len])?;
        spans.push((entry.header, entry.raw_name.len() as u64, entry.compressed));
        // A repeated name keeps its first place and its last content.
        match names.get(&entry.name) {
            Some(&index) => entries[index] = entry,
            None => {
                names.insert(entry.name.clone(), entries.len());
                entries.push(entry);
            }
        }
    }

    // Entries sharing data are how a few kilobytes inflate into terabytes.
    spans.sort_unstable();
    let mut free = 0u64;
    for (header, name_len, compressed) in spans {
        let stop = header
            .checked_add(LOCAL_LEN + name_len)
            .and_then(|at| at.checked_add(compressed))
            .ok_or(Error::Invalid("entry offset"))?;
        if header < free || stop > offset {
            return Err(Error::Invalid("entries overlap"));
        }
        free = stop;
    }
    Ok(Directory { entries, names, base, end: start })
}

/// Take from the ZIP64 field whatever the record was too narrow to hold, in the order it is written.
fn widen(entry: &mut Entry, mut extra: &[u8]) -> Result<()> {
    const NARROW: u64 = u32::MAX as u64;
    while extra.len() >= 4 {
        let (id, len) = (u16_at(extra, 0), u16_at(extra, 2) as usize);
        let Some(body) = extra.get(4..4 + len) else { break };
        if id == EXTRA_ZIP64 {
            let mut body = body.chunks_exact(8).map(|c| u64_at(c, 0));
            for field in [&mut entry.size, &mut entry.compressed, &mut entry.header] {
                if *field == NARROW {
                    *field = body.next().ok_or(Error::Invalid("short ZIP64 field"))?;
                }
            }
            return Ok(());
        }
        extra = &extra[4 + len..];
    }
    Ok(())
}

/// Many writers store UTF-8 without saying so; what isn't UTF-8 is the format's old code page.
fn decode_name(raw: &[u8]) -> Box<str> {
    const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";
    match std::str::from_utf8(raw) {
        Ok(name) => name.into(),
        Err(_) => {
            let high: Vec<char> = HIGH.chars().collect();
            raw.iter()
                .map(|&b| if b < 0x80 { b as char } else { high[b as usize - 0x80] })
                .collect::<String>()
                .into()
        }
    }
}

struct Inflate {
    state: Decompress,
    buf: Box<[u8]>,
    at: usize,
    len: usize,
}

/// One entry as a stream. A length or checksum that doesn't match fails the read that finds out.
pub struct EntryReader<'a, R> {
    reader: &'a mut R,
    entry: &'a Entry,
    input_left: u64,
    produced: u64,
    crc: crc32fast::Hasher,
    inflate: Option<Inflate>,
    done: bool,
}

impl<R> EntryReader<'_, R> {
    pub fn name(&self) -> &str {
        &self.entry.name
    }

    pub fn size(&self) -> u64 {
        self.entry.size
    }
}

fn corrupt(why: &'static str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, why)
}

impl<R: Read> EntryReader<'_, R> {
    fn pull(&mut self, out: &mut [u8]) -> std::io::Result<(usize, bool)> {
        let Some(inflate) = &mut self.inflate else {
            let want = self.input_left.min(out.len() as u64) as usize;
            let n = self.reader.read(&mut out[..want])?;
            if n == 0 && want != 0 {
                return Err(corrupt("truncated entry"));
            }
            self.input_left -= n as u64;
            return Ok((n, self.input_left == 0));
        };
        loop {
            if inflate.at == inflate.len && self.input_left > 0 {
                let want = self.input_left.min(inflate.buf.len() as u64) as usize;
                inflate.len = self.reader.read(&mut inflate.buf[..want])?;
                if inflate.len == 0 {
                    return Err(corrupt("truncated entry"));
                }
                inflate.at = 0;
                self.input_left -= inflate.len as u64;
            }
            let (read, wrote) = (inflate.state.total_in(), inflate.state.total_out());
            let status = inflate
                .state
                .decompress(&inflate.buf[inflate.at..inflate.len], out, FlushDecompress::None)
                .map_err(|_| corrupt("bad deflate stream"))?;
            let read = (inflate.state.total_in() - read) as usize;
            let wrote = (inflate.state.total_out() - wrote) as usize;
            inflate.at += read;
            let ended = status == Status::StreamEnd;
            if wrote > 0 || ended {
                return Ok((wrote, ended));
            }
            if read == 0 && (self.input_left == 0 || inflate.at < inflate.len) {
                return Err(corrupt("truncated deflate stream"));
            }
        }
    }
}

impl<R: Read> Read for EntryReader<'_, R> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        if self.done || out.is_empty() {
            return Ok(0);
        }
        let (n, ended) = self.pull(out)?;
        self.produced += n as u64;
        if self.produced > self.entry.size {
            return Err(corrupt("entry is larger than declared"));
        }
        self.crc.update(&out[..n]);
        if ended {
            self.done = true;
            if self.produced != self.entry.size || self.crc.clone().finalize() != self.entry.crc {
                return Err(corrupt("entry fails its checksum"));
            }
        }
        Ok(n)
    }
}
