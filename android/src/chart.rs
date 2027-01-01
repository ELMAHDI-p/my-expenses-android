//! The curve, the bars and touch hit testing all use the same plot coordinates.
use crate::{
    app::App,
    art,
    model::*,
    motion::Motion,
    platform::{Env, Obj},
    view::*,
    Result,
};
use chrono::Datelike;
use std::fmt::Write;

impl crate::paint::Pen<'_, '_> {
    pub(crate) fn area(&self, path: &str, accent: u32) -> Result {
        let mode = self
            .e
            .constant(
                "android/graphics/Shader$TileMode",
                "CLAMP",
                "Landroid/graphics/Shader$TileMode;",
            )?
            .l()?;
        let fill = self.e.make(
            "android/graphics/LinearGradient",
            "(FFFFIILandroid/graphics/Shader$TileMode;)V",
            &[
                0f32.into(),
                TOP.into(),
                0f32.into(),
                BASE.into(),
                ((0x60000000 | accent) as i32).into(),
                ((0x08000000 | accent) as i32).into(),
                (&mode).into(),
            ],
        )?;
        self.e.v(
            &self.brush,
            "setShader",
            "(Landroid/graphics/Shader;)Landroid/graphics/Shader;",
            &[(&fill).into()],
        )?;
        self.path(path, accent)
    }
}
const WIDTH: i32 = 900;
const HEIGHT: i32 = 365;
pub const GRAPH: i32 = 120;
const CURSOR: i32 = 121;
pub const READOUT: i32 = 122;
const TOOLTIP: i32 = 123;
const LEGEND: i32 = 124;

const TOP: f32 = 28.;
const BASE: f32 = 303.;
const LEFT: f32 = 108.;
const RIGHT: f32 = 874.;
pub fn budget_red(dark: bool) -> u32 {
    if dark {
        0xff6676
    } else {
        0xd61c3c
    }
}

// Four evenly spaced intervals with room for the limit even in a quiet month.
pub(crate) fn axis_top(peak: Money) -> f32 {
    let step = peak.max(4) as f32 / 400.;
    let mag = 10f32.powf(step.log10().floor());
    let n = [1., 1.5, 2., 2.5, 3., 4., 5., 6., 8., 10.]
        .into_iter()
        .find(|n| n * mag >= step)
        .unwrap_or(10.);
    (n * mag * 400.).round().max(peak as f32)
}
fn tick(cents: f32) -> String {
    if crate::device::masked() {
        return "•".into();
    }
    let mut n = cents / 100.;
    for suffix in ["", "k", "M", "B", "T", "Q"] {
        if n < 1000. {
            let s = format!("{n:.2}");
            return format!("{}{suffix}", s.trim_end_matches('0').trim_end_matches('.'));
        }
        n /= 1000.;
    }
    format!("{:.0e}", cents / 100.)
}
#[derive(Clone, Copy, PartialEq)]
enum Layer {
    Grid,
    Data,
    Limit,
    Cursor,
}

pub struct Plot {
    period: Day,
    mode: usize,
    vals: Vec<Money>,
    end: usize,
    limit: Money,
    max: f32,
    labels: Vec<String>,
    drag: Option<Drag>,
}
struct Drag {
    x: f32,
    y: f32,
    original: Option<usize>,
    locked: bool,
    slop: f32,
}

impl Plot {
    pub fn new(s: &App) -> Self {
        let vals = s.book.trend(s.period, s.trend);
        let limit = if s.trend == 1 {
            0
        } else {
            s.book.budget_for(s.period)
        };
        let max = axis_top(limit.max(vals.iter().copied().max().unwrap_or_default()));
        let labels = vals
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let date = if s.trend == 2 {
                    crate::i18n::date(shift(s.period, i as i32 - 11), "%b %Y")
                } else {
                    crate::i18n::date(s.period.with_day(i as u32 + 1).unwrap(), "%d %b")
                };
                format!("{date}  ·  {}", s.book.money(v))
            })
            .collect();
        Self {
            period: s.period,
            mode: s.trend,
            vals,
            limit,
            max,
            labels,
            end: s.trend_limit(),
            drag: None,
        }
    }
    fn index(&self, point: Option<usize>) -> usize {
        let last = self.end.saturating_sub(1);
        point.unwrap_or(last).min(last)
    }
    fn step(&self) -> f32 {
        (RIGHT - LEFT) / (self.vals.len() - usize::from(self.mode == 0)) as f32
    }
    fn x(&self, i: usize) -> f32 {
        LEFT + self.step() * (i as f32 + if self.mode == 0 { 0. } else { 0.5 })
    }
    fn y(&self, val: Money) -> f32 {
        BASE - (BASE - TOP) * val as f32 / self.max
    }
    fn closest(&self, px: f32, width: f32) -> usize {
        let pos = (px / width.max(1.) * WIDTH as f32 - LEFT) / self.step();
        self.index(Some(if self.mode == 0 {
            pos.round()
        } else {
            pos.floor()
        } as usize))
    }
    fn label(&self, idx: usize) -> &str {
        if self.end == 0 {
            crate::i18n::tr("No expenses yet")
        } else {
            &self.labels[idx]
        }
    }
    fn image<'l>(&self, ui: &Ui<'_, 'l>, layer: Layer, idx: usize) -> Result<Obj<'l>> {
        let e = ui.e;
        let bmp = art::bitmap(e, WIDTH, HEIGHT)?;
        let pen = art::pen(e, &bmp)?;
        let (vals, step, limit, max) = (&self.vals, self.step(), self.limit, self.max);
        let x = |i| self.x(i);
        let y = |v| self.y(v);
        match layer {
            Layer::Grid => {
                for i in 0..=4 {
                    let t = i as f32 / 4.;
                    let row = BASE - (BASE - TOP) * t;
                    let label = tick(max * t);
                    let size = (148. / label.len() as f32).min(27.);
                    pen.text(
                        LEFT - 16. - label.len() as f32 * size * 0.55,
                        row + 9.,
                        &label,
                        size,
                        ui.dim,
                    )?;
                    if limit == 0 || (row - y(limit)).abs() > 5. {
                        pen.line(LEFT, row, RIGHT, row, 2., ui.line)?;
                    }
                }
                for i in 0..vals.len() {
                    if self.mode == 2 {
                        let name = crate::i18n::date(shift(self.period, i as i32 - 11), "%b");
                        let sz = if name.chars().count() > 4 { 19. } else { 24. };
                        pen.text(
                            x(i) - sz * 0.27 * name.chars().count() as f32,
                            348.,
                            &name,
                            sz,
                            ui.dim,
                        )?;
                    } else if i == vals.len() - 1 || (i % 5 == 0 && i + 2 < vals.len()) {
                        let name = (i + 1).to_string();
                        pen.text(x(i) - 7. * name.len() as f32, 348., &name, 27., ui.dim)?;
                    }
                }
            }
            Layer::Data if self.mode == 0 => {
                let end = self.end;
                if end > 0 && vals[end - 1] > 0 {
                    let mut path = format!("M{LEFT} {}", y(vals[0]));
                    for i in 1..end {
                        let mid = (x(i - 1) + x(i)) / 2.;
                        write!(
                            path,
                            " C{mid} {} {mid} {} {} {}",
                            y(vals[i - 1]),
                            y(vals[i]),
                            x(i),
                            y(vals[i])
                        )?;
                    }
                    let fill = crate::art::pen(e, &bmp)?;
                    fill.area(&format!("{path} V{BASE} H{LEFT} Z"), ui.accent)?;
                    let curve = crate::art::pen(e, &bmp)?;
                    curve.stroke()?;
                    e.v(&curve.brush, "setStrokeWidth", "(F)V", &[7f32.into()])?;
                    curve.path(&path, ui.accent)?;
                }
            }
            Layer::Data => {
                for (i, &v) in vals.iter().enumerate() {
                    if v <= 0 {
                        continue;
                    }
                    let h = (BASE - y(v)).max(3.);
                    pen.rect(x(i) - step * 0.34, BASE - h, step * 0.68, h, 5., ui.accent)?;
                }
            }
            Layer::Cursor => self.marker(e, &bmp, idx)?,
            Layer::Limit => {
                let mut start = LEFT;
                while start < RIGHT {
                    pen.line(
                        start,
                        y(limit),
                        (start + 18.).min(RIGHT),
                        y(limit),
                        5.,
                        budget_red(ui.dark),
                    )?;
                    start += 30.;
                }
            }
        }
        Ok(bmp)
    }
}
#[test]
fn chart_scale() {
    assert_eq!(axis_top(73400), 80000.);
    assert_eq!(axis_top(60000), 60000.);
    for i in [0, 1, 2, 987, 123456789] {
        assert!(axis_top(i) > 0. && axis_top(i) >= i as f32);
    }
    assert_eq!(tick(50000.), "500");
    assert_eq!(tick(150000.), "1.5k");
}

impl Plot {
    // Keep the grid and curve untouched while dragging. Only the transparent
    // cursor bitmap is repainted, and only when crossing into another bucket.
    fn marker(&self, e: &Env, bmp: &Obj, idx: usize) -> Result {
        if self.end == 0 {
            return Ok(());
        }
        let pen = art::pen(e, bmp)?;
        let x = self.x(idx);
        let y = self.y(self.vals[idx]);
        let teal = 0x12ad94;
        let bar = self.mode != 0 && self.vals[idx] > 0;
        if bar {
            let w = self.step() * 0.68;
            let h = (BASE - y).max(3.);
            pen.rect(x - w / 2., BASE - h, w, h, 5., teal)?;
        }
        let bottom = if bar { y } else { BASE };
        let mut top = TOP;
        while top < bottom {
            pen.line(x, top, x, (top + 8.).min(bottom), 3., teal)?;
            top += 15.;
        }
        if !bar {
            pen.dot(x, y, 18., 0x302761)?;
            pen.dot(x, y, 15., WHITE)?;
            pen.dot(x, y, 10., teal)?;
        }
        Ok(())
    }
    fn select(&self, e: &Env, a: &Obj, point: &mut Option<usize>, next: Option<usize>) -> Result {
        let idx = self.index(next);
        if idx != self.index(*point) {
            let cursor = find(e, a, CURSOR)?;
            let drawable = e.obj(
                &cursor,
                "getDrawable",
                "()Landroid/graphics/drawable/Drawable;",
                &[],
            )?;
            let bitmap = e.obj(&drawable, "getBitmap", "()Landroid/graphics/Bitmap;", &[])?;
            e.v(&bitmap, "eraseColor", "(I)V", &[0.into()])?;
            self.marker(e, &bitmap, idx)?;
            e.v(&cursor, "invalidate", "()V", &[])?;
            for id in [READOUT, TOOLTIP] {
                set_text(e, &find(e, a, id)?, self.label(idx))?;
            }
        }
        *point = next;
        Ok(())
    }
    pub fn step_by(&self, e: &Env, a: &Obj, point: &mut Option<usize>, delta: i32) -> Result {
        let next = self.index(*point).saturating_add_signed(delta as isize);
        self.select(e, a, point, Some(self.index(Some(next))))
    }
    fn tooltip(e: &Env, a: &Obj, on: bool) -> Result {
        for (id, show) in [(TOOLTIP, on), (LEGEND, !on)] {
            e.v(
                &find(e, a, id)?,
                "setVisibility",
                "(I)V",
                &[if show { 0 } else { 4 }.into()],
            )?;
        }
        Ok(())
    }
    pub fn touch(
        &mut self,
        e: &Env,
        a: &Obj,
        v: &Obj,
        ev: &Obj,
        point: &mut Option<usize>,
    ) -> Result {
        if self.end == 0 {
            return Ok(());
        }
        let action = e.call(ev, "getActionMasked", "()I", &[])?.i()?;
        let parent = e.obj(v, "getParent", "()Landroid/view/ViewParent;", &[])?;
        let lock = |on: bool| {
            e.v(
                &parent,
                "requestDisallowInterceptTouchEvent",
                "(Z)V",
                &[on.into()],
            )
        };
        if action == 3 {
            if let Some(drag) = self.drag.take() {
                lock(false)?;
                Self::tooltip(e, a, false)?;
                self.select(e, a, point, drag.original)?;
            }
            return Ok(());
        }
        if !matches!(action, 0..=2) {
            return Ok(());
        }
        let x = e.call(ev, "getX", "()F", &[])?.f()?;
        let y = e.call(ev, "getY", "()F", &[])?.f()?;
        let width = e.call(v, "getWidth", "()I", &[])?.i()? as f32;
        if action == 0 {
            let cfg = e.static_obj(
                "android/view/ViewConfiguration",
                "get",
                "(Landroid/content/Context;)Landroid/view/ViewConfiguration;",
                &[a.into()],
            )?;
            let slop = e.call(&cfg, "getScaledTouchSlop", "()I", &[])?.i()? as f32;
            self.drag = Some(Drag {
                x,
                y,
                original: *point,
                locked: false,
                slop,
            });
            Self::tooltip(e, a, true)?;
        }
        let Some(drag) = self.drag.as_mut() else {
            return Ok(());
        };
        // A vertical swipe should still scroll the dashboard. Android sends
        // CANCEL if its ScrollView takes over before a horizontal scrub.
        if action == 2 && !drag.locked {
            let dx = (x - drag.x).abs();
            let dy = (y - drag.y).abs();
            if dx > drag.slop && dx > dy {
                lock(true)?;
                drag.locked = true;
            }
        }
        let idx = self.closest(x, width);
        self.select(e, a, point, Some(idx))?;
        if action == 1 {
            self.drag = None;
            lock(false)?;
            Self::tooltip(e, a, false)?;
        }
        Ok(())
    }
}

impl Ui<'_, '_> {
    pub fn chart_controls(&self, p: &Obj, s: &App) -> Result {
        let head = self.widget("android/widget/FrameLayout")?;
        self.place(p, &head, FILL, WRAP, 0)?;
        let legend = self.linear(false)?;
        self.int(&legend, "setGravity", 16)?;
        self.int(&legend, "setId", LEGEND)?;
        self.layer(&head, &legend, WRAP)?;
        if s.trend != 1 && s.book.budget_for(s.period) > 0 {
            self.label(&legend, "– – –", 15, budget_red(self.dark), true, WRAP)?;
            self.label(
                &legend,
                &crate::i18n::phrase("Limit  {}", &[&s.book.money(s.book.budget_for(s.period))]),
                13,
                self.dim,
                true,
                FLEX,
            )?;
        } else {
            self.label(
                &legend,
                [
                    crate::i18n::tr("Running total"),
                    crate::i18n::tr("Daily spending"),
                    crate::i18n::tr("Monthly spending"),
                ][s.trend],
                13,
                self.dim,
                true,
                FLEX,
            )?;
        }
        self.label(
            &legend,
            crate::i18n::tr("↔  Slide"),
            13,
            self.accent,
            true,
            WRAP,
        )?;
        let tip = self.widget("android/widget/TextView")?;
        self.int(&tip, "setId", TOOLTIP)?;
        self.style(&tip, 14, WHITE, true)?;
        self.int(&tip, "setGravity", 17)?;
        self.pad(&tip, 5, 5)?;
        self.shape(&tip, PURPLE, 12, None)?;
        self.int(&tip, "setVisibility", 4)?;
        self.layer(&head, &tip, WRAP)?;
        let graph = self.widget("android/widget/FrameLayout")?;
        self.int(&graph, "setId", GRAPH)?;
        self.e.v(
            &graph,
            "setOnTouchListener",
            "(Landroid/view/View$OnTouchListener;)V",
            &[self.a.into()],
        )?;
        self.e.v(
            &graph,
            "setContentDescription",
            "(Ljava/lang/CharSequence;)V",
            &[(&self.e.js(crate::i18n::tr(
                "Spending trend. Slide to explore or use the arrows below.",
            ))?)
                .into()],
        )?;
        self.place(p, &graph, FILL, WRAP, 0)?;
        let r = self.row(p)?;
        // This control follows the chart's chronological x-axis in every locale.
        self.int(&r, "setLayoutDirection", 0)?;
        let prev = self.btn(&r, "‹", crate::app::Action::Point(-1), 42, false)?;
        self.desc(&prev, crate::i18n::tr("Previous value"))?;
        let caption = self.label(&r, "", 14, self.ink, true, FLEX)?;
        self.int(&caption, "setGravity", 17)?;
        self.int(&caption, "setId", READOUT)?;
        let next = self.btn(&r, "›", crate::app::Action::Point(1), 42, false)?;
        self.desc(&next, crate::i18n::tr("Next value"))
    }
    pub fn draw_plot(&self, root: &Obj, s: &App) -> Result {
        let plot = s.plot.as_ref().ok_or("No plot")?;
        let idx = plot.index(s.point);
        let frame = find(self.e, root, GRAPH)?;
        self.e.v(&frame, "removeAllViews", "()V", &[])?;
        Plot::tooltip(self.e, root, false)?;
        for id in [TOOLTIP, READOUT] {
            let label = find(self.e, root, id)?;
            set_text(self.e, &label, plot.label(idx))?;
            if id == READOUT {
                self.month_change(&label)?;
            }
        }
        use Layer::*;
        let layers = if plot.mode == 0 {
            [Grid, Data, Limit, Cursor]
        } else {
            [Grid, Data, Cursor, Limit]
        };
        for layer in layers {
            if layer == Limit && plot.limit == 0 {
                continue;
            }
            self.e.frame(|| {
                let image = self.widget("android/widget/ImageView")?;
                if layer == Cursor {
                    self.int(&image, "setId", CURSOR)?;
                }
                let bmp = plot.image(self, layer, idx)?;
                self.e.v(
                    &image,
                    "setImageBitmap",
                    "(Landroid/graphics/Bitmap;)V",
                    &[(&bmp).into()],
                )?;
                self.e
                    .v(&image, "setAdjustViewBounds", "(Z)V", &[true.into()])?;
                self.layer(&frame, &image, WRAP)?;
                if matches!(layer, Data | Cursor) {
                    if self.motion.entry() || self.motion == Motion::Chart {
                        self.grow(&image, true)?;
                    }
                    if matches!(self.motion, Motion::Month(_)) {
                        self.tween(&image, "alpha", &[0.2, 1.], 0, 210)?;
                    }
                }
                Ok(())
            })?;
        }
        Ok(())
    }
}

#[test]
fn hit_testing() {
    for (mode, len, end) in [
        (0, 31, 30),
        (0, 29, 29),
        (1, 28, 28),
        (2, 12, 12),
        (0, 30, 0),
    ] {
        let plot = Plot {
            mode,
            vals: vec![0; len],
            end,
            limit: 0,
            max: 1.,
            period: "2026-12-01".parse().unwrap(),
            labels: vec![],
            drag: None,
        };
        for width in [278., 334., 1080.] {
            for i in 0..end {
                assert_eq!(plot.closest(width * plot.x(i) / WIDTH as f32, width), i);
            }
            assert_eq!(plot.closest(-10., width), 0);
            assert_eq!(plot.closest(width + 10., width), end.saturating_sub(1));
        }
    }
}
