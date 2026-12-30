//! A short, skippable launch scene over the already usable screen.
use crate::{
    art,
    platform::{Env, Obj},
    view::*,
    Result,
};

pub const INTRO: i32 = 150;

#[no_mangle]
pub extern "system" fn Java_app_myexpenses_MainActivity_onAnimationEnd<'l>(
    env: jni::JNIEnv<'l>,
    _: Obj<'l>,
    anim: Obj<'l>,
) {
    let e = Env::new(env);
    let result = (|| -> Result {
        let target = e.obj(&anim, "getTarget", "()Ljava/lang/Object;", &[])?;
        if !target.is_null() {
            dismiss(&e, &target)?;
        }
        Ok(())
    })();
    if result.is_err() {
        e.clear();
    }
}

impl Ui<'_, '_> {
    pub fn intro(&self) -> Result {
        if !self.motion_enabled || !find(self.e, self.a, INTRO)?.is_null() {
            return Ok(());
        }
        let cover = self.widget("android/widget/FrameLayout")?;
        self.int(&cover, "setId", INTRO)?;
        self.int(&cover, "setImportantForAccessibility", 4)?;
        self.e.v(
            &cover,
            "setOnClickListener",
            "(Landroid/view/View$OnClickListener;)V",
            &[self.a.into()],
        )?;
        let sky = self
            .e
            .make("android/graphics/drawable/GradientDrawable", "()V", &[])?;
        let colors = if self.dark {
            [0x13112f, 0x302366, 0x5f41a5]
        } else {
            [0x382a96, 0x6344cb, 0x9673e1]
        };
        self.e.v(
            &sky,
            "setColors",
            "([I)V",
            &[(&self.e.ints(&colors.map(argb))?).into()],
        )?;
        self.e.v(
            &cover,
            "setBackground",
            "(Landroid/graphics/drawable/Drawable;)V",
            &[(&sky).into()],
        )?;
        let scene = self.linear(true)?;
        self.int(&scene, "setGravity", 17)?;
        self.layer(&cover, &scene, FILL)?;
        let height = self
            .e
            .field(
                &self.e.obj(
                    &self.e.obj(
                        self.a,
                        "getResources",
                        "()Landroid/content/res/Resources;",
                        &[],
                    )?,
                    "getConfiguration",
                    "()Landroid/content/res/Configuration;",
                    &[],
                )?,
                "screenHeightDp",
                "I",
            )?
            .i()?;
        let size = (height / 3).clamp(112, 232).min(self.width - 28);
        let badge = self.widget("android/widget/FrameLayout")?;
        self.place(&scene, &badge, size, size, 0)?;
        // Let the coin start in the open sky above the badge.
        for host in [&scene, &badge] {
            self.e.v(host, "setClipChildren", "(Z)V", &[false.into()])?;
        }
        let px = self.px(size) as f32;
        for part in 0..4 {
            self.e.frame(|| {
                let bmp = art::bitmap(self.e, 780, 780)?;
                let p = art::pen(self.e, &bmp)?;
                let img = self.widget("android/widget/ImageView")?;
                match part {
                    0 => {
                        p.dot(
                            390.,
                            402.,
                            344.,
                            if self.dark { 0x392e7a } else { 0x6d52d6 },
                        )?;
                        p.dot(
                            390.,
                            402.,
                            281.,
                            if self.dark { 0x483791 } else { 0x7961e6 },
                        )?;
                        self.tween(&img, "alpha", &[0., 1.], 0, 550)?;
                        for prop in ["scaleX", "scaleY"] {
                            self.tween(&img, prop, &[0.58, 1.], 0, 880)?;
                        }
                    }
                    1 => {
                        p.coin(390., 360., 62.)?;
                        self.tween(&img, "alpha", &[0., 1.], 75, 180)?;
                        self.tween(
                            &img,
                            "translationY",
                            &[-px * 0.64, -px * 0.41, -px * 0.33, -px * 0.23, 0.],
                            120,
                            890,
                        )?;
                        self.tween(&img, "scaleX", &[1., 0.16, 1., 0.14, 1.], 120, 880)?;
                    }
                    2 => {
                        self.e.v(
                            &p.canvas,
                            "translate",
                            "(FF)V",
                            &[(-67f32).into(), 77f32.into()],
                        )?;
                        p.wallet()?;
                        self.tween(&img, "alpha", &[0., 1.], 0, 260)?;
                        self.tween(
                            &img,
                            "translationY",
                            &[px * 0.15, 0., 0., px * 0.026, 0.],
                            0,
                            1190,
                        )?;
                        self.tween(&img, "rotation", &[-9., 0., 0., 2., 0.], 0, 1190)?;
                    }
                    _ => {
                        for (x, y, r) in [
                            (153f32, 202f32, 1f32),
                            (616., 130., 1.25),
                            (703., 379., 0.65),
                            (102., 533., 0.52),
                            (529., 658., 0.58),
                        ] {
                            self.e.call(&p.canvas, "save", "()I", &[])?;
                            self.e
                                .v(&p.canvas, "translate", "(FF)V", &[x.into(), y.into()])?;
                            self.e
                                .v(&p.canvas, "scale", "(FF)V", &[r.into(), r.into()])?;
                            p.path(
                                "M0 -36 Q3 -3 29 0 Q3 3 0 36 Q-3 3 -29 0 Q-3 -3 0 -36Z",
                                0xffedb2,
                            )?;
                            self.e.v(&p.canvas, "restore", "()V", &[])?;
                        }
                        self.tween(&img, "alpha", &[0., 1., 0.7, 1.], 340, 1010)?;
                        for prop in ["scaleX", "scaleY"] {
                            self.tween(&img, prop, &[0.6, 1.045, 1.], 320, 960)?;
                        }
                    }
                }
                self.e.v(
                    &img,
                    "setImageBitmap",
                    "(Landroid/graphics/Bitmap;)V",
                    &[(&bmp).into()],
                )?;
                self.layer(&badge, &img, FILL)
            })?;
        }
        let title = self.label(&scene, "My Expenses", 30, WHITE, true, FILL)?;
        self.int(&title, "setGravity", 17)?;
        self.tween(&title, "alpha", &[0., 1.], 285, 460)?;
        self.rise(&title, 24, 285, 585)?;
        self.space(&scene, 36)?;
        if height >= 510 && height > self.width {
            let skyline = art::bitmap(self.e, 900, 360)?;
            art::pen(self.e, &skyline)?.city()?;
            let city = self.widget("android/widget/ImageView")?;
            self.e.v(
                &city,
                "setImageBitmap",
                "(Landroid/graphics/Bitmap;)V",
                &[(&skyline).into()],
            )?;
            let scale = self
                .e
                .constant(
                    "android/widget/ImageView$ScaleType",
                    "FIT_END",
                    "Landroid/widget/ImageView$ScaleType;",
                )?
                .l()?;
            self.e.v(
                &city,
                "setScaleType",
                "(Landroid/widget/ImageView$ScaleType;)V",
                &[(&scale).into()],
            )?;
            self.layer(&cover, &city, FILL)?;
            self.rise(&city, 62, 0, 920)?;
        }
        let host = find(self.e, self.a, 0x01020002)?; // android.R.id.content
        self.layer(&host, &cover, FILL)?;
        if let Err(err) = self.fade_intro(&cover) {
            self.e.clear();
            dismiss(self.e, &cover)?;
            return Err(err);
        }
        Ok(())
    }
}
