use crate::{Bounds, ScaledPixels};

/// Entries tested at once.
const LANES: usize = 16;

/// Finds the highest order among the bounds meeting a new one.
///
/// Two flat levels rather than a tree: painting is spatially coherent, so each run of [`LANES`]
/// insertions covers a small area. Inserting is an append, and each level is searched sixteen
/// bounds at a time.
#[derive(Debug, Default)]
pub(crate) struct BoundsTree {
    /// Every bounds, in insertion order.
    leaves: Vec<Group>,
    /// Lane `i` of group `n` covers `leaves[n * LANES + i]`: its extent and its highest order.
    nodes: Vec<Group>,
    len: usize,
    /// The first bounds given the highest order: most of what is painted lands on it.
    top: Option<(Extent, u32)>,
}

#[derive(Clone, Copy, Debug)]
struct Extent {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl Extent {
    #[inline(always)]
    fn meets(&self, other: &Extent) -> bool {
        self.left < other.right && self.right > other.left && self.top < other.bottom && self.bottom > other.top
    }
}

#[derive(Clone, Debug)]
struct Group {
    left: [f32; LANES],
    top: [f32; LANES],
    right: [f32; LANES],
    bottom: [f32; LANES],
    order: [u32; LANES],
}

impl Group {
    /// Meets nothing, and any extent grows it to itself.
    const EMPTY: Self = Group {
        left: [f32::INFINITY; LANES],
        top: [f32::INFINITY; LANES],
        right: [f32::NEG_INFINITY; LANES],
        bottom: [f32::NEG_INFINITY; LANES],
        order: [0; LANES],
    };

    #[inline(always)]
    fn grow(&mut self, lane: usize, e: &Extent, order: u32) {
        self.left[lane] = self.left[lane].min(e.left);
        self.top[lane] = self.top[lane].min(e.top);
        self.right[lane] = self.right[lane].max(e.right);
        self.bottom[lane] = self.bottom[lane].max(e.bottom);
        self.order[lane] = self.order[lane].max(order);
    }

    /// Each lane's order where it meets `e`, 0 elsewhere. Without branches, so it vectorises.
    #[inline(always)]
    fn meeting(&self, e: &Extent) -> [u32; LANES] {
        let mut out = [0; LANES];
        for i in 0..LANES {
            let meets = (self.left[i] < e.right) & (self.right[i] > e.left) & (self.top[i] < e.bottom) & (self.bottom[i] > e.top);
            out[i] = if meets { self.order[i] } else { 0 };
        }
        out
    }
}

impl BoundsTree {
    /// Clears all bounds, keeping their room.
    pub fn clear(&mut self) {
        self.leaves.clear();
        self.nodes.clear();
        self.len = 0;
        self.top = None;
    }

    /// Inserts bounds and returns their ordering: one greater than the highest among the
    /// bounds already here that intersect them.
    pub fn insert(&mut self, bounds: Bounds<ScaledPixels>) -> u32 {
        let (left, top) = (bounds.origin.x.0, bounds.origin.y.0);
        let e = Extent { left, top, right: left + bounds.size.width.0, bottom: top + bounds.size.height.0 };
        let order = self.highest_meeting(&e) + 1;
        let (leaf, lane) = (self.len / LANES, self.len % LANES);
        if lane == 0 {
            self.leaves.push(Group::EMPTY);
            if leaf % LANES == 0 {
                self.nodes.push(Group::EMPTY);
            }
        }
        self.leaves[leaf].grow(lane, &e, order);
        self.nodes[leaf / LANES].grow(leaf % LANES, &e, order);
        self.len += 1;
        if self.top.is_none_or(|(_, highest)| highest < order) {
            self.top = Some((e, order));
        }
        order
    }

    #[inline]
    fn highest_meeting(&self, e: &Extent) -> u32 {
        if let Some((top, order)) = &self.top
            && top.meets(e)
        {
            return *order;
        }
        let mut highest = 0;
        // Newest first: what was painted last near here is likeliest on top.
        for (n, node) in self.nodes.iter().enumerate().rev() {
            let reach = node.meeting(e);
            for i in (0..LANES).rev() {
                if reach[i] > highest {
                    highest = self.leaves[n * LANES + i].meeting(e).into_iter().fold(highest, u32::max);
                }
            }
        }
        highest
    }
}
