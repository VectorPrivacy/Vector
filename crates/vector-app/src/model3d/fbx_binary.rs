//! Binary FBX 7.x: the node records, straight into the tree the loader walks.

use std::io::Read;

use super::fbx::{FNode, Val};

const MAGIC: &[u8] = b"Kaydara FBX Binary  \x00\x1a\x00";
/// Real files nest under ten deep.
const DEPTH: usize = 64;

pub(super) fn is_binary(bytes: &[u8]) -> bool {
    bytes.starts_with(b"Kaydara FBX Binary")
}

pub(super) fn parse(bytes: &[u8]) -> Result<FNode, String> {
    if !bytes.starts_with(MAGIC) {
        return Err(bad());
    }
    let mut r = Reader { bytes, at: MAGIC.len(), wide: false };
    let version = r.u32()?;
    if !(7000..8000).contains(&version) {
        return Err("FBX version not supported".into());
    }
    // From 7.5 a record's offsets and counts are 64 bits.
    r.wide = version >= 7500;
    let mut root = FNode::default();
    while let Some(node) = r.node(0)? {
        root.kids.push(node);
    }
    Ok(root)
}

// i18n-exempt: shown through friendly()
fn bad() -> String {
    "FBX file is damaged".into()
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    wide: bool,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(n).ok_or_else(bad)?;
        let out = self.bytes.get(self.at..end).ok_or_else(bad)?;
        self.at = end;
        Ok(out)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], String> {
        Ok(self.take(N)?.try_into().expect("N bytes taken"))
    }

    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    fn offset(&mut self) -> Result<usize, String> {
        let v = if self.wide { u64::from_le_bytes(self.array()?) } else { u64::from(self.u32()?) };
        usize::try_from(v).map_err(|_| bad())
    }

    /// The next record at this level, or `None` at the empty record that closes it.
    fn node(&mut self, depth: usize) -> Result<Option<FNode>, String> {
        let (end, count, length) = (self.offset()?, self.offset()?, self.offset()?);
        let name_len = self.array::<1>()?[0] as usize;
        if end == 0 && count == 0 && length == 0 && name_len == 0 {
            return Ok(None);
        }
        if depth == DEPTH {
            return Err(bad());
        }
        let name = std::str::from_utf8(self.take(name_len)?).map_err(|_| bad())?.to_string();
        let children = self.at.checked_add(length).ok_or_else(bad)?;
        // Each attribute is at least two bytes, so the count can't ask for more than the file holds.
        let mut attrs = Vec::with_capacity(count.min(length / 2).min(self.bytes.len() / 2));
        for _ in 0..count {
            attrs.push(self.attribute()?);
        }
        if self.at != children || end < children || end > self.bytes.len() {
            return Err(bad());
        }
        let mut kids = Vec::new();
        while self.at < end {
            match self.node(depth + 1)? {
                Some(kid) => kids.push(kid),
                None => break,
            }
        }
        if self.at != end {
            return Err(bad());
        }
        Ok(Some(FNode { name, attrs, kids }))
    }

    fn attribute(&mut self) -> Result<Val, String> {
        Ok(match self.array::<1>()?[0] {
            b'C' => Val::Int(i64::from(self.array::<1>()?[0] & 1)),
            b'Y' => Val::Int(i64::from(i16::from_le_bytes(self.array()?))),
            b'I' => Val::Int(i64::from(i32::from_le_bytes(self.array()?))),
            b'L' => Val::Int(i64::from_le_bytes(self.array()?)),
            b'F' => Val::Float(f64::from(f32::from_le_bytes(self.array()?))),
            b'D' => Val::Float(f64::from_le_bytes(self.array()?)),
            b'b' | b'c' => Val::Ints(self.numbers(|[b]: [u8; 1]| i64::from(b & 1))?),
            b'i' => Val::Ints(self.numbers(|b| i64::from(i32::from_le_bytes(b)))?),
            b'l' => Val::Ints(self.numbers(i64::from_le_bytes)?),
            b'f' => Val::Floats(self.numbers(|b| f64::from(f32::from_le_bytes(b)))?),
            b'd' => Val::Floats(self.numbers(f64::from_le_bytes)?),
            b'S' => {
                let n = self.u32()? as usize;
                Val::Str(std::str::from_utf8(self.take(n)?).map_err(|_| bad())?.to_string())
            }
            b'R' => {
                let n = self.u32()? as usize;
                Val::Bin(self.take(n)?.to_vec())
            }
            _ => return Err(bad()),
        })
    }

    /// An array of `N`-byte numbers, stored bare or as one zlib stream.
    fn numbers<T, const N: usize>(&mut self, read: impl Fn([u8; N]) -> T) -> Result<Vec<T>, String> {
        let (count, encoding, stored) = (self.u32()? as usize, self.u32()?, self.u32()? as usize);
        let size = count.checked_mul(N).ok_or_else(bad)?;
        let stored = self.take(stored)?;
        let inflated;
        let raw = match encoding {
            0 => stored,
            1 => {
                // Deflate tops out near 1032:1; a claim past that is not this stream's.
                if size / 1032 > stored.len() {
                    return Err(bad());
                }
                let mut out = Vec::new();
                out.try_reserve_exact(size).map_err(|_| bad())?;
                flate2::read::ZlibDecoder::new(stored).take(size as u64 + 1).read_to_end(&mut out).map_err(|_| bad())?;
                inflated = out;
                &inflated
            }
            _ => return Err(bad()),
        };
        if raw.len() != size {
            return Err(bad());
        }
        Ok(raw.chunks_exact(N).map(|c| read(c.try_into().expect("N bytes"))).collect())
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::io::Write;

    use super::*;

    fn record(out: &mut Vec<u8>, wide: bool, name: &str, attrs: &[Vec<u8>], kids: &dyn Fn(&mut Vec<u8>)) {
        let width = if wide { 8 } else { 4 };
        let head = out.len();
        out.resize(head + width * 3, 0);
        out.push(name.len() as u8);
        out.extend_from_slice(name.as_bytes());
        let start = out.len();
        attrs.iter().for_each(|a| out.extend_from_slice(a));
        let length = out.len() - start;
        let before = out.len();
        kids(out);
        if out.len() > before || attrs.is_empty() {
            out.resize(out.len() + width * 3 + 1, 0);
        }
        for (i, v) in [out.len(), attrs.len(), length].into_iter().enumerate() {
            out[head + i * width..head + (i + 1) * width].copy_from_slice(&(v as u64).to_le_bytes()[..width]);
        }
    }

    fn scalar(kind: u8, bytes: &[u8]) -> Vec<u8> {
        [&[kind][..], bytes].concat()
    }

    fn sized(kind: u8, bytes: &[u8]) -> Vec<u8> {
        [&[kind][..], &(bytes.len() as u32).to_le_bytes(), bytes].concat()
    }

    fn array(kind: u8, count: usize, raw: &[u8], deflate: bool) -> Vec<u8> {
        let stored = if deflate {
            let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
            z.write_all(raw).unwrap();
            z.finish().unwrap()
        } else {
            raw.to_vec()
        };
        [&[kind][..], &(count as u32).to_le_bytes(), &u32::from(deflate).to_le_bytes(), &(stored.len() as u32).to_le_bytes(), &stored].concat()
    }

    /// A file with every attribute type, nesting, and an empty node.
    pub(crate) fn sample(version: u32) -> Vec<u8> {
        let wide = version >= 7500;
        let mut out = MAGIC.to_vec();
        out.extend_from_slice(&version.to_le_bytes());
        let ints: Vec<u8> = (0..500i32).flat_map(|i| (i - 250).to_le_bytes()).collect();
        let longs: Vec<u8> = [i64::MIN, -1, i64::MAX].iter().flat_map(|i| i.to_le_bytes()).collect();
        let floats: Vec<u8> = [0.5f32, -3.25, 1e30].iter().flat_map(|i| i.to_le_bytes()).collect();
        let doubles: Vec<u8> = (0..300).flat_map(|i| (f64::from(i) * 0.125).to_le_bytes()).collect();
        record(&mut out, wide, "Objects", &[], &|out| {
            record(
                out,
                wide,
                "Scalars",
                &[scalar(b'C', &[1]), scalar(b'Y', &(-7i16).to_le_bytes()), scalar(b'I', &9i32.to_le_bytes()), scalar(b'L', &(-1i64 << 40).to_le_bytes()), scalar(b'F', &1.5f32.to_le_bytes()), scalar(b'D', &2.25f64.to_le_bytes()), sized(b'S', b"Cube\x00\x01Model"), sized(b'R', &[0, 1, 2, 255])],
                &|_| {},
            );
            for deflate in [false, true] {
                record(out, wide, "Arrays", &[array(b'i', 500, &ints, deflate), array(b'l', 3, &longs, deflate), array(b'f', 3, &floats, deflate), array(b'd', 300, &doubles, deflate), array(b'b', 3, &[0, 1, 1], deflate), array(b'd', 0, &[], deflate)], &|_| {});
            }
            record(out, wide, "Empty", &[], &|_| {});
        });
        out.resize(out.len() + if wide { 25 } else { 13 }, 0);
        out
    }

    fn from_cel(n: fbxcel::tree::v7400::NodeHandle) -> FNode {
        use fbxcel::low::v7400::AttributeValue as A;
        let attr = |a: &A| match a {
            A::Bool(b) => Val::Int(*b as i64),
            A::I16(v) => Val::Int(*v as i64),
            A::I32(v) => Val::Int(*v as i64),
            A::I64(v) => Val::Int(*v),
            A::F32(v) => Val::Float(*v as f64),
            A::F64(v) => Val::Float(*v),
            A::ArrBool(v) => Val::Ints(v.iter().map(|&b| b as i64).collect()),
            A::ArrI32(v) => Val::Ints(v.iter().map(|&b| b as i64).collect()),
            A::ArrI64(v) => Val::Ints(v.clone()),
            A::ArrF32(v) => Val::Floats(v.iter().map(|&b| b as f64).collect()),
            A::ArrF64(v) => Val::Floats(v.clone()),
            A::String(s) => Val::Str(s.clone()),
            A::Binary(b) => Val::Bin(b.clone()),
        };
        FNode { name: n.name().to_string(), attrs: n.attributes().iter().map(attr).collect(), kids: n.children().map(from_cel).collect() }
    }

    fn reference(bytes: &[u8]) -> Option<FNode> {
        match fbxcel::tree::any::AnyTree::from_seekable_reader(std::io::Cursor::new(bytes)).ok()? {
            fbxcel::tree::any::AnyTree::V7400(_, tree, _) => Some(from_cel(tree.root())),
            _ => None,
        }
    }

    #[test]
    fn reads_what_fbxcel_reads() {
        for version in [7400, 7500, 7700] {
            let file = sample(version);
            let ours = parse(&file).unwrap();
            assert_eq!(Some(&ours), reference(&file).as_ref(), "{version}");
            assert_eq!(ours.kids[0].kids.len(), 4);
        }
        assert_eq!(parse(&sample(6100)).unwrap_err(), "FBX version not supported");
    }

    /// Every binary FBX in `MODEL3D_DIR`, as exporters really write them.
    #[test]
    fn reads_sample_files_as_fbxcel_does() {
        let Ok(dir) = std::env::var("MODEL3D_DIR") else { return };
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let bytes = std::fs::read(entry.path()).unwrap_or_default();
            if is_binary(&bytes) {
                let start = std::time::Instant::now();
                let ours = parse(&bytes).unwrap();
                let took = start.elapsed();
                let start = std::time::Instant::now();
                let theirs = reference(&bytes).unwrap();
                eprintln!("{:?}: {took:?}, fbxcel {:?}", entry.file_name(), start.elapsed());
                assert!(ours == theirs, "{:?}", entry.file_name());
            }
        }
    }

    #[test]
    fn damage_is_refused_without_panicking() {
        for version in [7400, 7500] {
            let file = sample(version);
            // Short of the closing record's last byte, something a record claims is missing.
            for cut in 0..file.len() - 1 {
                assert!(parse(&file[..cut]).is_err(), "cut at {cut}");
            }
            for at in 0..file.len() {
                for value in [0, 1, 0x7f, 0xff] {
                    let mut damaged = file.clone();
                    damaged[at] = value;
                    let _ = parse(&damaged);
                }
            }
        }
    }
}
