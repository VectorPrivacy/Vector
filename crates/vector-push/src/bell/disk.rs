//! Something too big to hold twice, sealed as it is written: a random id, then chunks that each
//! have a key of their own, from the id, their place and whether they are the last. None can be
//! left out, moved, or taken from another file.

use std::io::{self, Read, Write};

use serde::{de::DeserializeOwned, Serialize};

use super::keys::{h, open, seal, K};

const CHUNK: usize = 1 << 20;
/// A nonce and a tag.
const OVER: usize = 28;

fn key(k: &K, id: &K, at: u64, last: bool) -> K {
    h("chunk", &[k, id, &at.to_be_bytes(), &[u8::from(last)]])
}

struct Writing<'a, W> {
    to: W,
    k: &'a K,
    id: K,
    at: u64,
    len: u64,
    part: Vec<u8>,
}

impl<W: Write> Writing<'_, W> {
    fn part(&mut self, last: bool) -> io::Result<()> {
        let sealed = seal(&key(self.k, &self.id, self.at, last), &self.part);
        self.to.write_all(&(sealed.len() as u32).to_be_bytes())?;
        self.to.write_all(&[u8::from(last)])?;
        self.to.write_all(&sealed)?;
        self.at += 1;
        self.len += sealed.len() as u64 + 5;
        self.part.clear();
        Ok(())
    }
}

impl<W: Write> Write for Writing<'_, W> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if self.part.len() == CHUNK {
            self.part(false)?;
        }
        let n = b.len().min(CHUNK - self.part.len());
        self.part.extend_from_slice(&b[..n]);
        Ok(n)
    }

    /// Keys come a byte at a time.
    #[inline]
    fn write_all(&mut self, mut b: &[u8]) -> io::Result<()> {
        if b.len() <= CHUNK - self.part.len() {
            self.part.extend_from_slice(b);
            return Ok(());
        }
        while !b.is_empty() {
            let n = self.write(b)?;
            b = &b[n..];
        }
        Ok(())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Write `v`, sealed under `k`. Returns how many bytes it took.
pub fn write<T: Serialize + ?Sized>(k: &K, v: &T, mut to: impl Write) -> io::Result<u64> {
    let id: K = crate::random();
    to.write_all(&id)?;
    let w = Writing { to, k, id, at: 0, len: 32, part: Vec::with_capacity(CHUNK) };
    let mut w = postcard::to_io(v, w).map_err(io::Error::other)?;
    w.part(true)?;
    Ok(w.len)
}

struct Reading<'a, R> {
    from: R,
    k: &'a K,
    id: K,
    at: u64,
    part: Vec<u8>,
    read: usize,
    last: bool,
    failed: &'a mut Option<io::Error>,
}

impl<R: Read> Reading<'_, R> {
    fn next(&mut self) -> io::Result<()> {
        let bad = || io::Error::from(io::ErrorKind::InvalidData);
        let mut head = [0; 5];
        self.from.read_exact(&mut head)?;
        let len = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        if len > CHUNK + OVER {
            return Err(bad());
        }
        let mut sealed = vec![0; len];
        self.from.read_exact(&mut sealed)?;
        self.last = head[4] != 0;
        self.part = open(&key(self.k, &self.id, self.at, self.last), &sealed).ok_or_else(bad)?;
        (self.at, self.read) = (self.at + 1, 0);
        Ok(())
    }
}

impl<R: Read> Read for Reading<'_, R> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        while self.read == self.part.len() {
            if self.last {
                return Ok(0);
            }
            if let Err(e) = self.next() {
                let kind = e.kind();
                *self.failed = Some(e);
                return Err(kind.into());
            }
        }
        let n = b.len().min(self.part.len() - self.read);
        b[..n].copy_from_slice(&self.part[self.read..self.read + n]);
        self.read += n;
        Ok(n)
    }

    #[inline]
    fn read_exact(&mut self, mut b: &mut [u8]) -> io::Result<()> {
        if let Some(from) = self.part.get(self.read..self.read + b.len()) {
            b.copy_from_slice(from);
            self.read += b.len();
            return Ok(());
        }
        while !b.is_empty() {
            let n = self.read(b)?;
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            b = &mut b[n..];
        }
        Ok(())
    }
}

/// What [`write`] wrote. `None` when it is anything else; an error when the disk won't say.
pub fn read<T: DeserializeOwned>(k: &K, mut from: impl Read) -> io::Result<Option<T>> {
    use io::ErrorKind::{InvalidData, UnexpectedEof};
    let mut id: K = [0; 32];
    match from.read_exact(&mut id) {
        Err(e) if e.kind() == UnexpectedEof => return Ok(None),
        r => r?,
    }
    let mut failed = None;
    let r = Reading { from, k, id, at: 0, part: vec![], read: 0, last: false, failed: &mut failed };
    // Only for strings, of which the state has none.
    let mut scratch = [0; 256];
    let whole = postcard::from_io::<T, _>((r, &mut scratch)).ok().and_then(|(v, (mut r, _))| (matches!(r.read(&mut [0]), Ok(0))).then_some(v));
    match failed {
        Some(e) if !matches!(e.kind(), InvalidData | UnexpectedEof) => Err(e),
        _ => Ok(whole),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_reads_back_whole_or_not_at_all() {
        let k = [7; 32];
        for n in [0, 5, CHUNK - 3, CHUNK, 3 * CHUNK + 1] {
            let v: Vec<u8> = (0..n).map(|i| i as u8).collect();
            let mut file = vec![];
            assert_eq!(write(&k, &v, &mut file).unwrap(), file.len() as u64);
            assert_eq!(read::<Vec<u8>>(&k, &file[..]).unwrap(), Some(v));
            assert_eq!(read::<Vec<u8>>(&[8; 32], &file[..]).unwrap(), None);
            for cut in [0, 10, 33, file.len() - 1] {
                assert_eq!(read::<Vec<u8>>(&k, &file[..cut]).unwrap(), None);
            }
            file[40] ^= 1;
            assert_eq!(read::<Vec<u8>>(&k, &file[..]).unwrap(), None);
        }
    }

    #[test]
    fn chunks_keep_their_place_and_their_file() {
        let k = [7; 32];
        let v = vec![1u8; 3 * CHUNK];
        let (mut a, mut b) = (vec![], vec![]);
        write(&k, &v, &mut a).unwrap();
        write(&k, &v, &mut b).unwrap();
        let chunk = CHUNK + OVER + 5;
        let at = |i: usize| 32 + i * chunk..32 + (i + 1) * chunk;
        let mut swapped = a.clone();
        swapped[at(0)].copy_from_slice(&a[at(1)]);
        swapped[at(1)].copy_from_slice(&a[at(0)]);
        assert_eq!(read::<Vec<u8>>(&k, &swapped[..]).unwrap(), None);
        let mut mixed = a.clone();
        mixed[at(1)].copy_from_slice(&b[at(1)]);
        assert_eq!(read::<Vec<u8>>(&k, &mixed[..]).unwrap(), None);
        let mut short = a.clone();
        short.drain(at(1));
        assert_eq!(read::<Vec<u8>>(&k, &short[..]).unwrap(), None);
        let mut ended = a[..at(1).end].to_vec();
        ended[at(1).start + 4] = 1;
        assert_eq!(read::<Vec<u8>>(&k, &ended[..]).unwrap(), None, "called the last");
    }
}
