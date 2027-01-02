//! Android widgets. Use layout weights so cards reflow on small screens.
use crate::motion::Motion;
use crate::{
    app::{Action, App},
    platform::*,
    Result,
};
use std::cell::RefCell;
pub const FILL: i32 = -1;
pub const WRAP: i32 = -2;
pub const FLEX: i32 = 0;
pub const ROOT: i32 = 100;
pub const SCROLL: i32 = 101;
pub const AMOUNT: i32 = 102;
pub const NOTE: i32 = 103;
pub const QUERY: i32 = 104;
pub const EDIT: i32 = 105;
pub const STATUS: i32 = 106;
pub const DETAIL: i32 = 107;
pub const SPECTRUM: i32 = 108;
pub const HUE: i32 = 109;
pub const SAMPLE_COLOR: i32 = 110;
pub const NEW_NAME: i32 = 111;
pub const COLOR_TITLE: i32 = 112;
pub const WHITE: u32 = 0xffffff;
pub const PURPLE: u32 = 0x533cc4;
pub const HERO: u32 = 0x4e36bb;
pub fn argb(c: u32) -> i32 {
    (0xff000000 | c) as i32
}
pub struct Ui<'e, 'l> {
    pub e: &'e Env<'l>,
    pub a: &'e Obj<'l>,
    pub motion: Motion,
    pub motion_enabled: bool,
    pub dark: bool,
    normal: Obj<'l>,
    strong: Obj<'l>,
    dp: f32,
    pub width: i32,
    pub height: i32,
    pub bg: u32,
    pub card: u32,
    pub ink: u32,
    pub dim: u32,
    pub soft: u32,
    pub accent: u32,
    pub red: u32,
    pub line: u32,
    pub actions: RefCell<Vec<Action>>,
    pub action_base: i32,
}
impl<'e, 'l> Ui<'e, 'l> {
    pub fn new(e: &'e Env<'l>, a: &'e Obj<'l>, theme: &str) -> Result<Self> {
        let r = e.obj(a, "getResources", "()Landroid/content/res/Resources;", &[])?;
        let cfg = e.obj(
            &r,
            "getConfiguration",
            "()Landroid/content/res/Configuration;",
            &[],
        )?;
        let display = e.obj(
            &r,
            "getDisplayMetrics",
            "()Landroid/util/DisplayMetrics;",
            &[],
        )?;
        let dp = e.field(&display, "density", "F")?.f()?;
        let dark =
            theme == "dark" || (theme == "system" && e.field(&cfg, "uiMode", "I")?.i()? & 48 == 32);
        let [bg, card, ink, dim, soft, accent, red, line] = if dark {
            [
                0x121121, 0x201e33, 0xf8f6ff, 0xc3bed8, 0x373055, 0xc5b5ff, 0xff9ca6, 0x38344f,
            ]
        } else {
            [
                0xf6f6fb, WHITE, 0x191833, 0x62627a, 0xeeeaff, PURPLE, 0xac304a, 0xe6e5f0,
            ]
        };
        let (accent, soft) = if e
            .constant("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()?
            >= 31
            && e.get(&e.pref(a, "appearance")?, "dynamic", "")? == "1"
        {
            let tone = |n: &str| -> Result<u32> {
                let id = e.constant("android/R$color", n, "I")?.i()?;
                Ok((e.call(a, "getColor", "(I)I", &[id.into()])?.i()? as u32) & 0xffffff)
            };
            if dark {
                (tone("system_accent1_200")?, tone("system_accent1_800")?)
            } else {
                (tone("system_accent1_700")?, tone("system_accent1_100")?)
            }
        } else {
            (accent, soft)
        };
        let w = e.obj(a, "getWindow", "()Landroid/view/Window;", &[])?;
        let decor = e.obj(&w, "getDecorView", "()Landroid/view/View;", &[])?;
        let sdk = e
            .constant("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()?;
        e.v(
            &decor,
            "setSystemUiVisibility",
            "(I)V",
            &[Val::Int(if dark {
                0
            } else if sdk >= 26 {
                8208
            } else {
                8192
            })],
        )?;
        e.v(&w, "setStatusBarColor", "(I)V", &[argb(bg).into()])?;
        e.v(
            &w,
            "setNavigationBarColor",
            "(I)V",
            &[argb(if sdk >= 26 { bg } else { 0x131421 }).into()],
        )?;
        let width = e.field(&cfg, "screenWidthDp", "I")?.i()?.clamp(270, 1400);
        let manager = e.obj(a, "getAssets", "()Landroid/content/res/AssetManager;", &[])?;
        let face = |path: &str| {
            e.static_obj(
                "android/graphics/Typeface",
                "createFromAsset",
                "(Landroid/content/res/AssetManager;Ljava/lang/String;)Landroid/graphics/Typeface;",
                &[(&manager).into(), (&e.js(path)?).into()],
            )
        };
        let normal = face("type/dm450.ttf")?;
        let strong = face("type/dm700.ttf")?;
        let motion_enabled = e.animators_enabled()?;
        Ok(Self {
            motion: Motion::Still,
            motion_enabled,
            dark,
            normal,
            strong,
            e,
            a,
            dp,
            width,
            height: e.field(&cfg, "screenHeightDp", "I")?.i()?,
            bg,
            card,
            ink,
            dim,
            soft,
            accent,
            red,
            line,
            actions: RefCell::default(),
            action_base: 1000,
        })
    }
    pub fn px(&self, n: i32) -> i32 {
        if n <= 0 {
            n
        } else {
            (n as f32 * self.dp).round() as i32
        }
    }
    pub fn widget(&self, name: &str) -> Result<Obj<'l>> {
        self.e
            .make(name, "(Landroid/content/Context;)V", &[self.a.into()])
    }
    pub fn int(&self, v: &Obj, method: &str, k: i32) -> Result {
        self.e.v(v, method, "(I)V", &[k.into()])
    }
    pub fn pad(&self, v: &Obj, x: i32, y: i32) -> Result {
        let (h, b) = (self.px(x), self.px(y));
        self.e.v(
            v,
            "setPadding",
            "(IIII)V",
            &[h.into(), b.into(), h.into(), b.into()],
        )
    }
    pub fn shape(&self, v: &Obj, color: u32, radius: i32, stroke: Option<u32>) -> Result {
        let d = self
            .e
            .make("android/graphics/drawable/GradientDrawable", "()V", &[])?;
        self.int(&d, "setColor", argb(color))?;
        self.e.v(
            &d,
            "setCornerRadius",
            "(F)V",
            &[(self.px(radius) as f32).into()],
        )?;
        if let Some(line) = stroke {
            self.e.v(
                &d,
                "setStroke",
                "(II)V",
                &[self.px(1).into(), argb(line).into()],
            )?
        }
        self.e.v(
            v,
            "setBackground",
            "(Landroid/graphics/drawable/Drawable;)V",
            &[(&d).into()],
        )
    }
    pub fn place(&self, p: &Obj, v: &Obj, w: i32, h: i32, gap: i32) -> Result {
        let weight = if w == 0 || h == 0 { 1.0f32 } else { 0. };
        let lp = self.e.make(
            "android/widget/LinearLayout$LayoutParams",
            "(IIF)V",
            &[self.px(w).into(), self.px(h).into(), weight.into()],
        )?;
        if gap != 0 {
            let n = self.px(gap);
            self.e.v(
                &lp,
                "setMargins",
                "(IIII)V",
                &[n.into(), n.into(), n.into(), n.into()],
            )?
        }
        self.e.v(
            p,
            "addView",
            "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
            &[v.into(), (&lp).into()],
        )
    }
    pub fn linear(&self, vertical: bool) -> Result<Obj<'l>> {
        let v = self.widget("android/widget/LinearLayout")?;
        self.int(&v, "setOrientation", vertical as i32)?;
        self.int(&v, "setGravity", if vertical { 1 } else { 16 })?;
        Ok(v)
    }
    pub fn row(&self, p: &Obj) -> Result<Obj<'l>> {
        let v = self.linear(false)?;
        self.place(p, &v, FILL, WRAP, 0)?;
        Ok(v)
    }
    pub fn col(&self, p: &Obj, w: i32) -> Result<Obj<'l>> {
        let v = self.linear(true)?;
        self.place(p, &v, w, WRAP, 0)?;
        Ok(v)
    }
    pub fn space(&self, p: &Obj, n: i32) -> Result {
        let v = self.widget("android/view/View")?;
        self.place(p, &v, FILL, n, 0)
    }
    pub fn card(&self, p: &Obj, bg: u32) -> Result<Obj<'l>> {
        self.space(p, 12)?;
        let v = self.col(p, FILL)?;
        self.shape(&v, bg, 21, (bg == self.card).then_some(self.line))?;
        self.pad(&v, 14, 13)?;
        Ok(v)
    }
    pub fn style(&self, v: &Obj, size: i32, c: u32, bold: bool) -> Result {
        self.int(v, "setTextColor", argb(c))?;
        self.e
            .v(v, "setTextSize", "(F)V", &[(size as f32).into()])?;
        let face = if bold { &self.strong } else { &self.normal };
        self.e.v(
            v,
            "setTypeface",
            "(Landroid/graphics/Typeface;)V",
            &[face.into()],
        )?;
        self.e
            .v(v, "setIncludeFontPadding", "(Z)V", &[false.into()])?;
        Ok(())
    }
    pub fn label(
        &self,
        p: &Obj,
        s: &str,
        size: i32,
        c: u32,
        bold: bool,
        w: i32,
    ) -> Result<Obj<'l>> {
        let v = self.widget("android/widget/TextView")?;
        self.style(&v, size, c, bold)?;
        set_text(self.e, &v, s)?;
        self.int(&v, "setGravity", if crate::i18n::rtl() { 21 } else { 19 })?;
        self.int(&v, "setTextAlignment", 1)?;
        self.pad(&v, 3, 3)?;
        self.place(p, &v, w, WRAP, 0)?;
        Ok(v)
    }
    pub fn title(&self, p: &Obj, s: &str) -> Result {
        self.label(p, s, 18, self.ink, true, FILL)?;
        Ok(())
    }
    pub fn info(&self, p: &Obj, s: &str) -> Result {
        self.label(p, s, 14, self.dim, false, FILL)?;
        Ok(())
    }
    pub fn action(&self, v: &Obj, action: Action) -> Result {
        let mut actions = self.actions.borrow_mut();
        self.listener(v, self.action_base + actions.len() as i32)?;
        actions.push(action);
        Ok(())
    }
    pub(crate) fn listener(&self, v: &Obj, id: i32) -> Result {
        if id != crate::modal::OVERLAY && self.motion_enabled {
            self.e.frame(|| {
                let bg = self.e.obj(v, "getBackground", "()Landroid/graphics/drawable/Drawable;", &[])?;
                if bg.is_null() {
                    return Ok(());
                }
                let tint = if self.dark { 0x39dfd5ff } else { 0x30806adb };
                let colors = self.e.static_obj(
                    "android/content/res/ColorStateList",
                    "valueOf",
                    "(I)Landroid/content/res/ColorStateList;",
                    &[tint.into()],
                )?;
                let ripple = self.e.make(
                    "android/graphics/drawable/RippleDrawable",
                    "(Landroid/content/res/ColorStateList;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;)V",
                    &[(&colors).into(), (&bg).into(), (&Obj::null()).into()],
                )?;
                self.e.v(v, "setBackground", "(Landroid/graphics/drawable/Drawable;)V", &[(&ripple).into()])
            })?;
        }
        self.int(v, "setId", id)?;
        self.e.v(
            v,
            "setOnClickListener",
            "(Landroid/view/View$OnClickListener;)V",
            &[self.a.into()],
        )?;
        self.e.v(v, "setFocusable", "(Z)V", &[true.into()])
    }
    #[allow(clippy::too_many_arguments)]
    pub fn button(
        &self,
        p: &Obj,
        s: &str,
        act: Action,
        w: i32,
        bg: u32,
        fg: u32,
        size: i32,
    ) -> Result<Obj<'l>> {
        let v = self.widget("android/widget/TextView")?;
        self.style(&v, if s.is_empty() { 0 } else { size }, fg, true)?;
        set_text(self.e, &v, s)?;
        self.int(&v, "setGravity", 17)?;
        self.int(&v, "setMinHeight", self.px(if w == FILL { 48 } else { 43 }))?;
        self.shape(&v, bg, if w == FILL { 16 } else { 13 }, None)?;
        self.pad(
            &v,
            if w == WRAP { 11 } else { 3 },
            if s.is_empty() { 3 } else { 7 },
        )?;
        self.action(&v, act)?;
        self.place(p, &v, w, WRAP, 2)?;
        Ok(v)
    }
    pub fn btn(&self, p: &Obj, s: &str, act: Action, w: i32, active: bool) -> Result<Obj<'l>> {
        self.button(
            p,
            s,
            act,
            w,
            if active { PURPLE } else { self.soft },
            if active { WHITE } else { self.accent },
            if w == FILL { 16 } else { 13 },
        )
    }
    pub fn field(&self, p: &Obj, id: i32, hint: &str, value: &str, number: bool, w: i32) -> Result {
        let v = self.widget("android/widget/EditText")?;
        self.int(&v, "setId", id)?;
        self.e.v(&v, "setSingleLine", "(Z)V", &[true.into()])?;
        self.int(&v, "setInputType", if number { 8194 } else { 1 })?;
        if number {
            self.int(&v, "setTextDirection", 3)?;
            let digits = self.e.static_obj(
                "android/text/method/DigitsKeyListener",
                "getInstance",
                "(Ljava/lang/String;)Landroid/text/method/DigitsKeyListener;",
                &[(&self.e.js("0123456789.,٠١٢٣٤٥٦٧٨٩٫۰۱۲۳۴۵۶۷۸۹")?).into()],
            )?;
            self.e.v(
                &v,
                "setKeyListener",
                "(Landroid/text/method/KeyListener;)V",
                &[(&digits).into()],
            )?;
            self.int(&v, "setRawInputType", 8194)?;
        }
        self.e.v(
            &v,
            "setHint",
            "(Ljava/lang/CharSequence;)V",
            &[(&self
                .e
                .js(if hint == "0.00" && crate::i18n::code() == "fr" {
                    "0,00"
                } else {
                    hint
                })?)
                .into()],
        )?;
        self.int(&v, "setHintTextColor", argb(self.dim))?;
        let price = matches!(id, AMOUNT | crate::editor::PRICE);
        self.style(&v, if price { 29 } else { 16 }, self.ink, price)?;
        if id == crate::editor::PRICE {
            self.e
                .v(&v, "setSelectAllOnFocus", "(Z)V", &[true.into()])?;
        }
        self.shape(&v, self.bg, 14, if price { None } else { Some(self.line) })?;
        let icon = match id {
            NOTE | crate::editor::MEMO => Some(crate::art::NOTE_ICON),
            QUERY => Some(crate::art::SEARCH),
            crate::editor::TAGS => Some(crate::art::TAG),
            crate::editor::SUB => Some(crate::art::BRANCH),
            _ => None,
        };
        if let Some(icon) = icon {
            self.icon(&v, icon, self.dim, 18, false)?;
        }
        self.pad(&v, 13, if price { 8 } else { 12 })?;
        set_text(self.e, &v, value)?;
        self.place(p, &v, w, WRAP, 2)
    }
    pub(crate) fn restore_scroll(&self, scroll: &Obj, y: i32) -> Result {
        // Before its first layout ScrollView clamps every offset to zero.
        if y > 0 {
            let offset = self.e.static_obj(
                "java/lang/Integer",
                "valueOf",
                "(I)Ljava/lang/Integer;",
                &[y.into()],
            )?;
            self.e.v(
                scroll,
                "setTag",
                "(Ljava/lang/Object;)V",
                &[(&offset).into()],
            )?;
            self.e.v(
                scroll,
                "addOnLayoutChangeListener",
                "(Landroid/view/View$OnLayoutChangeListener;)V",
                &[self.a.into()],
            )?;
        }
        Ok(())
    }
    pub fn render(&self, s: &App, y: i32) -> Result<usize> {
        let root = self.linear(true)?;
        self.int(&root, "setId", ROOT)?;
        self.int(&root, "setLayoutDirection", crate::i18n::rtl() as i32)?;
        self.e
            .v(&root, "setFitsSystemWindows", "(Z)V", &[true.into()])?;
        self.e
            .v(&root, "setFocusableInTouchMode", "(Z)V", &[true.into()])?;
        self.int(&root, "setBackgroundColor", argb(self.bg))?;
        self.e.frame(|| self.header(&root, s))?;
        let scroll = self.widget("android/widget/ScrollView")?;
        self.int(&scroll, "setId", SCROLL)?;
        self.e.v(
            &scroll,
            "setVerticalScrollBarEnabled",
            "(Z)V",
            &[false.into()],
        )?;
        self.place(&root, &scroll, FILL, FLEX, 0)?;
        let body = self.linear(true)?;
        self.pad(
            &body,
            if self.width > 680 {
                (self.width - 650) / 2
            } else {
                12
            },
            4,
        )?;
        self.e.v(
            &scroll,
            "addView",
            "(Landroid/view/View;II)V",
            &[(&body).into(), FILL.into(), WRAP.into()],
        )?;
        self.e.frame(|| self.body(&body, s))?;
        self.e.frame(|| self.nav(&root, s))?;
        // Dynamic rows always follow permanent controls in the action table.
        let fixed = self.actions.borrow().len();
        self.e.frame(|| self.month_values(&root, s))?;
        self.space(&body, 36)?;
        self.restore_scroll(&scroll, y)?;
        self.e.v(
            self.a,
            "setContentView",
            "(Landroid/view/View;)V",
            &[(&root).into()],
        )?;
        self.transition(&body)?;
        Ok(fixed)
    }
}
pub fn dismiss(e: &Env, layer: &Obj) -> Result {
    let host = e.obj(layer, "getParent", "()Landroid/view/ViewParent;", &[])?;
    if !host.is_null() {
        e.v(
            &host,
            "removeView",
            "(Landroid/view/View;)V",
            &[layer.into()],
        )?;
    }
    Ok(())
}

pub fn set_text(e: &Env, v: &Obj, s: &str) -> Result {
    e.v(
        v,
        "setText",
        "(Ljava/lang/CharSequence;)V",
        &[(&e.js(s)?).into()],
    )
}
pub fn find<'l>(e: &Env<'l>, a: &Obj, id: i32) -> Result<Obj<'l>> {
    e.obj(a, "findViewById", "(I)Landroid/view/View;", &[id.into()])
}
pub fn input(e: &Env, a: &Obj, id: i32) -> Result<String> {
    let v = find(e, a, id)?;
    if v.is_null() {
        return Ok(String::new());
    }
    e.text(&e.obj(&v, "getText", "()Landroid/text/Editable;", &[])?)
}

#[no_mangle]
pub extern "system" fn Java_app_myexpenses_MainActivity_onLayoutChange<'l>(
    env: jni::JNIEnv<'l>,
    a: Obj<'l>,
    v: Obj<'l>,
    _: i32,
    _: i32,
    _: i32,
    _: i32,
    _: i32,
    _: i32,
    _: i32,
    _: i32,
) {
    let e = Env::new(env);
    let result = (|| -> Result {
        e.v(
            &v,
            "removeOnLayoutChangeListener",
            "(Landroid/view/View$OnLayoutChangeListener;)V",
            &[(&a).into()],
        )?;
        if e.call(&v, "getId", "()I", &[])?.i()? == ROOT {
            let cover = find(&e, &a, crate::modal::OVERLAY)?;
            if !cover.is_null()
                && e.call(&v, "getWidth", "()I", &[])?.i()? > 0
                && e.call(&v, "getHeight", "()I", &[])?.i()? > 0
            {
                let theme = e.get(&e.pref(&a, "appearance")?, "theme", "system")?;
                Ui::new(&e, &a, &theme)?.backdrop(&v, &cover)?;
            }
            return Ok(());
        }
        let offset = e.obj(&v, "getTag", "()Ljava/lang/Object;", &[])?;
        let y = e.call(&offset, "intValue", "()I", &[])?.i()?;
        e.v(&v, "scrollTo", "(II)V", &[0.into(), y.into()])
    })();
    if result.is_err() {
        e.clear()
    }
}
