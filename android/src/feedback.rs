//! Small overlays do not resize the expense form or reset its scroll position.
use crate::{
    app::Action,
    art,
    motion::Motion,
    platform::{Env, Obj},
    view::*,
    Result,
};
pub const NOTICE: i32 = 170;
const CHIP: i32 = 171;
const ARROW: i32 = 172;
const PAPER: &str = "M5 2H14L20 8V22H5Z M14 2V8H20 M8 12H16M8 16H14";
const SHEET: &str = "M5 2H14L20 8V22H5Z M14 2V8H20 M8 12H17M8 16H17M12 12V20";

pub fn clear(e: &Env, a: &Obj) -> Result {
    let old = find(e, a, NOTICE)?;
    if !old.is_null() {
        dismiss(e, &old)?;
    }
    Ok(())
}
impl Ui<'_, '_> {
    pub(crate) fn notice(
        &self,
        title: &str,
        detail: &str,
        amount: Option<&str>,
        pending: bool,
        edit_id: Option<&str>,
    ) -> Result {
        let e = self.e;
        let a = self.a;
        clear(e, a)?;
        let spoken = [title, detail, amount.unwrap_or("")]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        if !self.motion_enabled && !pending {
            return e.toast(a, &spoken);
        }
        let outer = self.linear(true)?;
        self.int(&outer, "setId", NOTICE)?;
        e.v(&outer, "setFitsSystemWindows", "(Z)V", &[true.into()])?;
        self.space(&outer, 61)?;
        let card = self.linear(true)?;
        let surface = if self.dark { 0x292741 } else { WHITE };
        let edge = if self.dark { 0x585274 } else { 0xded9f6 };
        self.shape(&card, surface, 20, Some(edge))?;
        self.pad(&card, 14, 10)?;
        e.v(
            &card,
            "setElevation",
            "(F)V",
            &[(self.px(10) as f32).into()],
        )?;
        self.place(&outer, &card, (self.width - 32).clamp(220, 420), WRAP, 0)?;
        let row = self.row(&card)?;
        let mint = if self.dark { 0x84f3ce } else { 0x087657 };
        let chip = if self.dark { 0x16473f } else { 0xd5f8e9 };
        if pending {
            let spinner = self.widget("android/widget/ProgressBar")?;
            self.place(&row, &spinner, 32, 32, 0)?;
        } else {
            let check = self.label(&row, "", 0, mint, true, 38)?;
            self.int(&check, "setGravity", 17)?;
            self.shape(&check, chip, 19, None)?;
            self.pad(&check, 0, 8)?;
            self.icon(&check, art::CHECK, mint, 22, true)?;
            self.int(&check, "setCompoundDrawablePadding", 0)?;
            self.pop(&check)?;
            self.tween(&check, "rotation", &[-22., 6., 0.], 15, 420)?;
        }
        let copy = self.col(&row, FLEX)?;
        self.pad(&copy, 9, 0)?;
        let heading = self.label(&copy, title, 15, self.ink, true, FILL)?;
        self.pad(&heading, 1, 0)?;
        let sub = self.label(&copy, detail, 13, self.dim, false, FILL)?;
        self.pad(&sub, 1, 1)?;
        self.rise(&sub, 6, 50, 300)?;
        if let Some(value) = amount {
            let price = if self.width < 380 || value.chars().count() > 10 {
                self.label(&copy, value, 16, mint, true, FILL)?
            } else {
                self.label(&row, value, 17, mint, true, WRAP)?
            };
            for prop in ["scaleX", "scaleY"] {
                self.tween(&price, prop, &[0.84, 1.055, 1.], 80, 340)?;
            }
        }
        if let Some(id) = edit_id {
            let pen = self.edit_button(&row, id, crate::i18n::tr("Edit expense"))?;
            self.tween(&pen, "rotation", &[-12., 5., 0.], 150, 330)?;
        }
        if !pending {
            self.space(&card, 6)?;
            let bar = self.widget("android/view/View")?;
            self.shape(&bar, mint, 2, None)?;
            self.place(&card, &bar, FILL, 2, 0)?;
            e.v(&bar, "setPivotX", "(F)V", &[0f32.into()])?;
            self.tween(&bar, "scaleX", &[1., 0.], 220, 2250)?;
        }
        self.desc(&card, &spoken)?;
        self.int(&card, "setAccessibilityLiveRegion", 1)?;
        self.layer(&find(e, a, 0x01020002)?, &outer, WRAP)?;
        self.tween(
            &card,
            "translationY",
            &[-(self.px(58) as f32), self.px(4) as f32, 0.],
            0,
            380,
        )?;
        self.tween(&card, "alpha", &[0., 1.], 0, 170)?;
        if !pending {
            self.tween(
                &outer,
                "translationY",
                &[0., -(self.px(22) as f32)],
                2410,
                240,
            )?;
            self.animate_property(&outer, "alpha", &[1., 0.], 2410, 240, true)?;
        }
        Ok(())
    }
    pub(crate) fn quick_amount(&self, button: &Obj, amount: &Obj, n: i128) -> Result {
        if !self.motion_enabled {
            return Ok(());
        }
        self.pop(button)?;
        self.tween(amount, "scaleX", &[0.97, 1.018, 1.], 0, 250)?;
        self.tween(amount, "scaleY", &[0.92, 1.046, 1.], 0, 250)?;
        let host = find(self.e, self.a, 0x01020002)?;
        let bounds = |v: &Obj| -> Result<(f32, f32)> {
            let rect = self.e.make("android/graphics/Rect", "()V", &[])?;
            self.e.v(
                v,
                "getDrawingRect",
                "(Landroid/graphics/Rect;)V",
                &[(&rect).into()],
            )?;
            self.e.v(
                &host,
                "offsetDescendantRectToMyCoords",
                "(Landroid/view/View;Landroid/graphics/Rect;)V",
                &[v.into(), (&rect).into()],
            )?;
            Ok((
                self.e.call(&rect, "centerX", "()I", &[])?.i()? as f32,
                self.e.call(&rect, "centerY", "()I", &[])?.i()? as f32,
            ))
        };
        let (x, y) = bounds(button)?;
        let (ax, ay) = bounds(amount)?;
        if x <= 0. || y <= 0. {
            return Ok(());
        }
        let chip = self.widget("android/widget/TextView")?;
        self.int(&chip, "setId", CHIP)?;
        self.int(&chip, "setImportantForAccessibility", 2)?;
        self.style(&chip, 14, WHITE, true)?;
        self.int(&chip, "setGravity", 17)?;
        self.int(&chip, "setTextDirection", 3)?;
        self.shape(&chip, PURPLE, 16, None)?;
        set_text(self.e, &chip, &format!("+{n}"))?;
        let (w, h) = (self.px(53), self.px(31));
        self.e
            .v(&chip, "setElevation", "(F)V", &[(self.px(6) as f32).into()])?;
        self.e.v(
            &host,
            "addView",
            "(Landroid/view/View;II)V",
            &[(&chip).into(), w.into(), h.into()],
        )?;
        let left = x - w as f32 / 2.;
        let top = y - h as f32 / 2.;
        // Aim for the open side of the input, keeping the digits readable.
        let to = (ay - self.px(39) as f32).max(top - self.px(98) as f32);
        self.tween(
            &chip,
            "translationX",
            &[
                left,
                ax + self.px(45) as f32 + (x - ax) * 0.42 - w as f32 / 2.,
            ],
            0,
            555,
        )?;
        self.tween(&chip, "translationY", &[top, to], 0, 555)?;
        for k in ["scaleX", "scaleY"] {
            self.tween(&chip, k, &[0.68, 1.08, 1., 0.84], 0, 555)?;
        }
        self.animate_property(&chip, "alpha", &[0.7, 1., 1., 1., 0.], 0, 560, true)
    }
    pub(crate) fn export_buttons(&self, p: &Obj) -> Result {
        let r = self.row(p)?;
        for (i, (kind, name, scope, icon)) in [
            ("pdf", "PDF", crate::i18n::tr("This month"), PAPER),
            ("xlsx", "Excel", crate::i18n::tr("All expenses"), SHEET),
        ]
        .into_iter()
        .enumerate()
        {
            let tile = self.linear(false)?;
            self.shape(&tile, self.card, 16, Some(self.line))?;
            self.pad(&tile, if self.width < 350 { 6 } else { 10 }, 8)?;
            self.int(&tile, "setMinimumHeight", self.px(60))?;
            self.action(&tile, Action::Export(kind))?;
            self.desc(
                &tile,
                &crate::i18n::phrase("Export {}, {}", &[&name, &scope]),
            )?;
            self.place(&r, &tile, FLEX, WRAP, 2)?;
            let (tint, bg) = match (self.dark, i) {
                (true, 0) => (0xffa29f, 0x462e41),
                (false, 0) => (0xc23840, 0xffeeee),
                (true, _) => (0x7be5bf, 0x193e3b),
                (false, _) => (0x0b7752, 0xdef8ed),
            };
            let badge = self.label(&tile, "", 0, tint, true, 32)?;
            self.int(&badge, "setGravity", 17)?;
            self.pad(&badge, 0, 6)?;
            self.shape(&badge, bg, 10, None)?;
            self.icon(&badge, icon, tint, 20, true)?;
            self.int(&badge, "setCompoundDrawablePadding", 0)?;
            let text = self.col(&tile, FLEX)?;
            self.pad(&text, if self.width < 350 { 4 } else { 7 }, 0)?;
            let heading = self.label(&text, name, 15, self.ink, true, FILL)?;
            self.pad(&heading, 0, 0)?;
            let sub = self.label(&text, scope, 12, self.dim, false, FILL)?;
            self.pad(&sub, 0, 0)?;
            let arrow = self.label(&tile, "", 0, self.accent, true, 20)?;
            self.int(&arrow, "setId", ARROW)?;
            self.pad(&arrow, 0, 0)?;
            self.icon(&arrow, crate::updates::DOWNLOAD, self.accent, 18, true)?;
            self.int(&arrow, "setCompoundDrawablePadding", 0)?;
            if matches!(self.motion, Motion::Tab(_) | Motion::Launch) {
                self.reveal(&tile, 35 + i as i64 * 65)?;
                self.tween(
                    &arrow,
                    "translationY",
                    &[-(self.px(6) as f32), self.px(3) as f32, 0.],
                    120 + i as i64 * 65,
                    410,
                )?;
            }
        }
        Ok(())
    }
    pub(crate) fn export_tap(&self, tile: &Obj) -> Result {
        self.pop(tile)?;
        let arrow = find(self.e, tile, ARROW)?;
        if !arrow.is_null() {
            self.tween(
                &arrow,
                "translationY",
                &[0., self.px(8) as f32, -(self.px(3) as f32), 0.],
                0,
                375,
            )?;
        }
        Ok(())
    }
}
