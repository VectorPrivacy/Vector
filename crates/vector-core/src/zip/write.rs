use std::io::{Seek, SeekFrom, Write};

use flate2::write::DeflateEncoder;
use flate2::Compression;

use super::*;

const NARROW: u64 = u32::MAX as u64;
const DOS_DATE_1980: u16 = 0x0021;
/// Made on Unix by spec 4.5, so the mode bits below are read as modes.
const MADE_BY: u16 = (3 << 8) | 45;
const MODE_FILE: u32 = 0o100_644 << 16;
const MODE_DIR: u32 = (0o040_755 << 16) | 0x10;

/// How one entry is written. No timestamps: a zip says nothing about when its files were touched.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    method: Method,
    level: Option<u32>,
    large: bool,
}

impl Options {
    pub fn stored() -> Self {
        Self::default()
    }

    pub fn deflated() -> Self {
        Self { method: Method::Deflated, ..Self::default() }
    }

    pub fn level(mut self, level: u32) -> Self {
        self.level = Some(level);
        self
    }

    /// Needed before writing an entry that may reach 4 GiB: its header must have room.
    pub fn large(mut self, large: bool) -> Self {
        self.large = large;
        self
    }
}

struct Record {
    name: String,
    method: Method,
    dir: bool,
    large: bool,
    crc: u32,
    size: u64,
    compressed: u64,
    header: u64,
}

impl Record {
    fn flags(&self) -> u16 {
        if self.name.is_ascii() {
            0
        } else {
            FLAG_UTF8
        }
    }

    fn method_code(&self) -> u16 {
        match self.method {
            Method::Stored => 0,
            Method::Deflated => 8,
        }
    }

    fn local_header(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(LOCAL_LEN as usize + self.name.len() + 20);
        let size = |v: u64| if self.large { NARROW as u32 } else { v as u32 };
        out.extend(LOCAL_SIG.to_le_bytes());
        for v in [if self.large { 45u16 } else { 20 }, self.flags(), self.method_code(), 0, DOS_DATE_1980] {
            out.extend(v.to_le_bytes());
        }
        for v in [self.crc, size(self.compressed), size(self.size)] {
            out.extend(v.to_le_bytes());
        }
        out.extend((self.name.len() as u16).to_le_bytes());
        out.extend(if self.large { 20u16 } else { 0 }.to_le_bytes());
        out.extend(self.name.as_bytes());
        if self.large {
            out.extend(EXTRA_ZIP64.to_le_bytes());
            out.extend(16u16.to_le_bytes());
            out.extend(self.size.to_le_bytes());
            out.extend(self.compressed.to_le_bytes());
        }
        out
    }

    fn central(&self, out: &mut Vec<u8>) {
        let wide: Vec<u64> = [self.size, self.compressed, self.header].into_iter().filter(|&v| v >= NARROW).collect();
        let narrow = |v: u64| v.min(NARROW) as u32;
        let version = if self.large || !wide.is_empty() { 45u16 } else { 20 };
        let extra = if wide.is_empty() { 0 } else { 4 + 8 * wide.len() as u16 };
        out.extend(CENTRAL_SIG.to_le_bytes());
        for v in [MADE_BY, version, self.flags(), self.method_code(), 0, DOS_DATE_1980] {
            out.extend(v.to_le_bytes());
        }
        for v in [self.crc, narrow(self.compressed), narrow(self.size)] {
            out.extend(v.to_le_bytes());
        }
        for v in [self.name.len() as u16, extra, 0, 0, 0] {
            out.extend(v.to_le_bytes());
        }
        out.extend(if self.dir { MODE_DIR } else { MODE_FILE }.to_le_bytes());
        out.extend(narrow(self.header).to_le_bytes());
        out.extend(self.name.as_bytes());
        if !wide.is_empty() {
            out.extend(EXTRA_ZIP64.to_le_bytes());
            out.extend((extra - 4).to_le_bytes());
            wide.iter().for_each(|v| out.extend(v.to_le_bytes()));
        }
    }
}

struct Counted<W> {
    inner: W,
    count: u64,
}

impl<W: Write> Write for Counted<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.count += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

enum Sink<W: Write> {
    Plain(Counted<W>),
    Deflate(DeflateEncoder<Counted<W>>),
}

struct Open {
    record: Record,
    crc: crc32fast::Hasher,
}

/// Writes an archive front to back, returning to each header once its sizes are known.
/// Start a file, write its bytes, repeat, then [`finish`](Self::finish).
pub struct ZipWriter<W: Write + Seek> {
    /// Empty only after an error part-way through closing an entry, or once finished.
    sink: Option<Sink<W>>,
    open: Option<Open>,
    records: Vec<Record>,
    names: std::collections::HashSet<String>,
}

fn broken() -> Error {
    Error::Invalid("writer already failed")
}

impl<W: Write + Seek> ZipWriter<W> {
    pub fn new(out: W) -> Self {
        Self { sink: Some(Sink::Plain(Counted { inner: out, count: 0 })), open: None, records: Vec::new(), names: Default::default() }
    }

    pub fn start_file(&mut self, name: impl Into<String>, options: Options) -> Result<()> {
        self.begin(name.into(), options, false)
    }

    pub fn add_directory(&mut self, name: impl Into<String>) -> Result<()> {
        let mut name = name.into();
        if !name.ends_with('/') {
            name.push('/');
        }
        self.begin(name, Options::stored(), true)?;
        self.close()
    }

    fn begin(&mut self, name: String, options: Options, dir: bool) -> Result<()> {
        self.close()?;
        if name.len() > u16::MAX as usize {
            return Err(Error::Invalid("name too long"));
        }
        if !self.names.insert(name.clone()) {
            return Err(Error::Invalid("name used twice"));
        }
        let Some(Sink::Plain(mut plain)) = self.sink.take() else { return Err(broken()) };
        let header = plain.inner.stream_position()?;
        let record = Record {
            name,
            method: options.method,
            dir,
            large: options.large,
            crc: 0,
            size: 0,
            compressed: 0,
            header,
        };
        plain.inner.write_all(&record.local_header())?;
        plain.count = 0;
        self.sink = Some(match record.method {
            Method::Stored => Sink::Plain(plain),
            Method::Deflated => {
                let level = options.level.map_or_else(Compression::default, Compression::new);
                Sink::Deflate(DeflateEncoder::new(plain, level))
            }
        });
        self.open = Some(Open { record, crc: crc32fast::Hasher::new() });
        Ok(())
    }

    fn close(&mut self) -> Result<()> {
        let Some(Open { mut record, crc }) = self.open.take() else { return Ok(()) };
        let mut plain = match self.sink.take() {
            Some(Sink::Plain(plain)) => plain,
            Some(Sink::Deflate(encoder)) => encoder.finish()?,
            None => return Err(broken()),
        };
        record.crc = crc.finalize();
        record.compressed = plain.count;
        if !record.large && (record.size >= NARROW || record.compressed >= NARROW) {
            return Err(Error::Invalid("entry over 4 GiB was not marked large"));
        }
        let after = plain.inner.stream_position()?;
        plain.inner.seek(SeekFrom::Start(record.header))?;
        plain.inner.write_all(&record.local_header())?;
        plain.inner.seek(SeekFrom::Start(after))?;
        self.records.push(record);
        self.sink = Some(Sink::Plain(plain));
        Ok(())
    }

    pub fn finish(mut self) -> Result<W> {
        self.close()?;
        let Some(Sink::Plain(plain)) = self.sink.take() else { return Err(broken()) };
        let mut out = plain.inner;
        let start = out.stream_position()?;
        let mut tail = Vec::new();
        self.records.iter().for_each(|r| r.central(&mut tail));
        let (count, size) = (self.records.len() as u64, tail.len() as u64);
        if count >= u16::MAX as u64 || size >= NARROW || start >= NARROW {
            tail.extend(END64_SIG.to_le_bytes());
            tail.extend((END64_LEN as u64 - 12).to_le_bytes());
            tail.extend(MADE_BY.to_le_bytes());
            tail.extend(45u16.to_le_bytes());
            tail.extend([0u8; 8]);
            for v in [count, count, size, start] {
                tail.extend(v.to_le_bytes());
            }
            tail.extend(LOCATOR64_SIG.to_le_bytes());
            tail.extend(0u32.to_le_bytes());
            tail.extend((start + size).to_le_bytes());
            tail.extend(1u32.to_le_bytes());
        }
        tail.extend(END_SIG.to_le_bytes());
        tail.extend([0u8; 4]);
        for v in [count.min(u16::MAX as u64) as u16; 2] {
            tail.extend(v.to_le_bytes());
        }
        for v in [size.min(NARROW) as u32, start.min(NARROW) as u32] {
            tail.extend(v.to_le_bytes());
        }
        tail.extend(0u16.to_le_bytes());
        out.write_all(&tail)?;
        out.flush()?;
        Ok(out)
    }
}

impl<W: Write + Seek> Write for ZipWriter<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let (Some(open), Some(sink)) = (&mut self.open, &mut self.sink) else {
            return Err(std::io::Error::other("no file started"));
        };
        let n = match sink {
            Sink::Plain(w) => w.write(buf)?,
            Sink::Deflate(w) => w.write(buf)?,
        };
        open.crc.update(&buf[..n]);
        open.record.size += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match &mut self.sink {
            Some(Sink::Plain(w)) => w.flush(),
            Some(Sink::Deflate(w)) => w.flush(),
            None => Ok(()),
        }
    }
}
