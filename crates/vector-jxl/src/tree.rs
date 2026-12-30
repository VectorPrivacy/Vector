//! Meta-adaptive trees for modular streams (annex H.4).

use crate::bits::BitWriter;
use crate::entropy::{CONFIG, PrefixCode, write_codes};

pub(crate) const ZERO: u32 = 0;
pub(crate) const LEFT: u32 = 1;
pub(crate) const GRADIENT: u32 = 5;
pub(crate) const WEIGHTED: u32 = 6;

pub(crate) enum Node {
    Leaf {
        context: usize,
        predictor: u32,
        offset: i32,
    },
    /// Goes to `above` when the property exceeds `value`.
    Split {
        property: u32,
        value: i32,
        above: Box<Node>,
        rest: Box<Node>,
    },
}

pub(crate) fn leaf(context: usize, predictor: u32, offset: i32) -> Node {
    Node::Leaf {
        context,
        predictor,
        offset,
    }
}

pub(crate) fn split(property: u32, value: i32, above: Node, rest: Node) -> Node {
    Node::Split {
        property,
        value,
        above: Box::new(above),
        rest: Box::new(rest),
    }
}

/// A balanced tree over the classes `low..=high` of one property; class `n` is above `n` thresholds.
pub(crate) fn ladder(
    property: u32,
    at: &[i16],
    low: usize,
    high: usize,
    leaf: &dyn Fn(usize) -> Node,
) -> Node {
    if low == high {
        return leaf(low);
    }
    let mid = (low + high) / 2;
    split(
        property,
        at[mid] as i32,
        ladder(property, at, mid + 1, high, leaf),
        ladder(property, at, low, mid, leaf),
    )
}

pub(crate) fn pack_signed(v: i32) -> u32 {
    ((v << 1) ^ (v >> 31)) as u32
}

/// The tree in the order the decoder reads it (breadth first), and each leaf's context in the
/// order the decoder numbers the leaves.
pub(crate) fn serialise(root: &Node) -> (Vec<u32>, Vec<usize>) {
    let mut queue = std::collections::VecDeque::from([root]);
    let (mut tokens, mut leaves) = (Vec::new(), Vec::new());
    while let Some(node) = queue.pop_front() {
        match node {
            Node::Leaf {
                context,
                predictor,
                offset,
            } => {
                tokens.extend([0, *predictor, pack_signed(*offset), 0, 0]);
                leaves.push(*context);
            }
            Node::Split {
                property,
                value,
                above,
                rest,
            } => {
                tokens.extend([property + 1, pack_signed(*value)]);
                queue.push_back(above);
                queue.push_back(rest);
            }
        }
    }
    (tokens, leaves)
}

pub(crate) fn write(w: &mut BitWriter, tokens: &[u32]) {
    let mut counts = [0u64; 64];
    for &t in tokens {
        counts[CONFIG.split(t).0 as usize] += 1;
    }
    let code = PrefixCode::from_counts(&counts);
    write_codes(w, &[0; 6], CONFIG, std::slice::from_ref(&code));
    for &t in tokens {
        let (token, n, bits) = CONFIG.split(t);
        code.put(w, token);
        w.put(n, bits as u64);
    }
}
