//! Canvas primitives shared by the dashboard and onboarding.
use crate::{
    model::*,
    platform::{Env, Obj},
    view::{argb, Ui},
    Result,
};
pub struct Pen<'a, 'l> {
    pub(crate) e: &'a Env<'l>,
    pub(crate) canvas: Obj<'l>,
    pub(crate) brush: Obj<'l>,
}
impl<'a, 'l> Pen<'a, 'l> {
    pub fn new(e: &'a Env<'l>, canvas: Obj<'l>) -> Result<Self> {
        Ok(Self {
            e,
            canvas,
            brush: e.make("android/graphics/Paint", "(I)V", &[1.into()])?,
        })
    }
    pub(crate) fn ink(&self, c: u32) -> Result {
        self.e.v(&self.brush, "setColor", "(I)V", &[argb(c).into()])
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32) -> Result {
        self.ink(c)?;
        self.e.v(
            &self.canvas,
            "drawRoundRect",
            "(FFFFFFLandroid/graphics/Paint;)V",
            &[
                x.into(),
                y.into(),
                (x + w).into(),
                (y + h).into(),
                r.into(),
                r.into(),
                (&self.brush).into(),
            ],
        )
    }
    pub(crate) fn dot(&self, x: f32, y: f32, r: f32, c: u32) -> Result {
        self.ink(c)?;
        self.e.v(
            &self.canvas,
            "drawCircle",
            "(FFFLandroid/graphics/Paint;)V",
            &[x.into(), y.into(), r.into(), (&self.brush).into()],
        )
    }
    pub(crate) fn line(&self, x: f32, y: f32, x2: f32, y2: f32, w: f32, c: u32) -> Result {
        self.ink(c)?;
        self.e
            .v(&self.brush, "setStrokeWidth", "(F)V", &[w.into()])?;
        self.e.v(
            &self.canvas,
            "drawLine",
            "(FFFFLandroid/graphics/Paint;)V",
            &[
                x.into(),
                y.into(),
                x2.into(),
                y2.into(),
                (&self.brush).into(),
            ],
        )
    }
    pub fn text(&self, x: f32, y: f32, s: &str, sz: f32, c: u32) -> Result {
        self.e.frame(|| {
            self.ink(c)?;
            self.e.v(&self.brush, "setTextSize", "(F)V", &[sz.into()])?;
            self.e.v(
                &self.canvas,
                "drawText",
                "(Ljava/lang/String;FFLandroid/graphics/Paint;)V",
                &[
                    (&self.e.js(s)?).into(),
                    x.into(),
                    y.into(),
                    (&self.brush).into(),
                ],
            )
        })
    }
}

pub fn shade(cat: &Category, i: usize, custom: bool) -> u32 {
    if custom {
        color(&cat.color).unwrap()
    } else {
        [0x8970fb, 0x35bfa5, 0xffac69, 0x62a4f9, 0xef7eaa][i % 5]
    }
}
pub fn distribution<'l>(
    ui: &Ui<'_, 'l>,
    ranks: &[(&Category, usize, Money)],
    palette: bool,
    sum: Money,
) -> Result<Obj<'l>> {
    let e = ui.e;
    let config = e
        .constant(
            "android/graphics/Bitmap$Config",
            "ARGB_8888",
            "Landroid/graphics/Bitmap$Config;",
        )?
        .l()?;
    let bmp = e.static_obj(
        "android/graphics/Bitmap",
        "createBitmap",
        "(IILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;",
        &[900.into(), 408.into(), (&config).into()],
    )?;
    let canvas = e.make(
        "android/graphics/Canvas",
        "(Landroid/graphics/Bitmap;)V",
        &[(&bmp).into()],
    )?;
    let pen = Pen::new(e, canvas)?;
    let mut angle = -90f32;
    let mut ranked: Vec<_> = ranks.iter().enumerate().collect();
    ranked.sort_by_key(|(_, r)| std::cmp::Reverse(r.2));
    for (i, (cat, _, value)) in ranks.iter().enumerate() {
        let sweep = 360. * (*value as f32) / (sum as f32);
        pen.ink(shade(cat, i, palette))?;
        e.v(
            &pen.canvas,
            "drawArc",
            "(FFFFFFZLandroid/graphics/Paint;)V",
            &[
                18f32.into(),
                30f32.into(),
                366f32.into(),
                378f32.into(),
                angle.into(),
                sweep.into(),
                true.into(),
                (&pen.brush).into(),
            ],
        )?;
        angle += sweep;
    }
    pen.dot(192., 204., 119., ui.card)?;
    let top = ranked[0].1;
    let perc = format!("{:.0}%", 100. * top.2 as f32 / sum as f32);
    pen.text(192. - perc.len() as f32 * 15., 214., &perc, 52., ui.ink)?;
    pen.text(164., 259., "Top", 30., ui.dim)?;
    for (k, (i, (cat, _, value))) in ranked.into_iter().take(4).enumerate() {
        let y = 98. + k as f32 * 79.;
        pen.dot(429., y - 11., 12., shade(cat, i, palette))?;
        let mut name = cat.name.chars().take(13).collect::<String>();
        if name.len() < cat.name.len() {
            name.push('\u{2026}')
        }
        pen.text(460., y, &name, 32., ui.ink)?;
        pen.text(
            777.,
            y,
            &format!("{:.0}%", 100. * *value as f32 / sum as f32),
            32.,
            ui.dim,
        )?;
    }
    Ok(bmp)
}
