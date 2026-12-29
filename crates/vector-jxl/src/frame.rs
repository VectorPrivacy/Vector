//! The codestream's image and frame headers (annexes A, D and F).

use crate::Layout;
use crate::bits::BitWriter;

pub(crate) const GROUP_SIDE: usize = 256;
pub(crate) const LF_GROUP_SIDE: usize = 2048;
/// An LF group is eight groups a side.
pub(crate) const LF_GROUP_SIDE_SHIFT: u32 = 3;

fn size(w: &mut BitWriter, width: usize, height: usize) {
    let side = |w: &mut BitWriter, side: usize| {
        let v = side as u64 - 1;
        let (selector, n) = match v {
            0..0x200 => (0, 9),
            0x200..0x2000 => (1, 13),
            0x2000..0x40000 => (2, 18),
            _ => (3, 30),
        };
        w.put(2, selector);
        w.put(n, v);
    };
    w.put(1, 0); // not the small form
    side(w, height);
    w.put(3, 0); // width follows
    side(w, width);
}

/// Signature, size and metadata of an 8-bit sRGB picture.
fn image_header(w: &mut BitWriter, width: usize, height: usize, layout: Layout) {
    w.put(16, 0x0AFF);
    size(w, width, height);
    w.put(1, 0); // metadata not all default
    w.put(1, 0); // no extra fields
    w.put(1, 0); // integer samples
    w.put(2, 0); // 8 bits
    w.put(1, 1); // 16-bit buffers suffice
    match layout {
        Layout::Rgb => w.put(2, 0),
        Layout::Rgba => {
            w.put(2, 1); // one extra channel
            w.put(1, 1); // 8-bit alpha
        }
    }
    w.put(1, 0); // not XYB
    w.put(1, 1); // sRGB
    w.put(2, 0); // no extensions
    w.put(1, 1); // default transform data
    w.align();
}

/// One modular frame with the sections given, in table-of-contents order.
pub(crate) fn assemble(
    width: usize,
    height: usize,
    layout: Layout,
    group_shift: u32,
    sections: &[Vec<u8>],
) -> Vec<u8> {
    let body: usize = sections.iter().map(Vec::len).sum();
    let mut w = BitWriter::with_capacity(body + 64 + 4 * sections.len());
    image_header(&mut w, width, height, layout);
    let alpha = layout == Layout::Rgba;
    w.put(1, 0); // frame header not all default
    w.put(2, 0); // regular frame
    w.put(1, 1); // modular
    w.put(2, 0); // no flags
    w.put(1, 0); // not YCbCr
    w.put(2, 0); // no upsampling
    if alpha {
        w.put(2, 0);
    }
    w.put(2, u64::from(group_shift)); // groups of 128 << this
    w.put(2, 0); // one pass
    w.put(1, 0); // whole canvas
    w.put(2, 0); // replace
    if alpha {
        w.put(2, 0);
    }
    w.put(1, 1); // last frame
    w.put(2, 0); // no name
    w.put(1, 0); // restoration filters not default
    w.put(1, 0); // no gaborish
    w.put(2, 0); // no edge-preserving filter
    w.put(2, 0); // no filter extensions
    w.put(2, 0); // no frame extensions
    finish(w, sections)
}

/// The table of contents and the sections it lists, after a frame header.
pub(crate) fn finish(mut w: BitWriter, sections: &[Vec<u8>]) -> Vec<u8> {
    w.put(1, 0); // sections in order
    w.align();
    for section in sections {
        let len = section.len() as u64;
        let (selector, offset, n) = match len {
            0..1024 => (0, 0, 10),
            1024..17408 => (1, 1024, 14),
            17408..4_211_712 => (2, 17408, 22),
            _ => (3, 4_211_712, 30),
        };
        w.put(2, selector);
        w.put(n, len - offset);
    }
    let mut out = w.finish();
    for section in sections {
        out.extend_from_slice(section);
    }
    out
}

/// Signature, size and all-default metadata: 8-bit sRGB coded as XYB.
pub(crate) fn xyb_header(w: &mut BitWriter, width: usize, height: usize) {
    w.put(16, 0x0AFF);
    size(w, width, height);
    w.put(1, 1); // metadata all default
    w.put(1, 1); // default transform data
    w.align();
}
