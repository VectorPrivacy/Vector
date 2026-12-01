//! A calendar for a day or a span of days: a month at a time, the usual spans a tap away. Its
//! state lives with whoever shows it, and picks come back through `on`.

use std::rc::Rc;

use chrono::{Datelike, Duration, NaiveDate};
use gpui::prelude::*;
use gpui::{AnyElement, App, FontWeight, SharedString, Window, div, px, svg};

use crate::kit::Tipped as _;
use crate::t;
use crate::theme::*;

/// The month shown, and the span picked so far: a first day, then a last.
#[derive(Clone, Debug, PartialEq)]
pub struct DateRange {
    /// The first of the month shown.
    pub shown: NaiveDate,
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// Months forward (or back, negative).
    Month(i32),
    Day(NaiveDate),
    Span(NaiveDate, NaiveDate),
    Clear,
    Done,
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

fn first_of(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap_or(d)
}

impl DateRange {
    /// Showing `span`'s month, or this month when nothing is picked.
    pub fn new(span: Option<(NaiveDate, NaiveDate)>, today: NaiveDate) -> Self {
        let (from, to) = span.map_or((None, None), |(a, b)| (Some(a), (b != a).then_some(b)));
        Self { shown: first_of(from.unwrap_or(today)), from, to }
    }

    /// The span picked: one day until a second is.
    pub fn span(&self) -> Option<(NaiveDate, NaiveDate)> {
        self.from.map(|a| (a, self.to.unwrap_or(a)))
    }

    /// Applies `act`; true when it finishes the picking.
    pub fn act(&mut self, act: &Act) -> bool {
        match act {
            Act::Month(n) => {
                let months = self.shown.year() * 12 + self.shown.month0() as i32 + n;
                if let Some(d) = NaiveDate::from_ymd_opt(months.div_euclid(12), months.rem_euclid(12) as u32 + 1, 1) {
                    self.shown = d;
                }
            }
            Act::Day(d) => match (self.from, self.to) {
                // A second day ends the span, whichever way round the two were picked.
                (Some(a), None) if *d != a => {
                    let (a, b) = if *d < a { (*d, a) } else { (a, *d) };
                    self.from = Some(a);
                    self.to = Some(b);
                }
                _ => {
                    self.from = Some(*d);
                    self.to = None;
                }
            },
            Act::Span(a, b) => {
                self.from = Some(*a);
                self.to = (b != a).then_some(*b);
                self.shown = first_of(*b);
            }
            Act::Clear => {
                self.from = None;
                self.to = None;
            }
            Act::Done => return true,
        }
        false
    }

    fn holds(&self, d: NaiveDate) -> bool {
        self.span().is_some_and(|(a, b)| a <= d && d <= b)
    }
}

/// The spans offered beside the calendar, ending today.
pub fn presets(today: NaiveDate) -> Vec<(SharedString, NaiveDate, NaiveDate)> {
    let yesterday = today - Duration::days(1);
    vec![
        (t::search_today(), today, today),
        (t::search_yesterday(), yesterday, yesterday),
        (t::datepick_last_7(), today - Duration::days(6), today),
        (t::datepick_last_30(), today - Duration::days(29), today),
        (t::datepick_this_month(), first_of(today), today),
        (t::datepick_this_year(), NaiveDate::from_ymd_opt(today.year(), 1, 1).unwrap_or(today), today),
    ]
}

/// The weeks of `shown`'s month, from the language's first weekday: `None` pads either end.
fn weeks(shown: NaiveDate, week_start: u32) -> Vec<[Option<NaiveDate>; 7]> {
    let lead = (shown.weekday().num_days_from_sunday() + 7 - week_start) % 7;
    let mut out = Vec::new();
    let mut week = [None; 7];
    let mut col = lead as usize;
    let mut d = shown;
    while d.month() == shown.month() {
        week[col] = Some(d);
        col += 1;
        if col == 7 {
            out.push(week);
            week = [None; 7];
            col = 0;
        }
        d += Duration::days(1);
    }
    if col > 0 {
        out.push(week);
    }
    out
}

const CELL: f32 = 36.;

/// The calendar, its spans and its buttons. `key` keeps its ids apart from another on screen.
pub fn view(key: &str, r: &DateRange, today: NaiveDate, on: &OnAct) -> AnyElement {
    let dates = &vector_i18n::locale().dates;
    let click = |act: Act| {
        let on = on.clone();
        move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| on(act.clone(), window, cx)
    };
    let id = |part: String| SharedString::from(format!("{key}-{part}"));
    let arrow = |part: &str, icon: &'static str, tip: SharedString, n: i32| {
        div()
            .id(id(part.into()))
            .tip(tip)
            .size(px(28.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|d| d.bg(white_a(0.08)))
            .on_click(click(Act::Month(n)))
            .child(svg().path(icon).size(px(14.)).text_color(white_a(0.75)))
    };
    let title = format!("{} {}", dates.months[r.shown.month0() as usize], r.shown.year());
    let head = div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(32.))
        .child(arrow("prev", "icons/chevron-left.svg", t::datepick_prev(), -1))
        .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child(title))
        .child(arrow("next", "icons/chevron-right.svg", t::datepick_next(), 1));
    let start = u32::from(dates.week_start);
    let names = div().flex().children((0..7).map(|i| {
        let name = &dates.weekdays_short[((start + i) % 7) as usize];
        div()
            .w(px(CELL))
            .flex()
            .justify_center()
            .text_size(px(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(c(LIST_TIME))
            .child(name.chars().take(2).collect::<String>())
    }));
    let span = r.span();
    let grid = div().flex().flex_col().gap(px(2.)).children(weeks(r.shown, start).into_iter().map(|week| {
        div().flex().children(week.into_iter().map(|d| {
            let Some(d) = d else { return div().size(px(CELL)).into_any_element() };
            let end = span.is_some_and(|(a, b)| d == a || d == b);
            let inside = r.holds(d);
            let later = d > today;
            // The span's band runs under its days; its ends are filled circles.
            let band = inside && span.is_some_and(|(a, b)| a != b);
            div()
                .size(px(CELL))
                .flex()
                .items_center()
                .justify_center()
                .when(band, |el| {
                    let (a, b) = span.unwrap_or((d, d));
                    el.bg(ca(0x33, 0xdb, 0x98, 0.14))
                        .when(d == a, |el| el.rounded_l(px(CELL / 2.)))
                        .when(d == b, |el| el.rounded_r(px(CELL / 2.)))
                })
                .child(
                    div()
                        .id(id(format!("day-{d}")))
                        .size(px(CELL - 4.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(13.))
                        .when(end, |el| el.bg(c(PRIMARY)).text_color(c(BADGE_INK)).font_weight(FontWeight::BOLD))
                        .when(!end && d == today, |el| el.border_1().border_color(c(PRIMARY)))
                        .when(!end && later, |el| el.text_color(white_a(0.25)))
                        .when(!end && !later, |el| el.text_color(c(TEXT)).hover(|h| h.bg(white_a(0.08))))
                        .when(!later, |el| el.cursor_pointer().on_click(click(Act::Day(d))))
                        .child(d.day().to_string()),
                )
                .into_any_element()
        }))
    }));
    let preset_rows = presets(today).into_iter().enumerate().map(|(i, (label, a, b))| {
        let on_it = span == Some((a, b));
        div()
            .id(id(format!("preset-{i}")))
            .h(px(30.))
            .px(px(12.))
            .flex()
            .items_center()
            .rounded(px(8.))
            .text_size(px(13.))
            .cursor_pointer()
            .when(on_it, |d| d.bg(white_a(0.1)).text_color(c(TEXT)).font_weight(FontWeight::SEMIBOLD))
            .when(!on_it, |d| d.text_color(white_a(0.7)).hover(|h| h.bg(white_a(0.06))))
            .on_click(click(Act::Span(a, b)))
            .child(label)
    });
    let button = |part: &str, label: SharedString, primary: bool, act: Act, enabled: bool| {
        div()
            .id(id(part.into()))
            .h(px(30.))
            .px(px(14.))
            .flex()
            .items_center()
            .rounded(px(15.))
            .text_size(px(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .when(primary && enabled, |d| d.bg(c(PRIMARY)).text_color(c(BADGE_INK)))
            .when(!primary, |d| d.border_1().border_color(white_a(0.12)).text_color(white_a(0.8)))
            .when(!enabled, |d| d.opacity(0.4))
            .when(enabled, |d| d.cursor_pointer().on_click(click(act)))
            .child(label)
    };
    let picked = span.is_some();
    div()
        .flex()
        .gap(px(16.))
        .child(div().flex().flex_col().gap(px(2.)).w(px(140.)).children(preset_rows))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(head)
                .child(names)
                .child(grid)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap(px(8.))
                        .pt(px(6.))
                        .child(button("clear", t::datepick_clear(), false, Act::Clear, picked))
                        .child(button("done", t::datepick_apply(), true, Act::Done, picked)),
                ),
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
    fn two_days_make_a_span_either_way_round() {
        let mut r = DateRange::new(None, d(2026, 12, 1));
        r.act(&Act::Day(d(2026, 11, 20)));
        assert_eq!(r.span(), Some((d(2026, 11, 20), d(2026, 11, 20))));
        r.act(&Act::Day(d(2026, 11, 3)));
        assert_eq!(r.span(), Some((d(2026, 11, 3), d(2026, 11, 20))));
        // A third day starts again.
        r.act(&Act::Day(d(2026, 11, 25)));
        assert_eq!(r.span(), Some((d(2026, 11, 25), d(2026, 11, 25))));
    }

    #[test]
    fn months_step_across_years() {
        let mut r = DateRange::new(None, d(2026, 1, 15));
        r.act(&Act::Month(-1));
        assert_eq!(r.shown, d(2025, 12, 1));
        r.act(&Act::Month(13));
        assert_eq!(r.shown, d(2027, 1, 1));
    }

    #[test]
    fn weeks_start_on_the_languages_first_day() {
        // 1 December 2026 is a Tuesday.
        let monday = weeks(d(2026, 12, 1), 1);
        assert_eq!(monday[0][1], Some(d(2026, 12, 1)));
        assert_eq!(monday[0][0], None);
        let sunday = weeks(d(2026, 12, 1), 0);
        assert_eq!(sunday[0][2], Some(d(2026, 12, 1)));
        assert_eq!(monday.iter().flatten().flatten().count(), 31);
    }
}
