//! HSV picker. All three channels are normalized. Keep the hue even at black or grey.
use crate::{
    art,
    platform::{Env, Obj},
    view::*,
    Result,
};

#[derive(Default, Clone, Copy)]
pub struct Hsv {
    h: f32,
    s: f32,
    v: f32,
}

impl Hsv {
    pub fn from_rgb(rgb: u32) -> Self {
        let [r, g, b] = [16, 8, 0].map(|shift| ((rgb >> shift) & 255u32) as f32 / 255.);
        let v = r.max(g).max(b);
        let d = v - r.min(g).min(b);
        if d == 0. {
            return Self { h: 0., s: 0., v };
        }
        let hue = if r == v {
            (g - b) / d
        } else if g == v {
            2. + (b - r) / d
        } else {
            4. + (r - g) / d
        };
        Self {
            h: hue.rem_euclid(6.) / 6.,
            s: d / v,
            v,
        }
    }
    pub fn rgb(self) -> u32 {
        let channel = |n: f32| {
            let k = (n + 6. * self.h) % 6.;
            (255. * self.v * (1. - self.s * k.min(4. - k).clamp(0., 1.))).round() as u32
        };
        channel(5.) << 16 | channel(3.) << 8 | channel(1.)
    }
    fn draw(self, e: &Env, v: &Obj, rail: bool) -> Result {
        let w = 360;
        let h = if rail { 40 } else { 180 };
        let bmp = art::bitmap(e, w, h)?;
        let mut pixels = Vec::with_capacity((w * h) as usize);
        for row in 0..h {
            let value = 1. - row as f32 / (h - 1) as f32;
            for col in 0..w {
                let x = col as f32 / (w - 1) as f32;
                let sample = if rail {
                    Self { h: x, s: 1., v: 1. }
                } else {
                    Self {
                        h: self.h,
                        s: x,
                        v: value,
                    }
                };
                pixels.push(argb(sample.rgb()));
            }
        }
        e.v(
            &bmp,
            "setPixels",
            "([IIIIIII)V",
            &[
                (&e.ints(&pixels)?).into(),
                0.into(),
                w.into(),
                0.into(),
                0.into(),
                w.into(),
                h.into(),
            ],
        )?;
        let pen = art::pen(e, &bmp)?;
        let (x, y) = if rail {
            (self.h, 0.5)
        } else {
            (self.s, 1. - self.v)
        };
        let x = (x * w as f32).clamp(11., w as f32 - 11.);
        let y = (y * h as f32).clamp(11., h as f32 - 11.);
        pen.dot(x, y, 11., 0x241c38)?;
        pen.dot(x, y, 9.5, WHITE)?;
        pen.dot(
            x,
            y,
            6.5,
            if rail {
                Self {
                    h: self.h,
                    s: 1.,
                    v: 1.,
                }
                .rgb()
            } else {
                self.rgb()
            },
        )?;
        e.v(
            v,
            "setImageBitmap",
            "(Landroid/graphics/Bitmap;)V",
            &[(&bmp).into()],
        )
    }
    pub fn touch(&mut self, e: &Env, a: &Obj, v: &Obj, ev: &Obj, edit: &mut String) -> Result {
        let action = e.call(ev, "getActionMasked", "()I", &[])?.i()?;
        if action != 2 {
            let parent = e.obj(v, "getParent", "()Landroid/view/ViewParent;", &[])?;
            e.v(
                &parent,
                "requestDisallowInterceptTouchEvent",
                "(Z)V",
                &[(!matches!(action, 1 | 3)).into()],
            )?;
        }
        if !matches!(action, 0..=2) {
            return Ok(());
        }
        let coord = |axis, size| -> Result<f32> {
            let px = e.call(ev, axis, "()F", &[])?.f()?;
            let width = e.call(v, size, "()I", &[])?.i()?.max(1);
            Ok((px / width as f32).clamp(0., 1.))
        };
        let x = coord("getX", "getWidth")?;
        if e.call(v, "getId", "()I", &[])?.i()? == HUE {
            self.h = x;
            self.draw(e, v, true)?;
        } else {
            self.s = x;
            self.v = 1. - coord("getY", "getHeight")?;
        }
        self.draw(e, &find(e, a, SPECTRUM)?, false)?;
        let preview = find(e, a, SAMPLE_COLOR)?;
        let bg = e.obj(
            &preview,
            "getBackground",
            "()Landroid/graphics/drawable/Drawable;",
            &[],
        )?;
        e.v(&bg, "setColor", "(I)V", &[argb(self.rgb()).into()])?;
        // Tint the existing symbol bitmap during a drag. The title has light
        // text on dark cards, even when the app overrides the system theme.
        let title = find(e, a, COLOR_TITLE)?;
        let text_color = e.call(&title, "getCurrentTextColor", "()I", &[])?.i()?;
        let tint = crate::symbols::ink(self.rgb(), text_color & 0x800000 != 0);
        let colors = e.static_obj(
            "android/content/res/ColorStateList",
            "valueOf",
            "(I)Landroid/content/res/ColorStateList;",
            &[argb(tint).into()],
        )?;
        e.v(
            &title,
            "setCompoundDrawableTintList",
            "(Landroid/content/res/ColorStateList;)V",
            &[(&colors).into()],
        )?;
        *edit = format!("#{:06X}", self.rgb());
        set_text(e, &find(e, a, EDIT)?, edit)
    }
}
impl Ui<'_, '_> {
    pub fn color_picker(&self, parent: &Obj, color: Hsv) -> Result {
        for (id, name, height) in [
            (SPECTRUM, crate::i18n::tr("Saturation and brightness"), 170),
            (HUE, crate::i18n::tr("Hue"), 42),
        ] {
            self.space(parent, 6)?;
            let v = self.widget("android/widget/ImageView")?;
            self.int(&v, "setId", id)?;
            self.shape(&v, self.bg, 12, None)?;
            self.e.v(&v, "setClipToOutline", "(Z)V", &[true.into()])?;
            self.e.v(
                &v,
                "setContentDescription",
                "(Ljava/lang/CharSequence;)V",
                &[(&self.e.js(name)?).into()],
            )?;
            let scale = self
                .e
                .constant(
                    "android/widget/ImageView$ScaleType",
                    "FIT_XY",
                    "Landroid/widget/ImageView$ScaleType;",
                )?
                .l()?;
            self.e.v(
                &v,
                "setScaleType",
                "(Landroid/widget/ImageView$ScaleType;)V",
                &[(&scale).into()],
            )?;
            self.e.v(
                &v,
                "setOnTouchListener",
                "(Landroid/view/View$OnTouchListener;)V",
                &[self.a.into()],
            )?;
            color.draw(self.e, &v, id == HUE)?;
            self.place(parent, &v, FILL, height, 2)?;
        }
        self.space(parent, 6)
    }
}

#[test]
fn hsv_roundtrip() {
    for rgb in (0..=0xffffff).step_by(997).chain([
        0, 0xffffff, 0xff0000, 0x00ff00, 0x0000ff, 0x6baa75, 0x777777,
    ]) {
        assert_eq!(Hsv::from_rgb(rgb).rgb(), rgb);
    }
}
