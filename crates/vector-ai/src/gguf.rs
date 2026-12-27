//! GGUF model files, read in place: every name and string borrows the file's bytes. Lengths and
//! counts are checked against what's left, so a damaged file is refused rather than trusted.

use std::collections::HashMap;

/// A metadata value. Arrays are kept as their place in the file.
#[derive(Clone, Copy, Debug)]
pub enum Value<'a> {
    U32(u32),
    I32(i32),
    U64(u64),
    F32(f32),
    Bool(bool),
    Str(&'a [u8]),
    Array { kind: u32, len: usize, bytes: &'a [u8] },
    /// The widths no key read here uses.
    Other,
}

#[derive(Debug)]
pub struct Tensor<'a> {
    pub name: &'a str,
    /// ggml's `ne`: unused dimensions are 1.
    pub dims: [u64; 4],
    pub n_dims: u32,
    /// ggml's type number.
    pub kind: u32,
    /// From [`Gguf::data_offset`].
    pub offset: u64,
}

pub struct Gguf<'a> {
    meta: HashMap<&'a str, Value<'a>>,
    pub tensors: Vec<Tensor<'a>>,
    /// Where tensor data starts in the file.
    pub data_offset: usize,
}

const STRING: u32 = 8;
const ARRAY: u32 = 9;
const ALIGNMENT: u32 = 32;

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

type Result<T> = std::result::Result<T, &'static str>;

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: u64) -> Result<&'a [u8]> {
        let end = usize::try_from(n).ok().and_then(|n| self.at.checked_add(n)).filter(|&e| e <= self.data.len()).ok_or("truncated model file")?;
        let out = &self.data[self.at..end];
        self.at = end;
        Ok(out)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        Ok(self.bytes(N as u64)?.try_into().expect("asked for N bytes"))
    }

    fn u32(&mut self) -> Result<u32> {
        self.array().map(u32::from_le_bytes)
    }

    fn u64(&mut self) -> Result<u64> {
        self.array().map(u64::from_le_bytes)
    }

    fn string(&mut self) -> Result<&'a [u8]> {
        let n = self.u64()?;
        self.bytes(n)
    }

    fn name(&mut self) -> Result<&'a str> {
        std::str::from_utf8(self.string()?).map_err(|_| "a name is not UTF-8")
    }

    /// A count of things at least `each` bytes long, no more than the file could hold.
    fn count(&mut self, each: usize) -> Result<usize> {
        let n = self.u64()?;
        let most = (self.data.len() - self.at) / each;
        usize::try_from(n).ok().filter(|&n| n <= most).ok_or("truncated model file")
    }

    fn value(&mut self, kind: u32) -> Result<Value<'a>> {
        Ok(match kind {
            0 | 1 => {
                self.bytes(1)?;
                Value::Other
            }
            2 | 3 => {
                self.bytes(2)?;
                Value::Other
            }
            4 => Value::U32(self.u32()?),
            5 => Value::I32(self.u32()? as i32),
            6 => Value::F32(f32::from_bits(self.u32()?)),
            7 => Value::Bool(self.array::<1>()?[0] != 0),
            STRING => Value::Str(self.string()?),
            ARRAY => {
                let kind = self.u32()?;
                let each = match kind {
                    0 | 1 | 7 => 1,
                    2 | 3 => 2,
                    4..=6 => 4,
                    STRING => 8,
                    10..=12 => 8,
                    _ => return Err("unsupported array type"),
                };
                let len = self.count(each)?;
                let start = self.at;
                if kind == STRING {
                    for _ in 0..len {
                        self.string()?;
                    }
                } else {
                    self.bytes((len * each) as u64)?;
                }
                Value::Array { kind, len, bytes: &self.data[start..self.at] }
            }
            10 => Value::U64(self.u64()?),
            11 | 12 => {
                self.bytes(8)?;
                Value::Other
            }
            _ => return Err("unknown value type"),
        })
    }
}

impl<'a> Gguf<'a> {
    pub fn read(data: &'a [u8]) -> Result<Gguf<'a>> {
        Gguf::read_as(data, b"GGUF")
    }

    /// [`Gguf::read`] for a file opening with `magic` instead: one whose tensors lie some other way.
    pub fn read_as(data: &'a [u8], magic: &[u8; 4]) -> Result<Gguf<'a>> {
        let mut r = Reader { data, at: 0 };
        if &r.array::<4>()? != magic {
            return Err("not a GGUF file");
        }
        if !matches!(r.u32()?, 2 | 3) {
            return Err("unsupported GGUF version");
        }
        // A tensor is at least a name length, a dimension count, one dimension, a type and an offset.
        let n_tensors = r.count(32)?;
        // A key is at least a name length, a type and a byte.
        let n_meta = r.count(13)?;
        let mut meta = HashMap::with_capacity(n_meta);
        for _ in 0..n_meta {
            let key = r.name()?;
            let kind = r.u32()?;
            if meta.insert(key, r.value(kind)?).is_some() {
                return Err("a key appears twice");
            }
        }
        let mut tensors = Vec::with_capacity(n_tensors);
        for _ in 0..n_tensors {
            let name = r.name()?;
            let n_dims = r.u32()?;
            if !(1..=4).contains(&n_dims) {
                return Err("a tensor has too many dimensions");
            }
            let mut dims = [1u64; 4];
            let mut elements = 1u64;
            for d in dims.iter_mut().take(n_dims as usize) {
                *d = r.u64()?;
                elements = elements.checked_mul(*d).filter(|&n| n <= i64::MAX as u64 / 16).ok_or("a tensor is too large")?;
            }
            let kind = r.u32()?;
            let offset = r.u64()?;
            tensors.push(Tensor { name, dims, n_dims, kind, offset });
        }
        let align = match meta.get("general.alignment") {
            None => ALIGNMENT,
            Some(&Value::U32(a)) if a.is_power_of_two() => a,
            Some(_) => return Err("bad alignment"),
        };
        let data_offset = r.at.checked_next_multiple_of(align as usize).ok_or("truncated model file")?;
        Ok(Gguf { meta, tensors, data_offset })
    }

    pub fn u32(&self, key: &str) -> Option<u32> {
        match self.meta.get(key)? {
            &Value::U32(v) => Some(v),
            _ => None,
        }
    }

    pub fn f32(&self, key: &str) -> Option<f32> {
        match self.meta.get(key)? {
            &Value::F32(v) => Some(v),
            _ => None,
        }
    }

    pub fn str(&self, key: &str) -> Option<&'a [u8]> {
        match self.meta.get(key)? {
            &Value::Str(v) => Some(v),
            _ => None,
        }
    }

    /// The strings of a string array.
    pub fn strings(&self, key: &str) -> Option<Vec<&'a [u8]>> {
        let &Value::Array { kind: STRING, len, bytes } = self.meta.get(key)? else { return None };
        let mut r = Reader { data: bytes, at: 0 };
        (0..len).map(|_| r.string().ok()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn string(out: &mut Vec<u8>, s: &str) {
        out.extend((s.len() as u64).to_le_bytes());
        out.extend(s.as_bytes());
    }

    fn sample() -> Vec<u8> {
        let mut f = b"GGUF".to_vec();
        f.extend(3u32.to_le_bytes());
        f.extend(1u64.to_le_bytes());
        f.extend(3u64.to_le_bytes());
        string(&mut f, "a.count");
        f.extend(4u32.to_le_bytes());
        f.extend(7u32.to_le_bytes());
        string(&mut f, "a.name");
        f.extend(STRING.to_le_bytes());
        string(&mut f, "dense");
        string(&mut f, "a.tokens");
        f.extend(ARRAY.to_le_bytes());
        f.extend(STRING.to_le_bytes());
        f.extend(2u64.to_le_bytes());
        string(&mut f, "hi");
        string(&mut f, "you");
        string(&mut f, "w");
        f.extend(2u32.to_le_bytes());
        f.extend(4u64.to_le_bytes());
        f.extend(3u64.to_le_bytes());
        f.extend(0u32.to_le_bytes());
        f.extend(64u64.to_le_bytes());
        f
    }

    #[test]
    fn reads_keys_and_tensors() {
        let f = sample();
        let g = Gguf::read(&f).unwrap();
        assert_eq!(g.u32("a.count"), Some(7));
        assert_eq!(g.str("a.name"), Some(&b"dense"[..]));
        assert_eq!(g.strings("a.tokens").unwrap(), [&b"hi"[..], b"you"]);
        assert_eq!(g.f32("a.count"), None);
        let t = &g.tensors[0];
        assert_eq!((t.name, t.dims, t.n_dims, t.kind, t.offset), ("w", [4, 3, 1, 1], 2, 0, 64));
        assert_eq!(g.data_offset, f.len().next_multiple_of(32));
    }

    #[test]
    fn refuses_damage_without_panicking() {
        let f = sample();
        for end in 0..f.len() {
            assert!(Gguf::read(&f[..end]).is_err(), "cut at {end}");
        }
        for at in 0..f.len() {
            for byte in [0, 1, 0x7f, 0xff] {
                let mut bad = f.clone();
                bad[at] = byte;
                let _ = Gguf::read(&bad).map(|g| g.strings("a.tokens"));
            }
        }
    }
}
