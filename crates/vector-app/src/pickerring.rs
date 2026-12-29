//! The ring a controller moves over the emoji panel while the on-screen keyboard has the sticks:
//! the D-pad steps it, A picks, and typing still searches.

use gpui::{App, Bounds, Context, Entity, ListOffset, Pixels, WeakEntity, Window, point, px};

use super::*;
use crate::keyboard::Dir;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Spot {
    Tab(Mode),
    Rail(Section),
    /// A list item and the column in it.
    Cell(usize, usize),
    /// A box of the GIF grid, the favourites' folder being the first while it shows.
    Gif(usize),
    /// A group of kaomoji and the place in it.
    Face(usize, usize),
}

#[derive(Default)]
pub(super) struct Ring {
    /// A controller opened the panel, so something is always ringed.
    on: bool,
    pub at: Option<Spot>,
    /// Until it has moved it stays on the first, whatever lands in the list.
    moved: bool,
    /// Where each kaomoji was last drawn, by group.
    pub faces: Rc<std::cell::RefCell<Vec<Vec<Bounds<Pixels>>>>>,
}

thread_local! {
    static SHOWN: std::cell::RefCell<Option<WeakEntity<EmojiPicker>>> = const { std::cell::RefCell::new(None) };
}

/// The open panel, while what is typed goes to its search.
pub fn open(window: &Window, cx: &App) -> Option<Entity<EmojiPicker>> {
    let picker = SHOWN.with_borrow(|s| s.clone())?.upgrade()?;
    let p = picker.read(cx);
    (p.creator.is_none() && p.search.read(cx).focus_handle(cx).is_focused(window)).then_some(picker)
}

impl EmojiPicker {
    pub(super) fn ring_opened(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        SHOWN.set(Some(cx.entity().downgrade()));
        self.ring.on = crate::keyboard::rest(window, cx);
        self.ring_home();
    }

    /// Back to the first: the panel opened, or what it lists changed under it.
    pub(super) fn ring_home(&mut self) {
        self.ring.moved = false;
        self.ring.at = if self.ring.on { self.first() } else { None };
    }

    /// The list was built anew, maybe with fewer rows.
    pub(super) fn ring_rebuilt(&mut self) {
        match self.ring.at {
            Some(Spot::Cell(item, col)) if self.ring.moved => {
                let cols = self.cells(item);
                self.ring.at = if cols > 0 { Some(Spot::Cell(item, col.min(cols - 1))) } else { self.first() };
            }
            Some(Spot::Cell(..)) => self.ring.at = self.first(),
            Some(Spot::Rail(Section::Pack(i))) if i >= self.packs.len() => self.ring.at = self.first(),
            _ => {}
        }
    }

    /// The mouse is what is used now.
    pub(super) fn ring_off(&mut self, cx: &mut Context<Self>) {
        self.ring.on = false;
        if self.ring.at.take().is_some() {
            cx.notify();
        }
    }

    fn cells(&self, item: usize) -> usize {
        match self.items.get(item) {
            Some(Item::Row { cells, .. }) => cells.len(),
            Some(Item::PackRow { cells, .. }) => cells.len(),
            _ => 0,
        }
    }

    pub(super) fn gif_tile(&self) -> bool {
        !self.gifs.fav_open && self.gifs.query.is_empty() && crate::gifstar::count() > 0
    }

    fn gif_count(&self) -> usize {
        match (self.gifs.fav_open, &self.gifs.phase) {
            (true, _) => crate::gifstar::count(),
            (_, GifPhase::Ready) => self.gifs.items.len() + usize::from(self.gif_tile()),
            _ => 0,
        }
    }

    /// The kaomoji on show, by the headings they are under.
    pub(super) fn faces(&self) -> Vec<Vec<&'static Kaomoji>> {
        if !self.query.is_empty() {
            return vec![emoji::search_kaomoji(&self.query)];
        }
        let recents: Vec<_> = self.kaomoji_recents.iter().filter_map(|f| emoji::kaomoji(f)).collect();
        let recents = (!recents.is_empty()).then_some(recents);
        recents.into_iter().chain(emoji::KAOMOJI.iter().map(|c| c.items.iter().collect())).collect()
    }

    fn first(&self) -> Option<Spot> {
        match self.mode {
            Mode::Emoji => (0..self.items.len()).find(|&i| self.cells(i) > 0).map(|i| Spot::Cell(i, 0)),
            Mode::Gif => (self.gif_count() > 0).then_some(Spot::Gif(0)),
            Mode::Kaomoji => self.faces().iter().position(|g| !g.is_empty()).map(|g| Spot::Face(g, 0)),
        }
    }

    fn tabs(&self) -> Vec<Mode> {
        let mut tabs = vec![Mode::Emoji];
        if !self.no_gifs {
            tabs.push(Mode::Gif);
        }
        if !self.reaction {
            tabs.push(Mode::Kaomoji);
        }
        tabs
    }

    /// The rail's sections, down it.
    fn sections(&self) -> Vec<Section> {
        [Section::Recents, Section::All].into_iter().chain((0..self.packs.len()).map(Section::Pack)).collect()
    }

    pub fn ring_step(&mut self, dir: Dir, cx: &mut Context<Self>) {
        self.ring.on = true;
        let dir = match dir {
            Dir::Left if vector_i18n::is_rtl() => Dir::Right,
            Dir::Right if vector_i18n::is_rtl() => Dir::Left,
            d => d,
        };
        let to = match self.ring.at {
            Some(at) => self.beside(at, dir, cx),
            None => self.first(),
        };
        if to.is_some() {
            self.ring.at = to;
            self.ring.moved = true;
        }
        self.reveal();
        cx.notify();
    }

    /// The spot `dir` of `at`; none stays.
    fn beside(&mut self, at: Spot, dir: Dir, cx: &mut Context<Self>) -> Option<Spot> {
        let back = matches!(dir, Dir::Left | Dir::Up);
        let along = |i: usize, n: usize| if back { i.checked_sub(1) } else { Some(i + 1).filter(|&i| i < n) };
        let tab = Some(Spot::Tab(self.mode));
        match (at, dir) {
            (Spot::Tab(m), Dir::Left | Dir::Right) => {
                let tabs = self.tabs();
                let to = tabs[along(tabs.iter().position(|t| *t == m)?, tabs.len())?];
                self.set_mode(to, cx);
                Some(Spot::Tab(to))
            }
            (Spot::Tab(_), Dir::Down) => self.first(),
            (Spot::Tab(_), Dir::Up) => None,
            (Spot::Rail(s), Dir::Up | Dir::Down) => {
                let all = self.sections();
                let Some(to) = along(all.iter().position(|x| *x == s)?, all.len()) else { return tab.filter(|_| back) };
                self.jump(all[to], cx);
                Some(Spot::Rail(all[to]))
            }
            (Spot::Rail(s), Dir::Right) => {
                let from = self.starts.iter().find(|(x, _)| *x == s)?.1;
                (from..self.items.len()).find(|&i| self.cells(i) > 0).map(|i| Spot::Cell(i, 0))
            }
            (Spot::Rail(_), Dir::Left) => None,
            (Spot::Cell(_, 0), Dir::Left) if self.query.is_empty() => {
                let Spot::Cell(item, _) = at else { return None };
                self.starts.iter().rev().find(|(_, start)| *start <= item).map(|(s, _)| Spot::Rail(*s))
            }
            (Spot::Cell(item, col), Dir::Left | Dir::Right) => along(col, self.cells(item)).map(|c| Spot::Cell(item, c)),
            (Spot::Cell(item, col), _) => {
                let mut rows: Box<dyn Iterator<Item = usize>> = if back { Box::new((0..item).rev()) } else { Box::new(item + 1..self.items.len()) };
                let to = rows.find(|&i| self.cells(i) > 0);
                to.map(|i| Spot::Cell(i, col.min(self.cells(i) - 1))).or(tab.filter(|_| back))
            }
            (Spot::Gif(i), Dir::Left) => Some(Spot::Gif(i - i % 2)),
            (Spot::Gif(i), Dir::Right) => Some(Spot::Gif((i | 1).min(self.gif_count().checked_sub(1)?))),
            (Spot::Gif(i), Dir::Up) => i.checked_sub(2).map(Spot::Gif).or(tab),
            (Spot::Gif(i), Dir::Down) => {
                let last = self.gif_count().checked_sub(1)?;
                (last / 2 > i / 2).then(|| Spot::Gif((i + 2).min(last)))
            }
            (Spot::Face(g, i), _) => self.face_beside(g, i, dir).or(tab.filter(|_| dir == Dir::Up)),
        }
    }

    /// Kaomoji are as wide as they are: the nearest one that way, by where they were drawn.
    fn face_beside(&self, g: usize, i: usize, dir: Dir) -> Option<Spot> {
        let faces = self.ring.faces.borrow();
        let from = faces.get(g)?.get(i)?.center();
        let flat = matches!(dir, Dir::Left | Dir::Right);
        let sign = if matches!(dir, Dir::Left | Dir::Up) { -1. } else { 1. };
        let all = faces.iter().enumerate().flat_map(|(g, row)| row.iter().enumerate().map(move |(i, b)| (Spot::Face(g, i), b.center())));
        let scored = all.filter_map(|(s, at)| {
            let (x, y) = (f32::from(at.x - from.x), f32::from(at.y - from.y));
            let (along, off) = if flat { (x * sign, y) } else { (y * sign, x) };
            (along > 4. && (!flat || off.abs() < 8.)).then(|| (s, if flat { along } else { along * 20. + off.abs() }))
        });
        scored.min_by(|a, b| a.1.total_cmp(&b.1)).map(|s| s.0)
    }

    fn reveal(&mut self) {
        let scroll = |handle: &ScrollHandle, top: Pixels, bottom: Pixels| {
            let (view, at) = (handle.bounds().size.height, handle.offset());
            let y = if top < -at.y { -top } else if bottom > view - at.y { view - bottom } else { return };
            handle.set_offset(point(at.x, y.min(px(0.))));
        };
        match self.ring.at {
            Some(at @ Spot::Cell(item, _)) => {
                // The first row brings its heading back with it.
                if matches!(self.first(), Some(Spot::Cell(first, _)) if Spot::Cell(first, 0) == at || first == item) {
                    self.list.scroll_to(ListOffset::default());
                } else {
                    self.list.scroll_to_reveal_item(item);
                }
            }
            Some(Spot::Gif(i)) => {
                let top = px((i / 2) as f32 * (GIF_SIDE + GIF_GAP));
                scroll(&self.gifs.scroll, top, top + px(GIF_SIDE));
            }
            Some(Spot::Face(g, i)) => {
                let Some(b) = self.ring.faces.borrow().get(g).and_then(|r| r.get(i)).copied() else { return };
                let origin = self.kaomoji_list.bounds().top() + self.kaomoji_list.offset().y;
                let above = if (g, i) == (0, 0) { px(60.) } else { px(8.) };
                scroll(&self.kaomoji_list, b.top() - origin - above, b.bottom() - origin + px(8.));
            }
            _ => {}
        }
    }

    /// A on what is ringed.
    pub fn ring_press(&mut self, cx: &mut Context<Self>) {
        self.ring.on = true;
        match self.ring.at {
            None => self.ring_home(),
            Some(Spot::Tab(_)) => self.ring_step(Dir::Down, cx),
            Some(at @ Spot::Rail(_)) => {
                self.ring.at = self.beside(at, Dir::Right, cx).or(Some(at));
                self.ring.moved = true;
            }
            Some(Spot::Cell(item, col)) => {
                let cell = match self.items.get(item) {
                    Some(Item::Row { cells, .. }) => cells.get(col).cloned(),
                    Some(Item::PackRow { cells, .. }) => cells.get(col).cloned().map(Cell::Custom),
                    _ => None,
                };
                match cell {
                    Some(Cell::Stock(e)) => cx.emit(Picked(e.emoji.to_string(), false)),
                    Some(Cell::Custom(e)) => cx.emit(PickedCustom(e.code.clone(), e.url.clone(), false)),
                    None => {}
                }
            }
            Some(Spot::Gif(0)) if self.gif_tile() => self.gif_folder(true, cx),
            Some(Spot::Gif(i)) => {
                let link = if self.gifs.fav_open {
                    crate::gifstar::entries().into_iter().nth(i).map(|e| e.url)
                } else {
                    self.gifs.items.get(i - usize::from(self.gif_tile())).map(|g| g.id.clone())
                };
                if let Some(id) = link {
                    cx.emit(PickedGif(gif_link(&id)));
                }
            }
            Some(Spot::Face(g, i)) => {
                if let Some(k) = self.faces().get(g).and_then(|g| g.get(i)) {
                    self.pick_kaomoji(k.face, false, cx);
                }
            }
        }
        cx.notify();
    }

    /// B: out of the favourites' folder, else out of the panel.
    pub fn ring_back(&mut self, cx: &mut Context<Self>) {
        if self.mode == Mode::Gif && self.gifs.fav_open {
            self.gif_folder(false, cx);
        } else {
            cx.emit(Dismissed);
        }
    }

    pub(super) fn gif_folder(&mut self, open: bool, cx: &mut Context<Self>) {
        self.gif_veil();
        self.gifs.fav_open = open;
        self.gifs.scroll.set_offset(point(px(0.), px(0.)));
        if self.ring.at.is_some() {
            self.ring_home();
        }
        cx.notify();
    }
}

/// `el` with the ring around it, if it is on it.
pub(super) fn ringed<E: Styled>(el: E, on: bool) -> E {
    if on { el.border_2().border_color(c(crate::theme::ACCENT)).bg(white_a(0.1)) } else { el }
}
