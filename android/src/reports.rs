//! A4 monthly report. Coordinates follow the v1.2 layout in millimetres.
//! Text sizes are in points. The journal is paginated before drawing the footers.
use crate::{model::*, Result};
use chrono::Datelike;
use krilla::{
    color::rgb,
    geom::{PathBuilder, Point},
    metadata::Metadata,
    page::PageSettings,
    paint::Fill,
    surface::Surface,
    text::{Font, TextDirection},
    Document,
};
use std::{
    collections::HashMap,
    f32::consts::{FRAC_PI_2, TAU},
};

const MM: f32 = 72. / 25.4;
const INK: u32 = 0x1d1b38;
const MUTED: u32 = 0x62657b;
const RULE: u32 = 0xe4e5ef;
const SOFT: u32 = 0xf1eeff;
const PAPER: u32 = 0xf7f8fc;
const WHITE: u32 = 0xffffff;
const VIOLET: u32 = 0x6047db;
const ORANGE: u32 = 0xdb713a;
const OTHER: u32 = 0xb5b7cc;

fn price(b: &Book, n: Money) -> String {
    let raw = format_amount(n.abs());
    let (whole, frac) = raw.split_at(raw.find('.').unwrap_or(raw.len()));
    let mut out = String::new();
    if n < 0 {
        out.push('-');
    }
    for (i, ch) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(if crate::i18n::code() == "fr" {
                ' '
            } else {
                ','
            });
        }
        out.push(ch);
    }
    format!(
        "{out}{} {}",
        crate::i18n::decimal(frac.to_owned()),
        b.unit()
    )
}
fn share(v: Money, total: Money) -> String {
    if total == 0 {
        return "0%".into();
    }
    let pct = 100. * v as f64 / total as f64;
    if v > 0 && pct < 0.05 {
        "< 0.1%".into()
    } else {
        crate::i18n::decimal(format!("{pct:.1}%"))
    }
}
fn count(n: usize) -> String {
    crate::i18n::expenses(n)
}

struct Face<'a> {
    pdf: Font,
    metrics: rustybuzz::Face<'a>,
}
impl<'a> Face<'a> {
    fn new(data: &'a [u8]) -> Option<Self> {
        Some(Self {
            pdf: Font::new(data.to_vec().into(), 0)?,
            metrics: rustybuzz::Face::from_slice(data, 0)?,
        })
    }
    fn width(&self, text: &str, size: f32) -> f32 {
        let mut buf = rustybuzz::UnicodeBuffer::new();
        buf.push_str(text);
        let shaped = rustybuzz::shape(&self.metrics, &[], buf);
        let advance: f32 = shaped
            .glyph_positions()
            .iter()
            .map(|pos| pos.x_advance as f32)
            .sum();
        advance * size / self.pdf.units_per_em() / MM
    }
}
struct Fonts<'a> {
    normal: Face<'a>,
    bold: Face<'a>,
    arabic: Option<Face<'a>>,
}
impl Fonts<'_> {
    fn face(&self, text: &str, bold: bool) -> &Face<'_> {
        if text.chars().any(|ch| ('\u{600}'..='\u{6ff}').contains(&ch)) {
            if let Some(arabic) = &self.arabic {
                return arabic;
            }
        }
        if bold {
            &self.bold
        } else {
            &self.normal
        }
    }
    fn wrap(&self, s: &str, max: f32) -> Vec<String> {
        let clean = s.replace(['\n', '\r', '\t', '\u{a0}', '\u{202f}'], " ");
        let face = self.face(&clean, false);
        let mut lines = Vec::new();
        let mut text = clean.as_str();
        while !text.is_empty() {
            let mut width = 0.;
            let mut end = text.len();
            let mut space = 0;
            for (i, ch) in text.char_indices() {
                let advance = face
                    .metrics
                    .glyph_index(ch)
                    .and_then(|g| face.metrics.glyph_hor_advance(g))
                    .unwrap_or(650);
                width += advance as f32 * 9. / face.pdf.units_per_em() / MM;
                if width > max && i > 0 {
                    end = if space > 0 { space } else { i };
                    break;
                }
                if ch == ' ' {
                    space = i + 1
                }
            }
            lines.push(text[..end].trim_end().to_owned());
            text = &text[end..];
        }
        lines
    }
}
struct Page<'a> {
    surface: Surface<'a>,
    fonts: &'a Fonts<'a>,
}
#[derive(Clone, Copy)]
enum Align {
    Left,
    Right,
    Center,
}
use Align::*;
impl Page<'_> {
    fn fill(&mut self, c: u32) {
        self.surface.set_fill(Some(Fill {
            paint: rgb::Color::new((c >> 16) as u8, (c >> 8) as u8, c as u8).into(),
            ..Default::default()
        }))
    }
    #[allow(clippy::too_many_arguments)]
    fn text(
        &mut self,
        x: f32,
        y: f32,
        s: &str,
        size: f32,
        bold: bool,
        c: u32,
        align: Align,
        max: f32,
    ) {
        if s.is_empty() {
            return;
        }
        self.fill(c);
        // Shape each directional run separately. A date, amount or currency
        // inside an Arabic caption must retain its own digit/letter order.
        let bidi = unicode_bidi::BidiInfo::new(s, None);
        let Some(para) = bidi.paragraphs.first() else {
            return;
        };
        let (levels, runs) = bidi.visual_runs(para, para.range.clone());
        let pieces = runs
            .into_iter()
            .map(|range| {
                let rtl = levels[range.start].is_rtl();
                let text = &s[range];
                let font = self.fonts.face(text, bold);
                let width = font.width(text, size);
                (text, font, width, rtl)
            })
            .collect::<Vec<_>>();
        let width = pieces.iter().map(|p| p.2).sum::<f32>();
        let scale = if width > max { max / width } else { 1. };
        let mut left = x - width
            * scale
            * match align {
                Left => 0.,
                Right => 1.,
                Center => 0.5,
            };
        for (text, font, advance, rtl) in pieces {
            self.surface.draw_text(
                Point::from_xy(left * MM, y * MM),
                font.pdf.clone(),
                size * scale,
                text,
                false,
                if rtl {
                    TextDirection::RightToLeft
                } else {
                    TextDirection::LeftToRight
                },
            );
            left += advance * scale;
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32) {
        if w <= 0. || h <= 0. {
            return;
        }
        self.fill(c);
        let [x, y, w, h, r] = [x, y, w, h, r.min(w / 2.).min(h / 2.)].map(|t| t * MM);
        let mut b = PathBuilder::new();
        b.move_to(x + r, y);
        b.line_to(x + w - r, y);
        b.quad_to(x + w, y, x + w, y + r);
        b.line_to(x + w, y + h - r);
        b.quad_to(x + w, y + h, x + w - r, y + h);
        b.line_to(x + r, y + h);
        b.quad_to(x, y + h, x, y + h - r);
        b.line_to(x, y + r);
        b.quad_to(x, y, x + r, y);
        b.close();
        if let Some(path) = b.finish() {
            self.surface.draw_path(&path);
        }
    }
    fn ring(&mut self, x: f32, y: f32, inner: f32, outer: f32, start: f32, arc: f32, c: u32) {
        self.fill(c);
        let n = (arc * 28.).ceil().max(4.) as usize;
        let mut path = PathBuilder::new();
        for i in 0..=n {
            let a = start + arc * i as f32 / n as f32;
            let (px, py) = (MM * (x + outer * a.cos()), MM * (y + outer * a.sin()));
            if i == 0 {
                path.move_to(px, py);
            } else {
                path.line_to(px, py);
            }
        }
        for i in (0..=n).rev() {
            let a = start + arc * i as f32 / n as f32;
            path.line_to(MM * (x + inner * a.cos()), MM * (y + inner * a.sin()));
        }
        path.close();
        if let Some(p) = path.finish() {
            self.surface.draw_path(&p);
        }
    }
    fn dot(&mut self, x: f32, y: f32, r: f32, color: u32) {
        self.rect(x - r, y - r, r * 2., r * 2., r, color)
    }
    fn dash(&mut self, x: f32, y: f32, w: f32) {
        let mut dx = 0.;
        while dx < w {
            self.rect(x + dx, y - 0.215, 1.4f32.min(w - dx), 0.43, 0., ORANGE);
            dx += 2.4;
        }
    }
    fn header(&mut self, period: &str, made: Day, current: usize, pages: usize) {
        self.rect(13., 10., 8., 6., 1.3, INK);
        self.rect(12., 11.8, 10., 7.5, 1.7, VIOLET);
        self.rect(18., 14., 4.6, 3.2, 0.85, 0xd8cfff);
        self.dot(19.5, 15.6, 0.52, VIOLET);
        self.text(25., 17.4, "My Expenses", 14., true, INK, Left, 63.);
        self.text(198., 17.4, period, 11., true, VIOLET, Right, 106.);
        self.rect(12., 284., 186., 0.22, 0., RULE);
        self.text(
            12.,
            290.,
            &format!(
                "My Expenses   /   {period}   /   {} {}",
                crate::i18n::tr("Created on"),
                made.format("%d/%m/%Y")
            ),
            8.,
            false,
            MUTED,
            Left,
            140.,
        );
        self.text(
            198.,
            290.,
            &crate::i18n::phrase("Page {} of {}", &[&current, &pages]),
            8.,
            true,
            MUTED,
            Right,
            40.,
        );
    }
    fn bars(&mut self, values: &[Money], m: Day, limit: Option<Money>) {
        let annual = limit.is_some();
        let (x, y, w, h) = if annual {
            (24., 147., 80., 31.)
        } else {
            (24., 80., 174., 34.)
        };
        let peak = values
            .iter()
            .copied()
            .max()
            .unwrap_or(0)
            .max(limit.unwrap_or(0))
            .max(100);
        let cap = crate::chart::axis_top(peak);
        let step = w / values.len() as f32;
        let bw = step * if annual { 0.63 } else { 0.53 };
        for i in 0..=4 {
            let py = y + h * (1. - i as f32 / 4.);
            self.rect(x, py, w, if i == 0 { 0.25 } else { 0.15 }, 0., RULE);
            let label = ((cap * i as f32 / 4.).round() / 100.).to_string();
            self.text(x - 2., py + 0.9, &label, 7., false, MUTED, Right, 10.);
        }
        for (i, &v) in values.iter().enumerate() {
            let mid = x + (i as f32 + 0.5) * step;
            let bh = h * v as f32 / cap;
            self.rect(
                mid - bw / 2.,
                y + h - bh,
                bw,
                bh,
                0.8,
                if v == peak || annual && i == 11 {
                    VIOLET
                } else {
                    0x9a87f4
                },
            );
            let label = if annual {
                crate::i18n::date(shift(m, i as i32 - 11), "%b")
            } else {
                (i + 1).to_string()
            };
            self.text(
                mid,
                y + h + 4.1,
                &label,
                if annual { 6.4 } else { 7. },
                false,
                MUTED,
                Center,
                step - 0.55,
            );
        }
        if let Some(budget) = limit.filter(|v| *v > 0) {
            self.dash(x, y + h * (1. - budget as f32 / cap), w);
        }
    }
}

struct CategoryRow<'a> {
    cat: &'a Category,
    value: Money,
    color: u32,
}
struct Report<'a> {
    b: &'a Book,
    m: Day,
    made: Day,
    rows: Vec<&'a Entry>,
    ranked: Vec<CategoryRow<'a>>,
    total: Money,
}
impl<'a> Report<'a> {
    fn new(b: &'a Book, m: Day, made: Day, custom: bool) -> Self {
        let mut rows: Vec<_> = b.in_month(m).collect();
        rows.reverse();
        rows.sort_by_key(|e| std::cmp::Reverse(e.date));
        let total = total(rows.iter().copied());
        let ranked = b
            .ranks(m)
            .into_iter()
            .enumerate()
            .map(|(i, (cat, _, value))| {
                let color = if !custom && i >= 5 {
                    OTHER
                } else {
                    crate::paint::shade(cat, i, custom)
                };
                CategoryRow { cat, value, color }
            })
            .collect();
        Self {
            b,
            m,
            made,
            rows,
            ranked,
            total,
        }
    }
    fn overview(&self, p: &mut Page) {
        let Self {
            b, m, made, total, ..
        } = *self;
        let budget = b.budget_for(m);
        let left = budget - total;
        let elapsed = elapsed_days(m, made) as Money;
        p.rect(12., 25., 186., 36., 4., 0x5840ca);
        let stats = [
            (crate::i18n::tr("Monthly spending"), total),
            (crate::i18n::tr("Monthly budget"), budget),
            (
                if left < 0 {
                    crate::i18n::tr("Over budget")
                } else {
                    crate::i18n::tr("Remaining")
                },
                left.abs(),
            ),
            (
                crate::i18n::tr("Daily average"),
                (total + elapsed / 2) / elapsed,
            ),
        ];
        for (i, (title, value)) in stats.into_iter().enumerate() {
            let x = 18. + 45. * i as f32;
            if i > 0 {
                p.rect(x - 4., 31., 0.22, 14., 0., 0x8975e3);
            }
            p.text(x, 34., title, 9., false, 0xe6e1ff, Left, 38.);
            p.text(
                x,
                43.,
                &price(b, value),
                if i == 0 { 19. } else { 15. },
                true,
                WHITE,
                Left,
                38.,
            );
        }
        if budget > 0 {
            let pct = 100. * total as f64 / budget as f64;
            p.rect(18., 51.3, 116., 2.4, 1.2, 0x9685ef);
            p.rect(
                18.,
                51.3,
                116. * (pct / 100.).min(1.) as f32,
                2.4,
                1.2,
                if pct > 100. { 0xffa89d } else { 0xffdb98 },
            );
            p.text(
                192.,
                53.7,
                &crate::i18n::phrase(
                    "{}% of budget used",
                    &[&crate::i18n::decimal(format!("{pct:.1}"))],
                ),
                9.,
                true,
                WHITE,
                Right,
                54.,
            );
        } else {
            p.text(
                18.,
                54.,
                crate::i18n::tr("Monthly budget is zero"),
                9.,
                false,
                WHITE,
                Left,
                157.,
            );
        }
        let daily = b.trend(m, 1);
        let most = *daily.iter().max().unwrap_or(&0);
        let peak = if most == 0 {
            crate::i18n::tr("No expenses this month").to_owned()
        } else {
            let i = daily.iter().position(|v| *v == most).unwrap();
            crate::i18n::phrase(
                "Peak of {} on {}",
                &[
                    &price(b, most),
                    &m.with_day0(i as u32).unwrap().format("%d/%m/%Y"),
                ],
            )
        };
        p.text(
            12.,
            73.,
            crate::i18n::tr("Daily spending"),
            12.,
            true,
            INK,
            Left,
            90.,
        );
        p.text(198., 73., &peak, 8.5, false, MUTED, Right, 92.);
        p.bars(&daily, m, None);
        p.rect(12., 125., 186., 0.22, 0., RULE);
        p.text(
            12.,
            135.,
            crate::i18n::tr("Last 12 months"),
            11.,
            true,
            INK,
            Left,
            90.,
        );
        p.text(
            12.,
            141.,
            &format!(
                "{} – {}",
                crate::i18n::date(shift(m, -11), "%b %Y"),
                crate::i18n::date(m, "%b %Y")
            ),
            8.,
            false,
            MUTED,
            Left,
            58.,
        );
        p.dash(73., 140., 7.);
        p.text(
            82.,
            141.,
            &crate::i18n::phrase("Budget in {}", &[&b.unit()]),
            8.,
            false,
            MUTED,
            Left,
            25.,
        );
        p.bars(&b.trend(m, 2), m, Some(budget));
        p.rect(109., 131., 0.22, 52., 0., RULE);
        p.text(
            115.,
            135.,
            crate::i18n::tr("Monthly breakdown"),
            11.,
            true,
            INK,
            Left,
            83.,
        );
        let mut parts: Vec<_> = self
            .ranked
            .iter()
            .take(5)
            .map(|r| (r.cat.display().to_owned(), r.value, r.color))
            .collect();
        if self.ranked.len() > 5 {
            parts.push((
                crate::i18n::phrase("Others ({})", &[&(self.ranked.len() - 5)]),
                self.ranked[5..].iter().map(|r| r.value).sum(),
                OTHER,
            ));
        }
        p.ring(132., 161., 11.65, 16.35, 0., TAU, RULE);
        let mut angle = -FRAC_PI_2;
        for (i, (label, value, color)) in parts.iter().enumerate() {
            let arc = TAU * (*value as f32) / total as f32;
            let gap = if parts.len() > 1 {
                (arc / 5.).min(0.04)
            } else {
                0.
            };
            p.ring(
                132.,
                161.,
                11.65,
                16.35,
                angle + gap / 2.,
                arc - gap,
                *color,
            );
            angle += arc;
            let y = 146.8 + i as f32 * 6.2;
            p.dot(154., y - 1., 1.15, *color);
            p.text(157., y, label, 8., false, INK, Left, 28.);
            p.text(198., y, &share(*value, total), 8., true, INK, Right, 12.);
        }
        p.text(
            132.,
            161.5,
            &self.rows.len().to_string(),
            14.,
            true,
            INK,
            Center,
            19.,
        );
        p.text(
            132.,
            165.8,
            if self.rows.len() == 1 {
                crate::i18n::tr("expense")
            } else {
                crate::i18n::tr("expenses")
            },
            7.,
            false,
            MUTED,
            Center,
            21.,
        );
        if parts.is_empty() {
            p.text(
                154.,
                162.,
                crate::i18n::tr("No expenses"),
                8.,
                false,
                MUTED,
                Left,
                42.,
            )
        }
        p.rect(12., 189., 186., 0.22, 0., RULE);
        self.categories(p, 0, 20, 198.);
    }
    fn categories(&self, p: &mut Page, start: usize, limit: usize, y: f32) {
        p.text(
            12.,
            y,
            crate::i18n::tr("Spending by category"),
            12.,
            true,
            INK,
            Left,
            110.,
        );
        let label = if start == 0 {
            count(self.rows.len())
        } else {
            crate::i18n::tr("Categories continued").into()
        };
        p.text(198., y, &label, 9., false, MUTED, Right, 70.);
        let rows = &self.ranked[start..(start + limit).min(self.ranked.len())];
        if rows.is_empty() {
            p.text(
                12.,
                y + 10.,
                crate::i18n::tr("No categories used this month."),
                9.,
                false,
                MUTED,
                Left,
                160.,
            );
            return;
        }
        let size = rows.len().div_ceil(2);
        for (n, row) in rows.iter().enumerate() {
            let x = if n < size { 12. } else { 108. };
            let j = n % size;
            let py = y + 16. + j as f32 * 6.45;
            if j == 0 {
                p.rect(x, y + 4., 90., 7., 1., SOFT);
                p.text(
                    x + 2.,
                    y + 8.6,
                    crate::i18n::tr("Category"),
                    8.,
                    true,
                    VIOLET,
                    Left,
                    46.,
                );
                p.text(
                    x + 70.,
                    y + 8.6,
                    crate::i18n::tr("Amount"),
                    8.,
                    true,
                    VIOLET,
                    Right,
                    20.,
                );
                p.text(
                    x + 88.,
                    y + 8.6,
                    crate::i18n::tr("Share"),
                    8.,
                    true,
                    VIOLET,
                    Right,
                    16.,
                );
            }
            if j % 2 == 1 {
                p.rect(x, py - 4.1, 90., 6.45, 0., PAPER);
            }
            p.dot(x + 3., py - 1., 1.05, row.color);
            p.text(x + 6., py, row.cat.display(), 8.3, false, INK, Left, 42.);
            p.text(
                x + 70.,
                py,
                &price(self.b, row.value),
                8.3,
                true,
                INK,
                Right,
                20.,
            );
            p.text(
                x + 88.,
                py,
                &share(row.value, self.total),
                8.3,
                false,
                MUTED,
                Right,
                16.,
            );
        }
    }
    fn journal(&self, fonts: &Fonts) -> Vec<Vec<LogRow>> {
        let categories: HashMap<_, _> = self.ranked.iter().map(|r| (&r.cat.id, r)).collect();
        let mut pages: Vec<Vec<LogRow>> = Vec::new();
        let mut height = 0;
        for e in &self.rows {
            let cat = categories[&e.cat];
            let names = fonts.wrap(cat.cat.display(), 42.);
            let notes = fonts.wrap(if e.note().is_empty() { "–" } else { e.note() }, 53.);
            // Extra-long descriptions continue on the next page, charging the amount once.
            for first in (0..names.len().max(notes.len()).max(1)).step_by(55) {
                let slice = |lines: &[String]| {
                    lines[first.min(lines.len())..(first + 55).min(lines.len())].to_vec()
                };
                let row = LogRow {
                    date: e.date,
                    added: e.added(),
                    names: slice(&names),
                    notes: slice(&notes),
                    color: cat.color,
                    amount: (first == 0).then(|| e.value()),
                };
                if pages.is_empty() || height + row.height() > 226 {
                    pages.push(vec![]);
                    height = 0;
                }
                height += row.height();
                pages.last_mut().unwrap().push(row);
            }
        }
        for i in (1..pages.len()).rev() {
            let (prior, tail) = pages.split_at_mut(i);
            let (prior, tail) = (&mut prior[i - 1], &mut tail[0]);
            while prior.len() > 1 {
                let next =
                    tail.iter().map(LogRow::height).sum::<usize>() + prior.last().unwrap().height();
                if next > 226 || next >= prior.iter().map(LogRow::height).sum::<usize>() {
                    break;
                }
                tail.insert(0, prior.pop().unwrap());
            }
        }
        pages
    }
    fn log(&self, p: &mut Page, rows: &[LogRow]) {
        p.text(
            12.,
            32.,
            crate::i18n::tr("Expense log"),
            14.,
            true,
            INK,
            Left,
            85.,
        );
        p.text(
            198.,
            32.,
            &format!(
                "{}   /   {}",
                count(self.rows.len()),
                price(self.b, self.total)
            ),
            10.,
            true,
            VIOLET,
            Right,
            91.,
        );
        p.rect(12., 37., 186., 9., 1.7, SOFT);
        for (x, name) in [
            (15., crate::i18n::tr("Date")),
            (40., crate::i18n::tr("Added at")),
            (69., crate::i18n::tr("Category")),
            (119., crate::i18n::tr("Description")),
        ] {
            p.text(x, 43., name, 8.5, true, VIOLET, Left, 29.);
        }
        p.text(
            195.,
            43.,
            crate::i18n::tr("Amount"),
            8.5,
            true,
            VIOLET,
            Right,
            20.,
        );
        let mut y = 47.;
        for (i, r) in rows.iter().enumerate() {
            let h = r.height() as f32;
            if i % 2 == 1 {
                p.rect(12., y, 186., h, 0., PAPER);
            }
            let baseline = y + 5.8;
            p.text(
                15.,
                baseline,
                &r.date.format("%d/%m/%Y").to_string(),
                8.7,
                false,
                MUTED,
                Left,
                28.,
            );
            if let Some(added) = r.added {
                p.text(
                    40.,
                    baseline,
                    &added.format("%H:%M:%S").to_string(),
                    8.7,
                    false,
                    MUTED,
                    Left,
                    26.,
                );
                if added.date_naive() != r.date {
                    p.text(
                        40.,
                        baseline + 4.,
                        &added.format("%d/%m/%Y").to_string(),
                        7.6,
                        false,
                        MUTED,
                        Left,
                        26.,
                    );
                }
            }
            p.dot(69., y + 4.7, 1.05, r.color);
            for (j, t) in r.names.iter().enumerate() {
                p.text(72., baseline + 4. * j as f32, t, 9., false, INK, Left, 44.);
            }
            for (j, t) in r.notes.iter().enumerate() {
                p.text(
                    119.,
                    baseline + 4. * j as f32,
                    t,
                    9.,
                    false,
                    MUTED,
                    Left,
                    53.,
                );
            }
            if let Some(n) = r.amount {
                p.text(195., baseline, &price(self.b, n), 9., true, INK, Right, 20.);
            }
            y += h;
        }
        p.rect(12., y + 0.5, 186., 0.22, 0., RULE);
        p.text(
            15.,
            y + 6.9,
            crate::i18n::tr("Page total"),
            9.,
            true,
            MUTED,
            Left,
            90.,
        );
        p.text(
            195.,
            y + 6.9,
            &price(self.b, rows.iter().filter_map(|r| r.amount).sum()),
            10.,
            true,
            VIOLET,
            Right,
            74.,
        );
    }
}
struct LogRow {
    date: Day,
    added: Option<AddedAt>,
    names: Vec<String>,
    notes: Vec<String>,
    amount: Option<Money>,
    color: u32,
}
impl LogRow {
    fn height(&self) -> usize {
        let extra_date = self.added.is_some_and(|t| t.date_naive() != self.date);
        9 + 4 * self
            .names
            .len()
            .max(self.notes.len())
            .max(if extra_date { 2 } else { 1 })
            .saturating_sub(1)
    }
}
pub fn pdf(b: &Book, m: Day, made: Day, palette: bool) -> Result<Vec<u8>> {
    let fonts = Fonts {
        normal: Face::new(include_bytes!("../DM-Sans.ttf")).ok_or("Missing report font.")?,
        bold: Face::new(include_bytes!("../assets/type/dm700.ttf")).ok_or("Missing bold font.")?,
        arabic: Face::new(include_bytes!("../NotoSansArabic-Regular.ttf")),
    };
    let report = Report::new(b, month(m), made, palette);
    let period = crate::i18n::date(m, "%B %Y");
    let journal = report.journal(&fonts);
    let extra = report.ranked.len().saturating_sub(20).div_ceil(72);
    let pages = 1 + extra + journal.len();
    let mut doc = Document::new();
    doc.set_metadata(
        Metadata::new()
            .title(format!("My Expenses – {period}"))
            .description(crate::i18n::phrase("Monthly report in {}", &[&b.unit()])),
    );
    for i in 0..pages {
        let mut page = doc.start_page_with(PageSettings::from_wh(210. * MM, 297. * MM).unwrap());
        {
            let mut p = Page {
                surface: page.surface(),
                fonts: &fonts,
            };
            p.header(&period, made, i + 1, pages);
            if i == 0 {
                report.overview(&mut p)
            } else if i <= extra {
                report.categories(&mut p, 20 + 72 * (i - 1), 72, 32.);
            } else {
                report.log(&mut p, &journal[i - extra - 1]);
            }
        }
        page.finish();
    }
    doc.finish()
        .map_err(|_| crate::i18n::tr("Could not generate PDF report.").into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn report_edges() {
        let mut b = Book::default();
        let m: Day = "2026-12-01".parse().unwrap();
        assert_eq!(price(&b, 123456789), "1,234,567.89 DH");
        assert_eq!(share(1, 4000), "< 0.1%");
        b.budget = 0.;
        assert!(pdf(&b, m, m, false).unwrap().starts_with(b"%PDF-"));
        b.entries.push(Entry {
            details: Default::default(),
            id: "a".into(),
            added_at: Some("2026-12-12T19:05:07+01:00".parse().unwrap()),
            legacy_added_at: None,
            date: m,
            cat: b.first(),
            amt: 2.5,
            note: Some("Test description ".repeat(400)),
        });
        let report = Report::new(&b, m, m, false);
        let fonts = Fonts {
            normal: Face::new(include_bytes!("../DM-Sans.ttf")).unwrap(),
            bold: Face::new(include_bytes!("../assets/type/dm700.ttf")).unwrap(),
            arabic: None,
        };
        let log = report.journal(&fonts);
        assert!(log.len() > 1);
        assert_eq!(
            log.iter().flatten().filter_map(|r| r.amount).sum::<Money>(),
            250
        );
        assert!(log
            .iter()
            .all(|page| page.iter().map(LogRow::height).sum::<usize>() <= 226));
        assert!(pdf(&b, m, m, true).unwrap().starts_with(b"%PDF-"));
    }
}
