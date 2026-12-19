//! Opus in an MP4 file (RFC 7845's ISO mapping), for voice notes long enough to stream: the
//! streaming layout has a slot for its chunk index in an MP4 and none in an Ogg stream.

use crate::ogg_opus::GRANULE_RATE;

fn boxed(typ: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(8 + body.len());
    b.extend_from_slice(&(8 + body.len() as u32).to_be_bytes());
    b.extend_from_slice(typ);
    b.extend_from_slice(body);
    b
}

/// A box with a version and flags word ahead of its body.
fn full(typ: &[u8; 4], flags: u32, body: &[u8]) -> Vec<u8> {
    let mut b = flags.to_be_bytes().to_vec();
    b.extend_from_slice(body);
    boxed(typ, &b)
}

fn cat(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

const MATRIX: [u32; 9] = [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000];

/// Packets of `frame_samples` input samples each, as for `ogg_opus::mux`.
pub fn mux(packets: &[Vec<u8>], input_rate: u32, frame_samples: usize, pre_skip: u16, samples: usize) -> Vec<u8> {
    let per_frame = (frame_samples as u64 * GRANULE_RATE / input_rate as u64) as u32;
    let media_len = packets.len() as u64 * per_frame as u64;
    let played = (samples as u64 * GRANULE_RATE / input_rate as u64).min(media_len.saturating_sub(pre_skip as u64));
    let ms = played * 1000 / GRANULE_RATE;

    let ftyp = boxed(b"ftyp", &cat(&[b"iso6", &0u32.to_be_bytes(), b"iso6", b"isom"]));

    let mut mvhd = cat(&[&0u32.to_be_bytes(), &0u32.to_be_bytes(), &0u32.to_be_bytes(), &1000u32.to_be_bytes(), &(ms as u32).to_be_bytes()]);
    mvhd.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    mvhd.extend_from_slice(&0x0100u16.to_be_bytes());
    mvhd.extend_from_slice(&[0; 10]);
    MATRIX.iter().for_each(|m| mvhd.extend_from_slice(&m.to_be_bytes()));
    mvhd.extend_from_slice(&[0; 24]);
    mvhd.extend_from_slice(&2u32.to_be_bytes());
    let mvhd = full(b"mvhd", 0, &mvhd[4..]);

    let mut tkhd = cat(&[&0u32.to_be_bytes(), &0u32.to_be_bytes(), &1u32.to_be_bytes(), &0u32.to_be_bytes(), &(ms as u32).to_be_bytes()]);
    tkhd.extend_from_slice(&[0; 8]);
    tkhd.extend_from_slice(&0u16.to_be_bytes());
    tkhd.extend_from_slice(&0u16.to_be_bytes());
    tkhd.extend_from_slice(&0x0100u16.to_be_bytes());
    tkhd.extend_from_slice(&0u16.to_be_bytes());
    MATRIX.iter().for_each(|m| tkhd.extend_from_slice(&m.to_be_bytes()));
    tkhd.extend_from_slice(&[0; 8]);
    let tkhd = full(b"tkhd", 3, &tkhd);

    let elst = boxed(
        b"edts",
        &full(b"elst", 0, &cat(&[&1u32.to_be_bytes(), &(ms as u32).to_be_bytes(), &(pre_skip as u32).to_be_bytes(), &1u16.to_be_bytes(), &0u16.to_be_bytes()])),
    );

    let mdhd = full(b"mdhd", 0, &cat(&[&0u32.to_be_bytes(), &0u32.to_be_bytes(), &(GRANULE_RATE as u32).to_be_bytes(), &(media_len as u32).to_be_bytes(), &0x55c4u16.to_be_bytes(), &0u16.to_be_bytes()]));
    let hdlr = full(b"hdlr", 0, &cat(&[&0u32.to_be_bytes(), b"soun", &[0; 12], b"Vector\0"]));
    let smhd = full(b"smhd", 0, &[0; 4]);
    let dinf = boxed(b"dinf", &full(b"dref", 0, &cat(&[&1u32.to_be_bytes(), &full(b"url ", 1, &[])])));

    let dops = boxed(
        b"dOps",
        &cat(&[&[0, 1], &pre_skip.to_be_bytes(), &input_rate.to_be_bytes(), &0i16.to_be_bytes(), &[0]]),
    );
    let entry = boxed(
        b"Opus",
        &cat(&[&[0; 6], &1u16.to_be_bytes(), &[0; 8], &1u16.to_be_bytes(), &16u16.to_be_bytes(), &[0; 4], &((GRANULE_RATE as u32) << 16).to_be_bytes(), &dops]),
    );
    let stsd = full(b"stsd", 0, &cat(&[&1u32.to_be_bytes(), &entry]));
    let n = packets.len() as u32;
    let stts = full(b"stts", 0, &cat(&[&1u32.to_be_bytes(), &n.to_be_bytes(), &per_frame.to_be_bytes()]));
    let stsc = full(b"stsc", 0, &cat(&[&1u32.to_be_bytes(), &1u32.to_be_bytes(), &n.to_be_bytes(), &1u32.to_be_bytes()]));
    let mut sizes = cat(&[&0u32.to_be_bytes(), &n.to_be_bytes()]);
    packets.iter().for_each(|p| sizes.extend_from_slice(&(p.len() as u32).to_be_bytes()));
    let stsz = full(b"stsz", 0, &sizes);

    let moov_with = |offset: u32| {
        let stco = full(b"stco", 0, &cat(&[&1u32.to_be_bytes(), &offset.to_be_bytes()]));
        let stbl = boxed(b"stbl", &cat(&[&stsd, &stts, &stsc, &stsz, &stco]));
        let minf = boxed(b"minf", &cat(&[&smhd, &dinf, &stbl]));
        let mdia = boxed(b"mdia", &cat(&[&mdhd, &hdlr, &minf]));
        boxed(b"moov", &cat(&[&mvhd, &boxed(b"trak", &cat(&[&tkhd, &elst, &mdia]))]))
    };
    let moov_len = moov_with(0).len();
    let data_at = (ftyp.len() + moov_len + 8) as u32;
    let moov = moov_with(data_at);

    let data_len: usize = packets.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(ftyp.len() + moov.len() + 8 + data_len);
    out.extend_from_slice(&ftyp);
    out.extend_from_slice(&moov);
    out.extend_from_slice(&(8 + data_len as u32).to_be_bytes());
    out.extend_from_slice(b"mdat");
    packets.iter().for_each(|p| out.extend_from_slice(p));
    out
}
