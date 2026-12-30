//! Appearance is transient. Keep the current screen mounted under the picker.
use crate::{
    art,
    platform::{Env, Obj},
    view::*,
    Result,
};

pub const OVERLAY: i32 = 151;
pub const CLOSE: i32 = 152;
const OPTIONS: [(i32, &str, &str, &str); 3] = [
    (153, "system", "System", "M8 2.5H16Q18.5 2.5 18.5 5V19Q18.5 21.5 16 21.5H8Q5.5 21.5 5.5 19V5Q5.5 2.5 8 2.5Z M10 18H14"),
    (154, "light", "Light", "M17 12A5 5 0 1 1 7 12A5 5 0 1 1 17 12 M12 1.5V4 M12 20V22.5 M1.5 12H4 M20 12H22.5 M4.6 4.6L6.3 6.3 M17.7 17.7L19.4 19.4 M19.4 4.6L17.7 6.3 M6.3 17.7L4.6 19.4"),
    (155, "dark", "Dark", art::THEME),
];

pub fn choice(id: i32) -> Option<&'static str> {
    OPTIONS.iter().find(|v| v.0 == id).map(|v| v.1)
}

pub fn close(e: &Env, a: &Obj, dialog: &Obj) -> Result {
    let root = find(e, a, ROOT)?;
    e.v(&root, "setImportantForAccessibility", "(I)V", &[0.into()])?;
    e.v(
        &root,
        "setDescendantFocusability",
        "(I)V",
        &[0x20000.into()],
    )?;
    dismiss(e, dialog)
}

// Use the same blur across Android versions, including software canvases.
// The two passes use a 1:4:6:4:1 kernel with clamped edges.
fn soften(pixels: &mut [i32], w: usize) {
    let h = pixels.len() / w;
    let mut buf = vec![0; pixels.len()];
    for (count, stride, step, len) in [(h, w, 1, w), (w, 1, w, h)] {
        for line in 0..count {
            let start = stride * line;
            for i in 0..len {
                let at = |n: usize| pixels[start + n.min(len - 1) * step] as u32;
                let [a, b, c, d, e] = [
                    at(i.saturating_sub(2)),
                    at(i.saturating_sub(1)),
                    at(i),
                    at(i + 1),
                    at(i + 2),
                ];
                let channel = |mask| {
                    ((a & mask) + 4 * (b & mask) + 6 * (c & mask) + 4 * (d & mask) + (e & mask))
                        >> 4
                        & mask
                };
                buf[start + i * step] = argb(channel(0xff00ff) | channel(0xff00));
            }
        }
        pixels.copy_from_slice(&buf);
    }
}

impl Ui<'_, '_> {
    fn backdrop(&self, root: &Obj, cover: &Obj) -> Result {
        let e = self.e;
        let shade = if self.dark { 0x6409071b } else { 0x54171139 };
        self.int(cover, "setBackgroundColor", shade)?;
        let width = e.call(root, "getWidth", "()I", &[])?.i()?;
        let height = e.call(root, "getHeight", "()I", &[])?.i()?;
        if width <= 0 || height <= 0 {
            return Ok(());
        }
        let step = self.px(4).max(width.max(height) / 400).max(1);
        let w = (width / step).max(1);
        let h = (height / step).max(1);
        let bmp = art::bitmap(e, w, h)?;
        let canvas = e.make(
            "android/graphics/Canvas",
            "(Landroid/graphics/Bitmap;)V",
            &[(&bmp).into()],
        )?;
        e.v(
            &canvas,
            "scale",
            "(FF)V",
            &[
                (w as f32 / width as f32).into(),
                (h as f32 / height as f32).into(),
            ],
        )?;
        e.v(
            root,
            "draw",
            "(Landroid/graphics/Canvas;)V",
            &[(&canvas).into()],
        )?;
        self.int(&canvas, "drawColor", shade)?;
        e.edit_pixels(&bmp, w, h, |pixels| soften(pixels, w as usize))?;
        let res = e.obj(
            self.a,
            "getResources",
            "()Landroid/content/res/Resources;",
            &[],
        )?;
        let img = e.make(
            "android/graphics/drawable/BitmapDrawable",
            "(Landroid/content/res/Resources;Landroid/graphics/Bitmap;)V",
            &[(&res).into(), (&bmp).into()],
        )?;
        e.v(&img, "setFilterBitmap", "(Z)V", &[true.into()])?;
        e.v(
            cover,
            "setBackground",
            "(Landroid/graphics/drawable/Drawable;)V",
            &[(&img).into()],
        )
    }

    pub fn appearance(&self, theme: &str) -> Result {
        let e = self.e;
        let root = find(e, self.a, ROOT)?;
        let host = find(e, self.a, 0x01020002)?; // android.R.id.content
        let cover = self.linear(true)?;
        self.int(&cover, "setGravity", 17)?;
        self.listener(&cover, OVERLAY)?;
        self.int(&cover, "setImportantForAccessibility", 2)?;
        e.v(&cover, "setFocusable", "(Z)V", &[false.into()])?;
        let panel = self.widget("android/widget/ScrollView")?;
        self.shape(
            &panel,
            self.card,
            26,
            Some(if self.dark { 0x484262 } else { self.line }),
        )?;
        e.v(
            &panel,
            "setElevation",
            "(F)V",
            &[(self.px(14) as f32).into()],
        )?;
        e.v(&panel, "setClipToOutline", "(Z)V", &[true.into()])?;
        e.v(&panel, "setClickable", "(Z)V", &[true.into()])?;
        if e.constant("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()?
            >= 28
        {
            e.v(
                &panel,
                "setAccessibilityPaneTitle",
                "(Ljava/lang/CharSequence;)V",
                &[(&e.js("Appearance")?).into()],
            )?;
        }
        self.place(&cover, &panel, FILL, WRAP, 0)?;
        let content = self.linear(true)?;
        self.layer(&panel, &content, WRAP)?;
        self.pad(&content, 18, 16)?;
        let header = self.row(&content)?;
        self.label(&header, "Appearance", 22, self.ink, true, FLEX)?;
        let x = self.widget("android/widget/TextView")?;
        self.style(&x, 0, self.dim, false)?;
        self.shape(&x, self.bg, 24, None)?;
        self.icon(&x, "M6 6L18 18M18 6L6 18", self.dim, 18, true)?;
        self.int(&x, "setCompoundDrawablePadding", 0)?;
        self.pad(&x, 0, 13)?;
        self.int(&x, "setGravity", 17)?;
        self.desc(&x, "Close")?;
        self.listener(&x, CLOSE)?;
        self.place(&header, &x, 44, 44, 0)?;
        self.space(&content, 6)?;
        for (id, key, label, path) in OPTIONS {
            e.frame(|| {
                self.space(&content, 9)?;
                let on = key == theme;
                let row = self.row(&content)?;
                self.listener(&row, id)?;
                self.pad(&row, 14, 9)?;
                self.int(&row, "setMinimumHeight", self.px(60))?;
                self.shape(
                    &row,
                    if on { self.soft } else { self.bg },
                    16,
                    Some(if on { self.accent } else { self.line }),
                )?;
                let fg = if on { self.accent } else { self.ink };
                let text = self.label(&row, label, 16, fg, true, FLEX)?;
                self.icon(
                    &text,
                    path,
                    if on { self.accent } else { self.dim },
                    22,
                    false,
                )?;
                self.int(&text, "setCompoundDrawablePadding", self.px(13))?;
                self.int(&text, "setImportantForAccessibility", 2)?;
                let mark = self.widget("android/widget/TextView")?;
                self.style(&mark, 0, fg, false)?;
                self.int(&mark, "setGravity", 17)?;
                if on {
                    self.shape(&mark, self.accent, 11, None)?;
                    self.icon(
                        &mark,
                        art::CHECK,
                        if self.dark { self.bg } else { WHITE },
                        16,
                        true,
                    )?;
                    self.int(&mark, "setCompoundDrawablePadding", 0)?;
                    self.pad(&mark, 0, 3)?;
                } else {
                    self.shape(
                        &mark,
                        self.bg,
                        11,
                        Some(if self.dark { 0x77718e } else { 0xb9b5ce }),
                    )?;
                }
                self.place(&row, &mark, 22, 22, 1)?;
                self.desc(&row, label)?;
                e.v(&row, "setSelected", "(Z)V", &[on.into()])
            })?;
        }
        self.space(&content, 5)?;
        let ime = e.obj(
            self.a,
            "getSystemService",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            &[(&e.js("input_method")?).into()],
        )?;
        let token = e.obj(&root, "getWindowToken", "()Landroid/os/IBinder;", &[])?;
        if !ime.is_null() && !token.is_null() {
            e.v(
                &ime,
                "hideSoftInputFromWindow",
                "(Landroid/os/IBinder;I)Z",
                &[(&token).into(), 0.into()],
            )?;
        }
        // Draw only the app content, once. Never save the bitmap to storage.
        // A device refusing to draw a hardware bitmap can still show the picker.
        if self.backdrop(&root, &cover).is_err() {
            e.clear();
        }
        self.pad(&cover, ((self.width - 372) / 2).max(22), 16)?;
        self.layer(&host, &cover, FILL)?;
        if let Err(err) = (|| -> Result {
            self.int(&root, "setImportantForAccessibility", 4)?; // NO_HIDE_DESCENDANTS
            self.int(&root, "setDescendantFocusability", 0x60000)?; // BLOCK_DESCENDANTS
            e.v(&x, "setFocusableInTouchMode", "(Z)V", &[true.into()])?;
            e.v(&x, "requestFocus", "()Z", &[])?;
            self.tween(&cover, "alpha", &[0., 1.], 0, 150)?;
            for axis in ["scaleX", "scaleY"] {
                self.tween(&panel, axis, &[0.94, 1.], 0, 210)?;
            }
            Ok(())
        })() {
            e.clear();
            close(e, self.a, &cover)?;
            return Err(err);
        }
        Ok(())
    }
}

#[test]
fn blur_preserves_flat_colors_and_softens_edges() {
    let mut flat = vec![argb(0x34dc71); 12];
    soften(&mut flat, 3);
    assert_eq!(flat, vec![argb(0x34dc71); 12]);
    let mut point = vec![argb(0); 49];
    point[24] = argb(0xffffff);
    soften(&mut point, 7);
    assert_eq!(point[23], point[17]);
    assert_eq!(point[24], argb(0x232323));
    assert_eq!(point[0], argb(0));
}
