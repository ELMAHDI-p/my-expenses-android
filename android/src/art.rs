//! Hand-drawn vector paths in 24-unit icon space and a 900-unit Atlas skyline.
//! The sun, flock, buildings, wallet and coins are separate Android views.
use crate::{paint::Pen, platform::*, view::*, Result};

pub const ADD: &str = "M5 3H18Q21 3 21 6V18Q21 21 18 21H6Q3 21 3 18V6Q3 3 5 3Z M12 8V16 M8 12H16";
pub const STATS: &str = "M3 21H21 M5 17V11 M12 17V3 M19 17V7";
pub const TIME: &str = "M12 2A10 10 0 1 1 12 22A10 10 0 1 1 12 2Z M12 6V12L16 14";
pub const CLOCK: &str = "M3 10C5 0 21 1 21 12C21 22 7 25 3 15M2 5V10H7M12 7V12L16 14";
pub const CLOUD: &str =
    "M7 19H6C0 19 0 11 5 10C6 2 18 2 19 11C24 12 23 19 18 19H17 M9 14L12 11L15 14M12 11V21";
pub const GLOBE: &str =
    "M12 2A10 10 0 1 0 12 22A10 10 0 1 0 12 2M2 12H22M12 2Q4 12 12 22Q20 12 12 2";
pub const SETTINGS: &str = "M10.3 2H13.7L14.3 4.4L15.8 5L17.9 3.7L20.3 6.1L19 8.2L19.6 9.7L22 10.3V13.7L19.6 14.3L19 15.8L20.3 17.9L17.9 20.3L15.8 19L14.3 19.6L13.7 22H10.3L9.7 19.6L8.2 19L6.1 20.3L3.7 17.9L5 15.8L4.4 14.3L2 13.7V10.3L4.4 9.7L5 8.2L3.7 6.1L6.1 3.7L8.2 5L9.7 4.4Z M15.5 12A3.5 3.5 0 1 1 8.5 12A3.5 3.5 0 1 1 15.5 12Z";
pub const THEME: &str = "M20 15A9 9 0 1 1 9 4Q7 17 20 15Z M17 2V9 M13.5 5.5H20.5";
pub const BIN: &str = "M3 6H21 M9 6V3H15V6 M6 6L7 21H17L18 6 M10 10V17 M14 10V17";
pub const CAL: &str = "M4 5H20V21H4Z M8 3V7 M16 3V7 M4 10H20 M8 14H9 M14 14H15 M8 17H9";
pub const PEN: &str = "M4 16L16 4Q18 2 20 4Q22 6 20 8L8 20L3 21Z M14 6L18 10";
pub const WALLET: &str =
    "M3 7V18Q3 21 6 21H20V7H5Q1 7 4 4L16 2V7 M21 11H16A3 3 0 0 0 16 17H21Z M16.5 14H17";
pub const TARGET: &str =
    "M20.9 10A9 9 0 1 1 14 3.1 M17 12A5 5 0 1 1 12 7 M12 12L18 6M17 7V4L20 1.8V4H22L20 7Z";
pub const GAUGE: &str = "M3 18A10 10 0 1 1 21 18H3Z M5 11L6.5 12M12 6V8M12 15L17 10 M11 15H13";
pub const DEBTS: &str = "M3 6H21V18H3Z M15 12A3 3 0 1 1 9 12A3 3 0 1 1 15 12Z M6 12H6.5 M17.5 12H18 M7 2.5H17M7 21.5H17";
pub const BILLS: &str = "M5 3H19V21L15.5 19L12 21L8.5 19L5 21Z M9 7H15 M9 11H15M9 15H12";
pub const INSIGHTS: &str = "M3 17L9 11L13 15L21 6M15 6H21V12M3 21H21";
pub const REPORTS: &str = "M5 2H14L20 8V22H5Z M14 2V8H20 M9 17V14 M12.5 17V10 M16 17V12";
pub const SMART: &str = "M4 21L2.5 19.5L14 8L16 10L5 21Z M10.5 12L12.5 14 M6 3V9 M3 6H9 M19 2V6M17 4H21 M19 14V20M16 17H22";
pub const TRANSFER: &str = "M3 8H21L16 3 M21 16H3L8 21";
pub const INCOME: &str = "M12 3V15 M7 10L12 15L17 10 M3 15V20H21V15";
pub const TAG: &str = "M3 3H11L21 13L13 21L3 11Z M7.5 6A1.5 1.5 0 1 0 7.5 9A1.5 1.5 0 1 0 7.5 6";
pub const BRANCH: &str = "M5 3V12Q5 16 9 16H20 M15 11L20 16L15 21";
pub const CHECK: &str = "M4 12L10 18L21 6";

pub const NOTE_ICON: &str = "M4 3H20V15L14 21H4Z M14 21V15H20 M8 8H16 M8 12H12";
pub const SEARCH: &str = "M17 10A7 7 0 1 1 3 10A7 7 0 1 1 17 10 M15 15L21 21";

impl<'a, 'l> Pen<'a, 'l> {
    pub(crate) fn path(&self, d: &str, c: u32) -> Result {
        self.e.frame(|| {
            self.ink(c)?;
            let shape = self.e.static_obj(
                "androidx/core/graphics/PathParser",
                "createPathFromPathData",
                "(Ljava/lang/String;)Landroid/graphics/Path;",
                &[(&self.e.js(d)?).into()],
            )?;
            self.e.v(
                &self.canvas,
                "drawPath",
                "(Landroid/graphics/Path;Landroid/graphics/Paint;)V",
                &[(&shape).into(), (&self.brush).into()],
            )
        })
    }
    pub(crate) fn stroke(&self) -> Result {
        self.e.frame(|| {
            for (ty, mode) in [("Style", "STROKE"), ("Cap", "ROUND"), ("Join", "ROUND")] {
                let cl = format!("android/graphics/Paint${ty}");
                let sig = format!("L{cl};");
                let code = self.e.constant(&cl, mode, &sig)?.l()?;
                let m = if ty == "Style" {
                    "setStyle".to_owned()
                } else {
                    format!("setStroke{ty}")
                };
                self.e
                    .v(&self.brush, &m, &format!("({sig})V"), &[(&code).into()])?
            }
            self.e
                .v(&self.brush, "setStrokeWidth", "(F)V", &[1.9f32.into()])
        })
    }
    fn shift(&self, x: f32, y: f32) -> Result {
        self.e
            .v(&self.canvas, "translate", "(FF)V", &[x.into(), y.into()])
    }
    fn scale(&self, f: f32) -> Result {
        self.e
            .v(&self.canvas, "scale", "(FF)V", &[f.into(), f.into()])
    }
    pub(crate) fn city(&self) -> Result {
        self.path(
            "M0 270L170 253L282 216L338 237L483 177L519 198L608 132L685 170L796 95L900 169V380H0Z",
            0x8661cd,
        )?;
        self.path(
            "M190 283L390 229L500 246L651 166L686 190L789 159L900 202V380H0Z",
            0x6044b5,
        )?;
        self.path(
            "M330 297L507 240L622 242L712 223L801 232L900 178V380H330Z",
            0x43339b,
        )?;
        for (x, y, w, c) in [
            (467., 255., 85., 0x9571dd),
            (551., 222., 70., 0xf9948b),
            (612., 245., 88., 0xce74a0),
            (699., 212., 73., 0xffb885),
            (758., 214., 84., 0xc879b7),
            (835., 187., 67., 0xfb978c),
        ] {
            self.rect(x, y, w, 134., 3., c)?;
            self.rect(x - 3., y, w + 6., 7., 2., 0x674599)?;
            for i in 0..3 {
                self.rect(x + 10. + i as f32 * 18., y + 15., 7., 13., 3., 0x462d82)?;
            }
        }
        self.dot(725., 209., 38., 0xffbb8d)?;
        self.rect(684., 211., 85., 10., 2., 0x814893)?;
        self.rect(721., 158., 6., 19., 3., 0xffdb91)?;
        self.dot(724., 155., 5., 0xffdc8a)?;
        self.path("M568 248L574 113H619L626 248Z", 0xffaf82)?;
        self.path("M609 113H620L626 258H613Z", 0xcb6c99)?;
        self.rect(566., 109., 60., 10., 2., 0x38317d)?;
        self.rect(583., 77., 26., 32., 1., 0xf99a87)?;
        self.path("M578 78L596 58L614 78Z", 0x443182)?;
        self.rect(594., 39., 4., 27., 1., 0xffd886)?;
        self.dot(596., 42., 4., 0xffdb93)?;
        for col in 0..3 {
            self.rect(579. + col as f32 * 10., 134., 6., 17., 3., 0x733569)?;
        }
        self.rect(585., 168., 16., 48., 8., 0x6f377a)?;
        self.rect(590., 176., 6., 39., 2., 0xffdc89)?;
        self.path("M0 309Q202 262 370 283L424 273V256H505V288H557V233H625V268H661V243H769V275H820V235H900V380H0Z",0x352572)?;
        for i in 0..4 {
            self.rect(674. + i as f32 * 22., 260., 12., 40., 6., 0xffb570)?;
        }
        self.path(
            "M0 349Q175 268 398 312Q504 338 670 297Q799 261 900 283V380H0Z",
            0x211d58,
        )?;
        self.path("M820 308Q833 225 805 155Q790 159 775 196Q764 171 790 151Q758 151 733 177Q738 141 786 141Q768 121 750 121Q771 105 802 136Q798 103 826 85Q811 113 816 137Q851 102 873 126Q845 126 828 146Q875 139 886 180Q859 157 826 157Q854 180 843 202L816 161Q845 248 840 308Z",0x211d58)?;
        for i in 0..3 {
            self.rect(569. + i as f32 * 17., 250., 7., 16., 3., 0xffce83)?
        }
        Ok(())
    }
    pub(crate) fn wallet(&self) -> Result {
        self.path(
            "M221 319Q207 256 269 234L558 170Q602 163 614 208L638 332Z",
            0x221a64,
        )?;
        self.path("M252 279L565 207Q581 201 586 225L601 291Z", 0xb2f5df)?;
        self.path("M293 273L497 222L482 251Z", 0x4fbfa7)?;
        self.rect(216., 267., 464., 286., 54., 0x352786)?;
        self.rect(216., 251., 464., 284., 55., 0xf9f8ff)?;
        self.path(
            "M216 365Q422 540 680 391V483Q680 535 625 535H271Q216 535 216 480Z",
            0xdedafa,
        )?;
        self.rect(506., 337., 196., 122., 48., 0x5640ca)?;
        self.rect(508., 326., 194., 116., 48., 0x8563ff)?;
        self.dot(565., 383., 28., 0x473297)?;
        self.dot(565., 381., 19., WHITE)?;
        for i in 0..9 {
            self.rect(271. + i as f32 * 27., 284., 14., 5., 2., 0xbdb8ea)?
        }
        Ok(())
    }
    pub(crate) fn coin(&self, x: f32, y: f32, r: f32) -> Result {
        self.dot(x, y + 7., r, 0xc85b53)?;
        self.dot(x, y, r, 0xffdf88)?;
        self.dot(x, y, r * 0.78, 0xf49c46)?;
        self.dot(x, y + 3., r * 0.69, 0xffbb55)?;
        self.rect(x - r * 0.1, y - r * 0.44, r * 0.2, r * 0.86, 4., 0xfff0a5)?;
        Ok(())
    }
}
pub fn bitmap<'l>(e: &Env<'l>, w: i32, h: i32) -> Result<Obj<'l>> {
    let config = e
        .constant(
            "android/graphics/Bitmap$Config",
            "ARGB_8888",
            "Landroid/graphics/Bitmap$Config;",
        )?
        .l()?;
    e.static_obj(
        "android/graphics/Bitmap",
        "createBitmap",
        "(IILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;",
        &[w.into(), h.into(), (&config).into()],
    )
}
pub fn pen<'a, 'l>(e: &'a Env<'l>, bmp: &Obj) -> Result<Pen<'a, 'l>> {
    Pen::new(
        e,
        e.make(
            "android/graphics/Canvas",
            "(Landroid/graphics/Bitmap;)V",
            &[bmp.into()],
        )?,
    )
}

impl<'e, 'l> Ui<'e, 'l> {
    // Keep the drawable independent of the font so controls use the same artwork on every OS.
    pub fn icon(&self, v: &Obj, d: &str, fg: u32, size: i32, above: bool) -> Result {
        self.icon_row(v, &[d], fg, size, above)
    }
    pub(crate) fn icon_row(
        &self,
        v: &Obj,
        paths: &[&str],
        fg: u32,
        size: i32,
        above: bool,
    ) -> Result {
        self.e.frame(|| {
            // Draw one compound image, with 3 units between each 24-unit glyph.
            let units = 27 * paths.len() as i32 - 3;
            let b = bitmap(self.e, (units * 7 + 1) / 2, 84)?;
            let a = pen(self.e, &b)?;
            a.scale(3.5)?;
            a.stroke()?;
            for (i, d) in paths.iter().enumerate() {
                if i > 0 {
                    a.shift(27., 0.)?;
                }
                a.path(d, fg)?;
            }
            let res = self.e.obj(
                self.a,
                "getResources",
                "()Landroid/content/res/Resources;",
                &[],
            )?;
            let img = self.e.make(
                "android/graphics/drawable/BitmapDrawable",
                "(Landroid/content/res/Resources;Landroid/graphics/Bitmap;)V",
                &[(&res).into(), (&b).into()],
            )?;
            let n = self.px(size);
            self.e.v(
                &img,
                "setBounds",
                "(IIII)V",
                &[0.into(), 0.into(), ((units * n + 12) / 24).into(), n.into()],
            )?;
            let nil = Obj::null();
            let (left, top) = if above { (&nil, &img) } else { (&img, &nil) };
            let sig = concat!(
                "(Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;",
                "Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;)V"
            );
            self.e.v(
                v,
                "setCompoundDrawablesRelative",
                sig,
                &[left.into(), top.into(), (&nil).into(), (&nil).into()],
            )?;
            self.int(
                v,
                "setCompoundDrawablePadding",
                self.px(if above { 4 } else { 7 }),
            )
        })
    }
    pub fn stack(&self, parent: &Obj, h: i32) -> Result<Obj<'l>> {
        let frame = self.widget("android/widget/FrameLayout")?;
        self.place(parent, &frame, FILL, h, 0)?;
        self.shape(&frame, HERO, 23, None)?;
        self.e
            .v(&frame, "setClipToOutline", "(Z)V", &[true.into()])?;
        Ok(frame)
    }
    pub fn layer(&self, p: &Obj, v: &Obj, h: i32) -> Result {
        self.e.v(
            p,
            "addView",
            "(Landroid/view/View;II)V",
            &[v.into(), FILL.into(), h.into()],
        )
    }
    pub fn scene(&self, p: &Obj, welcome: bool) -> Result {
        let motion = self.motion.entry() && self.motion_enabled;
        let height = if welcome { 780 } else { 360 };
        // Render one bitmap when motion is off. On launch the sky and buildings
        // stay still, with the sun rising behind them and birds crossing the light.
        let mut groups = vec![vec![0, 1, 2, 3]];
        if welcome {
            groups[0].extend([4, 5, 6, 7])
        }
        if motion {
            groups = groups[0].iter().map(|i| vec![*i]).collect()
        }
        for group in groups {
            self.e.frame(||{
            // Size independent transparent layers for the actual display.
            let width=if welcome{self.px(self.width.min(416)-if self.width<350{56}else{80}).clamp(384,900)}else{900};
            let b=bitmap(self.e,width,height*width/900)?;
            let a=pen(self.e,&b)?;
            if width!=900 {a.scale(width as f32/900.)?;}
            let img=self.widget("android/widget/ImageView")?;
            // A decorative MATCH_PARENT image must not dictate the height of
            // the wrap-content budget panel during the first Android measure pass.
            self.int(&b,"setDensity",4800)?;
            let mask=if welcome{
                "M55 0H845Q900 0 900 55V725Q900 780 845 780H55Q0 780 0 725V55Q0 0 55 0Z"
            }else{
                "M55 0H845Q900 0 900 55V305Q900 360 845 360H55Q0 360 0 305V55Q0 0 55 0Z"
            };
            if !motion||group[0]==0||group[0]==3{
                let shape=self.e.static_obj("androidx/core/graphics/PathParser","createPathFromPathData","(Ljava/lang/String;)Landroid/graphics/Path;",&[(&self.e.js(mask)?).into()])?;
                self.e.call(&a.canvas,"clipPath","(Landroid/graphics/Path;)Z",&[(&shape).into()])?;
            }
            for &k in &group{
                self.e.call(&a.canvas,"save","()I",&[])?;
                if welcome&&k<4{a.shift(0.,420.)?}
                match k{
                    0=>{
                        // Tonal bands, fine stars and a warm horizon.
                        a.rect(0.,-420.,900.,780.,0.,if self.dark{0x211956}else{0x4936ab})?;
                        a.dot(767.,188.,420.,if self.dark{0x322476}else{0x5941c9})?;
                        a.dot(767.,188.,302.,if self.dark{0x433089}else{0x7352d5})?;
                        a.dot(767.,188.,208.,if self.dark{0x6043ad}else{0xb36ccc})?;
                        for (x,y) in [(516.,49.),(853.,39.),(642.,30.),(129.,-254.),(406.,-332.),(754.,-253.),(205.,-53.),(823.,-90.)]{
                            a.path(&format!("M{x} {}l2 9 9 2 -9 2 -2 9 -2 -9 -9 -2 9 -2Z",y-11.),0xffedbf)?;
                        }
                        for i in 0..36{if !welcome && (i*173+51)%890<490{continue} a.dot(((i*173+51)%890) as f32,((i*217)%579-420) as f32,2.,0xd7cafa)?}
                    },
                    1=>{
                        a.dot(750.,121.,76.,0xffbc79)?;a.dot(750.,116.,66.,0xffe695)?;
                        if self.dark{a.dot(772.,93.,60.,0x6043ad)?;}
                    },
                    2=>{
                        a.path("M611 57Q628 52 639 65Q645 50 665 49Q647 56 640 77Q630 62 611 57Z M655 89Q670 84 679 95Q684 82 701 81Q686 87 680 104Q671 93 655 89Z M522 114Q535 112 540 119Q546 110 557 111Q546 114 541 126Q536 117 522 114Z",0x291f68)?;
                    },
                    3=>a.city()?,
                    4=>{a.shift(23.,5.)?;a.scale(0.84)?;a.wallet()?},
                    5=>a.coin(301.,159.,47.)?,
                    6=>a.coin(475.,94.,51.)?,
                    _=>a.coin(116.,377.,37.)?,
                }
                self.e.v(&a.canvas,"restore","()V",&[])?;
            }
            self.e.v(&img,"setImageBitmap","(Landroid/graphics/Bitmap;)V",&[(&b).into()])?;
            let fit=self.e.constant("android/widget/ImageView$ScaleType","FIT_XY","Landroid/widget/ImageView$ScaleType;")?.l()?;
            self.e.v(&img,"setScaleType","(Landroid/widget/ImageView$ScaleType;)V",&[(&fit).into()])?;
            if !welcome && crate::i18n::rtl(){
                self.e.v(&img,"setScaleX","(F)V",&[(-1f32).into()])?;
            }
            self.layer(p,&img,FILL)?;
            if motion{match group[0]{
                1=>self.rise(&img,69,0,1100)?,
                2=>self.drift(&img,-106,1420)?,
                4=>self.reveal(&img,60)?,
                5..=7=>{
                    let x=[301.,475.,116.][group[0]-5];
                    let width=self.px(self.width.min(416)-if self.width<350{56}else{80}) as f32;
                    self.e.v(&img,"setPivotX","(F)V",&[(width*x/900.).into()])?;
                    self.coin_drop(&img,(group[0]-5) as i64)?;
                },
                _=>{}
            }}
            Ok(())
        })?
        }
        Ok(())
    }
}
