//! Hand-drawn vector paths in 24-unit icon space and a 900-unit Atlas skyline.
//! The sun, flock, buildings, wallet and coins are separate Android views.
use crate::{model::Category, paint::Pen, platform::*, view::*, Result};

const TAG: &str = "M3 4H12L21 13L13 21L3 11Z M7 7L8 8";
pub fn symbol(c: &Category) -> &'static str {
    let name = c.name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|s| name.contains(s));
    if has(&["bread", "pain", "bakery"]) {
        "M5 20V11C0 10 1 4 7 4H17C23 4 24 10 19 11V20Z M8 4L10 9M13 4L15 9"
    } else if has(&["veget", "légume", "legume"]) {
        "M3 21Q4 14 9 8C12 5 19 11 16 15Q11 20 3 21Z M14 8Q12 2 16 2L17 7Q20 2 22 5L18 9Q24 9 21 12L17 11 M7 12L10 14M12 17L11 16"
    } else if has(&["fruit", "apple"]) {
        "M12 8C6 4 1 9 5 17Q8 23 12 20Q16 23 19 17C23 9 18 4 12 8Z M12 8Q11 3 8 3 M13 6Q13 2 18 2Q18 6 13 6Z"
    } else if has(&["meat", "fish", "viande", "poisson", "poulet"]) {
        "M8 12Q14 3 22 12Q14 21 8 12L3 17V7L8 12 M16 8Q13 12 16 16 M18 12H18.2 M10 10L9 6L15 7"
    } else if has(&["grocer", "épicer", "shop", "market", "supermarch"]) {
        "M3 10H21L19 20H5Z M7 10L10 4 M17 10L14 4 M9 13V17 M15 13V17"
    } else if has(&["rent", "loyer", "home", "maison"]) {
        "M2 11L12 3L22 11M5 9V21H10V14H14V21H19V9"
    } else if has(&["trans", "taxi", "bus", "travel", "voyage"]) {
        "M4 16V6Q4 3 8 3H16Q20 3 20 6V16Q20 19 17 19H7Q4 19 4 16Z M4 11H20 M8 15H8.2 M16 15H16.2 M7 19L6 21 M17 19L18 21 M8 6H16"
    } else if has(&["phone", "internet", "télé", "tel", "mobile"]) {
        "M8 2H16Q18 2 18 4V20Q18 22 16 22H8Q6 22 6 20V4Q6 2 8 2Z M10 5H14M11 19H13"
    } else if has(&["coffee", "café", "cafe", "tea"]) {
        "M3 9H17V15Q17 20 12 20H8Q3 20 3 15Z M17 10Q25 9 21 15Q20 16 17 16 M7 3L8 6 M12 3L13 6"
    } else if has(&["health", "santé", "pharma", "médec"]) {
        "M8 3H16V8H21V16H16V21H8V16H3V8H8Z"
    } else {
        TAG
    }
}
pub const ADD: &str = "M5 3H18Q21 3 21 6V18Q21 21 18 21H6Q3 21 3 18V6Q3 3 5 3Z M12 8V16 M8 12H16";
pub const STATS: &str = "M3 21H21 M5 17V11 M12 17V3 M19 17V7";
pub const CLOCK: &str = "M3 10C5 0 21 1 21 12C21 22 7 25 3 15M2 5V10H7M12 7V12L16 14";
pub const CLOUD: &str =
    "M7 19H6C0 19 0 11 5 10C6 2 18 2 19 11C24 12 23 19 18 19H17 M9 14L12 11L15 14M12 11V21";
pub const THEME: &str = "M20 15A9 9 0 1 1 9 4Q7 17 20 15Z M17 2V9 M13.5 5.5H20.5";
pub const BIN: &str = "M3 6H21 M9 6V3H15V6 M6 6L7 21H17L18 6 M10 10V17 M14 10V17";
pub const CAL: &str = "M4 5H20V21H4Z M8 3V7 M16 3V7 M4 10H20 M8 14H9 M14 14H15 M8 17H9";
pub const PEN: &str = "M4 16L16 4Q18 2 20 4Q22 6 20 8L8 20L3 21Z M14 6L18 10";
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
        self.e.frame(||{
            let b=bitmap(self.e,84,84)?;
            let a=pen(self.e,&b)?;
            a.scale(3.5)?;a.stroke()?;a.path(d,fg)?;
            let res=self.e.obj(self.a,"getResources","()Landroid/content/res/Resources;",&[])?;
            let img=self.e.make("android/graphics/drawable/BitmapDrawable","(Landroid/content/res/Resources;Landroid/graphics/Bitmap;)V",&[(&res).into(),(&b).into()])?;
            let n=self.px(size);
            self.e.v(&img,"setBounds","(IIII)V",&[0.into(),0.into(),n.into(),n.into()])?;
            let nil=Obj::null();
            let l=if above{&nil}else{&img};let t=if above{&img}else{&nil};
            let sig="(Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;Landroid/graphics/drawable/Drawable;)V";
            self.e.v(v,"setCompoundDrawables",sig,&[l.into(),t.into(),(&nil).into(),(&nil).into()])?;
            self.int(v,"setCompoundDrawablePadding",self.px(if above{4}else{7}))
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
