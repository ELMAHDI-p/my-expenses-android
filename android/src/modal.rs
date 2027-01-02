//! Centred, scrollable windows. Only the panel changes on a nested step.
//! The underlying form and chart remain mounted with their own action IDs.
use crate::{
    app::{App, Page},
    art,
    platform::{Env, Obj},
    view::*,
    Result,
};
pub const OVERLAY: i32 = 151;
pub const CLOSE: i32 = 152;
pub(crate) const PANEL: i32 = 156;
const EXIT: i32 = 157;
pub const ACTION_BASE: i32 = 0x01000000;

pub const WAIT: i32 = 158;
pub const PRIMARY: &str = "drive_primary";

// The server and file callbacks only update this row. Never replay the
// entrance or replace an active scroll view to show a new sync state.
pub fn refresh_status(e: &Env, cover: &Obj, s: &App) -> Result {
    let detail = find(e, cover, DETAIL)?;
    if detail.is_null() {
        return Ok(());
    }
    let pending = s.connecting();
    let quiet = s.page == Page::Welcome && s.detail == "Saved on this phone";
    set_text(
        e,
        &detail,
        if quiet {
            ""
        } else {
            crate::i18n::tr(&s.detail)
        },
    )?;
    e.v(
        &detail,
        "setVisibility",
        "(I)V",
        &[if quiet { 8 } else { 0 }.into()],
    )?;
    let wait = find(e, cover, WAIT)?;
    if !wait.is_null() {
        e.v(
            &wait,
            "setVisibility",
            "(I)V",
            &[if pending { 0 } else { 8 }.into()],
        )?;
    }
    let primary = e.obj(
        cover,
        "findViewWithTag",
        "(Ljava/lang/Object;)Landroid/view/View;",
        &[(&e.js(PRIMARY)?).into()],
    )?;
    if !primary.is_null() {
        let label = if pending {
            if s.label == "Connecting" {
                "Connecting…"
            } else {
                "Syncing…"
            }
        } else if s.page == Page::Welcome {
            "Continue with Google"
        } else if s.email.is_empty() {
            "Connect Google account"
        } else {
            "Sync now"
        };
        set_text(e, &primary, crate::i18n::tr(label))?;
        e.v(&primary, "setEnabled", "(Z)V", &[(!pending).into()])?;
        e.v(
            &primary,
            "setAlpha",
            "(F)V",
            &[if pending { 0.72f32 } else { 1.0f32 }.into()],
        )?;
    }
    Ok(())
}

impl Page {
    pub fn is_dialog(self) -> bool {
        !matches!(self, Self::Main | Self::Categories)
    }
    pub fn underlay(self) -> Self {
        match self {
            Self::Categories | Self::Color | Self::Symbols => Self::Categories,
            _ => Self::Main,
        }
    }
    pub fn title(self) -> &'static str {
        use Page::*;
        match self {
            Welcome | Main => "My Expenses",
            Appearance => "Settings",
            Planner => "Plan",
            Guide => "Help guide",
            Language => "Choose a language",
            Owner => "Owner dashboard",
            Sharing => "Activity sharing",
            Updates => "App updates",
            Backup => "Backup & sync",
            Budget => "Monthly budget",
            Currency => "Choose currency",
            Categories => "My categories",
            Color => "Category colour",
            Symbols => "Category symbols",
            Expense => "Edit expense",
            ExpenseCategory => "Category",
            ExpenseWallet => "Wallet",
            Dates => "Expense date",
            Filter => "Filter by category",
            Restore => "Restore backup",
            SignOut => "Sign out",
            Copy => "Offline records",
            Conflict => "Sync conflict",
        }
    }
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
    pub(crate) fn backdrop(&self, root: &Obj, cover: &Obj) -> Result {
        let e = self.e;
        let shade = if self.dark { 0x6409071b } else { 0x54171139 };
        self.int(cover, "setBackgroundColor", shade)?;
        let width = e.call(root, "getWidth", "()I", &[])?.i()?;
        let height = e.call(root, "getHeight", "()I", &[])?.i()?;
        if find(e, root, SCROLL)?.is_null() {
            // Before sign-in, use a decorative skyline instead of drawing
            // a profile the user has not chosen yet.
            let (w, h) = (96, 192);
            let bitmap = art::bitmap(e, w, h)?;
            let p = art::pen(e, &bitmap)?;
            let sky = if self.dark { 0x231d43 } else { 0xe7e2ff };
            self.int(&p.canvas, "drawColor", argb(sky))?;
            p.dot(85., 5., 44., if self.dark { 0x3c2969 } else { 0xd1c1fb })?;
            p.dot(76., 17., 8., if self.dark { 0xac7883 } else { 0xffdcaa })?;
            p.dot(5., 75., 55., if self.dark { 0x302654 } else { 0xdad1ff })?;
            e.v(
                &p.canvas,
                "translate",
                "(FF)V",
                &[0f32.into(), 152f32.into()],
            )?;
            e.v(
                &p.canvas,
                "scale",
                "(FF)V",
                &[0.107f32.into(), 0.116f32.into()],
            )?;
            p.city()?;
            self.int(&p.canvas, "drawColor", (0x89000000u32 | sky) as i32)?;
            return self.blur_bitmap(cover, &bitmap, w, h);
        }
        if width <= 0 || height <= 0 {
            // A configuration change can install the panel before layout.
            return e.v(
                root,
                "addOnLayoutChangeListener",
                "(Landroid/view/View$OnLayoutChangeListener;)V",
                &[self.a.into()],
            );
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
        self.blur_bitmap(cover, &bmp, w, h)
    }
    fn blur_bitmap(&self, cover: &Obj, bmp: &Obj, w: i32, h: i32) -> Result {
        let e = self.e;
        e.edit_pixels(bmp, w, h, |pixels| soften(pixels, w as usize))?;
        let res = e.obj(
            self.a,
            "getResources",
            "()Landroid/content/res/Resources;",
            &[],
        )?;
        let img = e.make(
            "android/graphics/drawable/BitmapDrawable",
            "(Landroid/content/res/Resources;Landroid/graphics/Bitmap;)V",
            &[(&res).into(), bmp.into()],
        )?;
        e.v(&img, "setFilterBitmap", "(Z)V", &[true.into()])?;
        e.v(
            cover,
            "setBackground",
            "(Landroid/graphics/drawable/Drawable;)V",
            &[(&img).into()],
        )
    }

    fn hide_keyboard(&self, root: &Obj) -> Result {
        let e = self.e;
        let ime = e.obj(
            self.a,
            "getSystemService",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            &[(&e.js("input_method")?).into()],
        )?;
        let token = e.obj(root, "getWindowToken", "()Landroid/os/IBinder;", &[])?;
        if !ime.is_null() && !token.is_null() {
            e.v(
                &ime,
                "hideSoftInputFromWindow",
                "(Landroid/os/IBinder;I)Z",
                &[(&token).into(), 0.into()],
            )?;
        }
        Ok(())
    }
    pub(crate) fn dismiss_dialog(&self, cover: &Obj) -> Result {
        let e = self.e;
        let root = find(e, self.a, ROOT)?;
        self.hide_keyboard(&root)?;
        self.int(&root, "setImportantForAccessibility", 0)?;
        self.int(&root, "setDescendantFocusability", 0x20000)?;
        self.int(cover, "setImportantForAccessibility", 4)?;
        self.int(cover, "setDescendantFocusability", 0x60000)?;
        self.int(cover, "setId", EXIT)?;
        let panel = find(e, cover, PANEL)?;
        if !panel.is_null() {
            for key in ["scaleX", "scaleY"] {
                let from = e
                    .call(
                        &panel,
                        if key == "scaleX" {
                            "getScaleX"
                        } else {
                            "getScaleY"
                        },
                        "()F",
                        &[],
                    )?
                    .f()?;
                self.tween(&panel, key, &[from, 0.965], 0, 145)?;
            }
        }
        if self.fade_out(cover).is_err() {
            e.clear();
            dismiss(e, cover)?;
        }
        Ok(())
    }

    pub(crate) fn dialog(&self, s: &App, retain: bool) -> Result<usize> {
        let e = self.e;
        let host = find(e, self.a, 0x01020002)?;
        let exiting = find(e, &host, EXIT)?;
        if !exiting.is_null() {
            dismiss(e, &exiting)?;
        }
        let mut root = find(e, self.a, ROOT)?;
        if root.is_null() {
            root = self.linear(true)?;
            self.int(&root, "setId", ROOT)?;
            self.int(&root, "setBackgroundColor", argb(self.bg))?;
            e.v(
                self.a,
                "setContentView",
                "(Landroid/view/View;)V",
                &[(&root).into()],
            )?;
        }
        let old = find(e, &host, OVERLAY)?;
        let first = old.is_null();
        let cover = if first { self.linear(true)? } else { old };
        self.int(&cover, "setLayoutDirection", crate::i18n::rtl() as i32)?;
        let previous = find(e, &cover, PANEL)?;
        let y = if retain && !previous.is_null() {
            e.call(&previous, "getScrollY", "()I", &[])?.i()?
        } else {
            0
        };
        let title = if s.page == Page::Guide {
            crate::i18n::tr(s.guide.article.map_or("Help guide", |topic| topic.title))
        } else if s.page == Page::Planner {
            crate::planner::title(s.plan.panel)
        } else if s.page == Page::Updates && s.updates.automatic {
            crate::i18n::tr("Update available")
        } else {
            crate::i18n::tr(s.page.title())
        };
        let nested = matches!(
            s.page,
            Page::Currency
                | Page::Restore
                | Page::Copy
                | Page::SignOut
                | Page::Conflict
                | Page::ExpenseCategory
                | Page::ExpenseWallet
        ) || (s.page == Page::Dates && s.expense_edit.is_some())
            || (s.page == Page::Language && s.language_from != Page::Main)
            || (s.page == Page::Planner && s.plan.panel == crate::planner::Panel::Import)
            || (s.page == Page::Guide && (s.guide.index_y.is_some() || s.guide.origin.is_dialog()));
        if first {
            self.int(&cover, "setGravity", 17)?;
            self.listener(&cover, OVERLAY)?;
            self.int(&cover, "setImportantForAccessibility", 2)?;
            e.v(&cover, "setFocusable", "(Z)V", &[false.into()])?;
        }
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
                &[(&e.js(title)?).into()],
            )?;
        }

        e.v(
            &panel,
            "setVerticalScrollBarEnabled",
            "(Z)V",
            &[false.into()],
        )?;
        self.int(&panel, "setOverScrollMode", 2)?;
        self.int(&panel, "setId", PANEL)?;
        self.restore_scroll(&panel, y)?;
        let content = self.linear(true)?;
        self.layer(&panel, &content, WRAP)?;
        self.pad(&content, if self.width < 350 { 14 } else { 18 }, 16)?;
        let focus = if s.page == Page::Welcome {
            e.v(&content, "setFocusableInTouchMode", "(Z)V", &[true.into()])?;
            e.obj(&panel, "getChildAt", "(I)Landroid/view/View;", &[0.into()])?
        } else {
            let header = self.row(&content)?;
            let x = self.widget("android/widget/TextView")?;
            self.style(&x, 0, self.dim, false)?;
            self.shape(&x, self.bg, 24, None)?;
            self.icon(
                &x,
                if nested {
                    if crate::i18n::rtl() {
                        "M9 5L16 12L9 19"
                    } else {
                        "M15 5L8 12L15 19"
                    }
                } else {
                    "M6 6L18 18M18 6L6 18"
                },
                self.dim,
                18,
                true,
            )?;
            self.int(&x, "setCompoundDrawablePadding", 0)?;
            self.pad(&x, 0, 13)?;
            self.int(&x, "setGravity", 17)?;
            self.desc(
                &x,
                if nested {
                    crate::i18n::tr("Back")
                } else {
                    crate::i18n::tr("Close")
                },
            )?;
            self.listener(&x, CLOSE)?;
            if nested {
                self.place(&header, &x, 44, 44, 0)?;
            }
            let label = self.label(
                &header,
                title,
                if self.width < 350 { 19 } else { 22 },
                self.ink,
                true,
                FLEX,
            )?;
            if nested {
                self.pad(&label, 9, 3)?;
            }
            if let Some(topic) = crate::guide::context(s) {
                self.help_button(&header, topic, false)?;
            }
            if !nested {
                self.place(&header, &x, 44, 44, 0)?;
            }
            self.space(&content, 6)?;

            x
        };
        e.frame(|| self.body(&content, s))?;
        refresh_status(e, &content, s)?;
        let fixed = self.actions.borrow().len();
        if s.page == Page::Dates {
            e.frame(|| self.month_values(&content, s))?;
        }
        self.hide_keyboard(&root)?;
        if first && self.backdrop(&root, &cover).is_err() {
            e.clear();
        }
        let gutter = if self.width < 350 { 14 } else { 22 };
        // Give tall lists room above and below the window, including the
        // gesture area on edge-to-edge devices. The panel itself scrolls.
        let gap = if s.page == Page::Expense && self.height < 680 {
            20
        } else if s.page == Page::Planner {
            (self.height / 12).clamp(22, 64)
        } else if matches!(s.page, Page::Currency | Page::Filter) {
            (self.height / 10).clamp(32, 96)
        } else {
            (self.height / 16).clamp(26, 48)
        };
        if !first && self.motion.entry() {
            self.resize_dialog(&cover)?;
        }
        let max_width = if s.page == Page::Planner { 440 } else { 372 };
        self.pad(&cover, ((self.width - max_width) / 2).max(gutter), gap)?;
        if !previous.is_null() {
            dismiss(e, &previous)?;
        }
        self.place(&cover, &panel, FILL, WRAP, 0)?;
        if first {
            self.layer(&host, &cover, FILL)?;
            self.int(&root, "setImportantForAccessibility", 4)?;
            self.int(&root, "setDescendantFocusability", 0x60000)?;
        }
        e.v(&focus, "setFocusableInTouchMode", "(Z)V", &[true.into()])?;
        e.v(&focus, "requestFocus", "()Z", &[])?;
        if first {
            self.tween(&cover, "alpha", &[0., 1.], 0, 180)?;
            self.rise(&panel, 12, 0, 255)?;
            for key in ["scaleX", "scaleY"] {
                if s.page == Page::Planner {
                    self.tween(&panel, key, &[0.94, 1.008, 1.], 0, 310)?;
                } else {
                    self.tween(&panel, key, &[0.94, 1.], 0, 245)?;
                }
            }
        } else if self.motion.entry() {
            self.tween(&content, "alpha", &[0.18, 1.], 0, 180)?;
            self.drift(&content, if nested { 12 } else { -12 }, 210)?;
        }
        Ok(fixed)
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
