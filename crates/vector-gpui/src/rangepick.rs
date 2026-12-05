//! A calendar for picking one day or a span of days: presets, one or two months side by side,
//! a hover preview of the span, and optional per-day counts that light the days holding
//! something. The owner keeps a [`RangePick`], feeds [`PickAct`]s back into it, and acts on
//! what [`RangePick::act`] returns.

use std::rc::Rc;

use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};
use gpui::prelude::*;
use gpui::{AnyElement, App, FontWeight, SharedString, Window, div, px, svg};

use crate::kit::Tipped as _;
use crate::t;
use crate::theme::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Today,
    Yesterday,
    Last7,
    Last30,
    ThisMonth,
    LastMonth,
    ThisYear,
}

pub const PRESETS: [Preset; 7] =
    [Preset::Today, Preset::Yesterday, Preset::Last7, Preset::Last30, Preset::ThisMonth, Preset::LastMonth, Preset::ThisYear];

impl Preset {
    pub fn label(self) -> SharedString {
        match self {
            Preset::Today => t::daterange_today(),
            Preset::Yesterday => t::daterange_yesterday(),
            Preset::Last7 => t::daterange_last_7(),
            Preset::Last30 => t::daterange_last_30(),
            Preset::ThisMonth => t::daterange_this_month(),
            Preset::LastMonth => t::daterange_last_month(),
            Preset::ThisYear => t::daterange_this_year(),
        }
    }

    /// The days it covers, both ends included.
    pub fn span(self, today: NaiveDate) -> (NaiveDate, NaiveDate) {
        let first = first_of(today);
        match self {
            Preset::Today => (today, today),
            Preset::Yesterday => (today - Duration::days(1), today - Duration::days(1)),
            Preset::Last7 => (today - Duration::days(6), today),
            Preset::Last30 => (today - Duration::days(29), today),
            Preset::ThisMonth => (first, today),
            Preset::LastMonth => (shift(first, -1), first - Duration::days(1)),
            Preset::ThisYear => (NaiveDate::from_ymd_opt(today.year(), 1, 1).unwrap_or(today), today),
        }
    }
}

fn first_of(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap_or(d)
}

/// The first of the month `by` months from `first`.
fn shift(first: NaiveDate, by: i32) -> NaiveDate {
    let m = first.year() * 12 + first.month0() as i32 + by;
    NaiveDate::from_ymd_opt(m.div_euclid(12), m.rem_euclid(12) as u32 + 1, 1).unwrap_or(first)
}

pub enum PickAct {
    /// Months forward (or back, negative).
    Shift(i32),
    Day(NaiveDate),
    Hover(Option<NaiveDate>),
    Preset(Preset),
    Clear,
}

/// What an act settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picked {
    Span(NaiveDate, NaiveDate),
    Cleared,
}

pub struct RangePick {
    /// The first of the leftmost month shown.
    pub shown: NaiveDate,
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
    pub hover: Option<NaiveDate>,
    pub today: NaiveDate,
    /// Days after this can't be picked.
    pub last: Option<NaiveDate>,
    /// Counts per day from the first day shown, when the owner has them.
    marks: Option<(NaiveDate, Vec<u32>)>,
}

impl RangePick {
    /// Opens on `span`'s month when given, else on this month, `months` wide, so the last
    /// month shown is the one wanted.
    pub fn new(today: NaiveDate, span: Option<(NaiveDate, NaiveDate)>, months: usize) -> Self {
        let anchor = span.map_or(today, |(_, b)| b);
        Self {
            shown: shift(first_of(anchor), 1 - months.max(1) as i32),
            start: span.map(|s| s.0),
            end: span.map(|s| s.1),
            hover: None,
            today,
            last: None,
            marks: None,
        }
    }

    /// The days on screen for `months` months: the first, and the day after the last.
    pub fn days(&self, months: usize) -> (NaiveDate, NaiveDate) {
        (self.shown, shift(self.shown, months.max(1) as i32))
    }

    /// Counts per day from `first`, as [`RangePick::days`] asks.
    pub fn set_marks(&mut self, first: NaiveDate, counts: Vec<u32>) {
        self.marks = Some((first, counts));
    }

    pub fn has_marks(&self) -> bool {
        self.marks.is_some()
    }

    fn count(&self, d: NaiveDate) -> Option<u32> {
        let (first, counts) = self.marks.as_ref()?;
        let i = (d - *first).num_days();
        (i >= 0).then(|| counts.get(i as usize).copied()).flatten()
    }

    pub fn act(&mut self, act: PickAct) -> Option<Picked> {
        match act {
            PickAct::Shift(by) => {
                self.shown = shift(self.shown, by);
                self.marks = None;
                None
            }
            PickAct::Hover(d) => {
                self.hover = d;
                None
            }
            PickAct::Clear => {
                self.start = None;
                self.end = None;
                Some(Picked::Cleared)
            }
            PickAct::Preset(p) => {
                let (a, b) = p.span(self.today);
                self.start = Some(a);
                self.end = Some(b);
                Some(Picked::Span(a, b))
            }
            PickAct::Day(d) => {
                if self.last.is_some_and(|l| d > l) {
                    return None;
                }
                match (self.start, self.end) {
                    (Some(a), None) => {
                        let (a, b) = if d < a { (d, a) } else { (a, d) };
                        self.start = Some(a);
                        self.end = Some(b);
                        Some(Picked::Span(a, b))
                    }
                    _ => {
                        self.start = Some(d);
                        self.end = None;
                        None
                    }
                }
            }
        }
    }

    /// The span drawn: the one picked, or the one the pointer would pick.
    fn drawn(&self) -> Option<(NaiveDate, NaiveDate)> {
        match (self.start, self.end, self.hover) {
            (Some(a), Some(b), _) => Some((a, b)),
            (Some(a), None, Some(h)) => Some(if h < a { (h, a) } else { (a, h) }),
            (Some(a), None, None) => Some((a, a)),
            _ => None,
        }
    }
}

fn at_noon(d: NaiveDate) -> Option<chrono::DateTime<Local>> {
    Local.from_local_datetime(&d.and_hms_opt(12, 0, 0)?).earliest()
}

/// A span in words: a preset's name when it is one, else its dates.
pub fn label(a: NaiveDate, b: NaiveDate, today: NaiveDate) -> String {
    use crate::dates::DateStyle;
    if let Some(p) = PRESETS.into_iter().find(|p| p.span(today) == (a, b)) {
        return p.label().to_string();
    }
    let (Some(ta), Some(tb)) = (at_noon(a), at_noon(b)) else { return String::new() };
    if a == b {
        return crate::dates::date(&ta, DateStyle::Medium);
    }
    let from = if a.year() == b.year() { crate::dates::date(&ta, DateStyle::DayMonth) } else { crate::dates::date(&ta, DateStyle::Medium) };
    t::daterange_span(from, crate::dates::date(&tb, DateStyle::Medium)).to_string()
}

pub type OnPick = Rc<dyn Fn(PickAct, &mut Window, &mut App)>;

fn send(on: &OnPick, act: impl Fn() -> PickAct + 'static) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| {
        cx.stop_propagation();
        on(act(), w, cx)
    }
}

const CELL: f32 = 32.;
const ROW: f32 = 30.;

fn arrow(id: &'static str, icon: &'static str, tip: SharedString, by: i32, on: &OnPick) -> AnyElement {
    div()
        .id(id)
        .tip(tip)
        .size(px(28.))
        .rounded(px(7.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.08)))
        .on_click(send(on, move || PickAct::Shift(by)))
        .child(svg().path(icon).size(px(14.)).text_color(c(ICON_MUTED)))
        .into_any_element()
}

fn month(p: &RangePick, first: NaiveDate, ix: usize, on: &OnPick) -> AnyElement {
    let loc = vector_i18n::locale();
    let names = &loc.dates;
    let start = names.week_start as u32 % 7;
    let lead = (first.weekday().num_days_from_sunday() + 7 - start) % 7;
    let len = (shift(first, 1) - first).num_days() as u32;
    let drawn = p.drawn();
    let marked = p.has_marks();
    let head = div().flex().children((0..7).map(|i| {
        div()
            .w(px(CELL))
            .h(px(22.))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(c(LIST_TIME))
            .child(names.weekdays_short[((start + i) % 7) as usize].to_string())
    }));
    let rows = (lead + len).div_ceil(7);
    let mut grid = div().flex().flex_col().gap(px(2.));
    for r in 0..rows {
        let mut row = div().flex();
        for col in 0..7 {
            let k = r * 7 + col;
            if k < lead || k >= lead + len {
                row = row.child(div().w(px(CELL)).h(px(ROW)));
                continue;
            }
            let d = first + Duration::days((k - lead) as i64);
            let late = p.last.is_some_and(|l| d > l);
            let inside = drawn.is_some_and(|(a, b)| d >= a && d <= b);
            let edge = drawn.is_some_and(|(a, b)| d == a || d == b);
            let (from_edge, to_edge) = drawn.map_or((false, false), |(a, b)| (d == a, d == b));
            let preview = p.end.is_none() && p.start.is_some();
            let count = p.count(d);
            let band = inside && !(from_edge && to_edge);
            let num = crate::lang::num(d.day());
            let text = if late {
                white_a(0.18)
            } else if edge {
                c(APP_BG)
            } else if marked && count == Some(0) {
                white_a(0.38)
            } else {
                c(TEXT)
            };
            let cell = div()
                .id(SharedString::from(format!("rp-{ix}-{}", d.ordinal())))
                .w(px(CELL))
                .h(px(ROW))
                .flex()
                .items_center()
                .justify_center()
                .when(band, |s| {
                    s.bg(white_a(if preview { 0.05 } else { 0.08 }))
                        .when(from_edge || col == 0, |s| s.rounded_l(px(ROW / 2.)))
                        .when(to_edge || col == 6, |s| s.rounded_r(px(ROW / 2.)))
                })
                .when(!late, |s| {
                    let on_hover = on.clone();
                    s.cursor_pointer()
                        .on_click(send(on, move || PickAct::Day(d)))
                        .on_hover(move |h, w, cx| {
                            if *h {
                                on_hover(PickAct::Hover(Some(d)), w, cx)
                            }
                        })
                })
                .child(
                    div()
                        .relative()
                        .size(px(ROW - 2.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(13.))
                        .text_color(text)
                        .when(edge, |s| s.bg(white_a(0.92)).font_weight(FontWeight::SEMIBOLD))
                        .when(!edge && d == p.today, |s| s.border_1().border_color(white_a(0.35)))
                        .when(!edge && !late, |s| s.hover(|s| s.bg(white_a(0.1))))
                        .child(num)
                        .when(count.is_some_and(|n| n > 0), |s| {
                            s.child(
                                div()
                                    .absolute()
                                    .bottom(px(2.))
                                    .left(px((ROW - 2.) / 2. - 1.5))
                                    .size(px(3.))
                                    .rounded_full()
                                    .bg(if edge { ca(0, 0, 0, 0.5) } else { white_a(0.5) }),
                            )
                        }),
                );
            row = row.child(cell);
        }
        grid = grid.child(row);
    }
    let title = t::daterange_month(names.months[first.month0() as usize].to_string(), crate::lang::digits(first.year().to_string()));
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(div().h(px(28.)).flex().items_center().justify_center().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(title))
        .child(head)
        .child(grid)
        .into_any_element()
}

fn preset_row(p: &RangePick, preset: Preset, on: &OnPick) -> AnyElement {
    let on_now = p.start.zip(p.end) == Some(preset.span(p.today));
    div()
        .id(SharedString::from(format!("rp-preset-{preset:?}")))
        .h(px(30.))
        .px(px(10.))
        .flex()
        .items_center()
        .rounded(px(7.))
        .text_size(px(13.))
        .whitespace_nowrap()
        .cursor_pointer()
        .text_color(if on_now { c(TEXT) } else { white_a(0.72) })
        .when(on_now, |s| s.bg(white_a(0.08)).font_weight(FontWeight::SEMIBOLD))
        .hover(|s| s.bg(white_a(0.06)))
        .on_click(send(on, move || PickAct::Preset(preset)))
        .child(preset.label())
        .into_any_element()
}

/// The picker: presets beside `months` months on a wide surface, above one month when slim.
pub fn view(p: &RangePick, months: usize, slim: bool, on: &OnPick) -> AnyElement {
    let months = months.max(1);
    let any = div()
        .id("rp-any")
        .h(px(30.))
        .px(px(10.))
        .flex()
        .items_center()
        .rounded(px(7.))
        .text_size(px(13.))
        .whitespace_nowrap()
        .cursor_pointer()
        .text_color(white_a(0.72))
        .when(p.start.is_none(), |s| s.text_color(c(TEXT)).bg(white_a(0.08)).font_weight(FontWeight::SEMIBOLD))
        .hover(|s| s.bg(white_a(0.06)))
        .on_click(send(on, || PickAct::Clear))
        .child(t::daterange_any());
    let presets = PRESETS.into_iter().map(|pr| preset_row(p, pr, on)).chain(std::iter::once(any.into_any_element()));
    let side: AnyElement = if slim {
        div().flex().flex_wrap().gap(px(4.)).children(presets).into_any_element()
    } else {
        div().flex().flex_col().gap(px(2.)).w(px(140.)).flex_shrink_0().children(presets).into_any_element()
    };
    let calendars = div()
        .relative()
        .flex()
        .gap(px(20.))
        .children((0..months).map(|i| month(p, shift(p.shown, i as i32), i, on)))
        .child(div().absolute().top_0().left_0().child(arrow("rp-prev", "icons/chevron-left.svg", t::daterange_prev(), -1, on)))
        .child(div().absolute().top_0().right_0().child(arrow("rp-next", "icons/chevron-right.svg", t::daterange_next(), 1, on)));
    let hovered = p.hover.and_then(|d| Some((d, p.count(d)?, at_noon(d)?)));
    let hint = match (hovered, p.start, p.end) {
        (Some((_, n, at)), ..) if n > 0 => t::daterange_day_hover(n as usize, crate::dates::date(&at, crate::dates::DateStyle::Medium)),
        (_, Some(a), Some(b)) => label(a, b, p.today).into(),
        (_, Some(_), None) => t::daterange_pick_end(),
        _ => t::daterange_pick_start(),
    };
    div()
        .id("rangepick")
        .flex()
        .when(slim, |d| d.flex_col())
        .gap(px(16.))
        .on_hover({
            let on = on.clone();
            move |h, w, cx| {
                if !h {
                    on(PickAct::Hover(None), w, cx)
                }
            }
        })
        .child(side)
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.))
                .child(calendars)
                .child(div().text_size(px(12.)).text_color(c(LIST_TIME)).child(hint)),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn two_clicks_make_a_span_either_way_round() {
        let mut p = RangePick::new(d(2026, 12, 1), None, 2);
        assert_eq!(p.shown, d(2026, 11, 1));
        assert_eq!(p.act(PickAct::Day(d(2026, 11, 20))), None);
        assert_eq!(p.act(PickAct::Day(d(2026, 11, 3))), Some(Picked::Span(d(2026, 11, 3), d(2026, 11, 20))));
        // A third click starts over; the same day twice is that one day.
        assert_eq!(p.act(PickAct::Day(d(2026, 11, 5))), None);
        assert_eq!(p.act(PickAct::Day(d(2026, 11, 5))), Some(Picked::Span(d(2026, 11, 5), d(2026, 11, 5))));
    }

    #[test]
    fn days_past_the_last_are_refused() {
        let mut p = RangePick::new(d(2026, 12, 1), None, 1);
        p.last = Some(d(2026, 12, 1));
        assert_eq!(p.act(PickAct::Day(d(2026, 12, 2))), None);
        assert_eq!(p.start, None);
    }

    #[test]
    fn presets_cover_whole_days() {
        let today = d(2026, 3, 15);
        assert_eq!(Preset::LastMonth.span(today), (d(2026, 2, 1), d(2026, 2, 28)));
        assert_eq!(Preset::Last7.span(today), (d(2026, 3, 9), today));
        assert_eq!(Preset::LastMonth.span(d(2026, 1, 9)), (d(2025, 12, 1), d(2025, 12, 31)));
        assert_eq!(label(d(2026, 3, 9), today, today), "Last 7 days");
    }

    #[test]
    fn months_shift_across_years_and_marks_index_by_day() {
        let mut p = RangePick::new(d(2026, 1, 10), None, 2);
        assert_eq!(p.shown, d(2025, 12, 1));
        assert_eq!(p.days(2), (d(2025, 12, 1), d(2026, 2, 1)));
        p.set_marks(d(2025, 12, 1), vec![0; 62]);
        assert_eq!(p.count(d(2026, 1, 31)), Some(0));
        assert_eq!(p.count(d(2026, 2, 1)), None);
        p.act(PickAct::Shift(-13));
        assert_eq!(p.shown, d(2024, 11, 1));
        assert!(!p.has_marks());
    }
}
