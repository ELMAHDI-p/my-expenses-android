//! Native, one-shot motion. Android owns the timing and system duration scale.
//! Each animation belongs to its view. No timers share the Drive work queue.
use crate::{platform::*, view::Ui, Result};
#[derive(Copy, Clone, PartialEq, Default)]
pub enum Motion {
    #[default]
    Still,
    Launch,
    Page,
    Tab(i32),
    Month(i32),
    Chart,
    Saved,
    Reveal,
}
impl Motion {
    pub fn entry(self) -> bool {
        matches!(self, Self::Launch | Self::Tab(_) | Self::Page)
    }
}
impl Ui<'_, '_> {
    pub(crate) fn tween(&self, v: &Obj, key: &str, values: &[f32], delay: i64, ms: i64) -> Result {
        self.animate_property(v, key, values, delay, ms, false)
    }
    pub(crate) fn resize_dialog(&self, cover: &Obj) -> Result {
        if !self.motion_enabled {
            return Ok(());
        }
        let bounds = self.e.make("android/transition/ChangeBounds", "()V", &[])?;
        self.e.v(
            &bounds,
            "setDuration",
            "(J)Landroid/transition/Transition;",
            &[215i64.into()],
        )?;
        self.e.v(
            &bounds,
            "addTarget",
            "(I)Landroid/transition/Transition;",
            &[crate::modal::PANEL.into()],
        )?;
        self.e.begin_transition(cover, &bounds)
    }
    pub(crate) fn fade_intro(&self, v: &Obj) -> Result {
        self.animate_property(v, "alpha", &[1., 0.], 1490, 410, true)
    }
    pub(crate) fn fade_out(&self, v: &Obj) -> Result {
        let alpha = self.e.call(v, "getAlpha", "()F", &[])?.f()?;
        if !self.motion_enabled || alpha <= 0.01 {
            return crate::view::dismiss(self.e, v);
        }
        self.animate_property(v, "alpha", &[alpha, 0.], 0, 145, true)
    }
    fn animate_property(
        &self,
        v: &Obj,
        key: &str,
        values: &[f32],
        delay: i64,
        ms: i64,
        remove_at_end: bool,
    ) -> Result {
        if !self.motion_enabled {
            return Ok(());
        }
        self.e.frame(|| {
            let mut setter = String::from("set");
            setter.push_str(&key[..1].to_uppercase());
            setter.push_str(&key[1..]);
            let a = self.e.static_obj(
                "android/animation/ObjectAnimator",
                "ofFloat",
                "(Ljava/lang/Object;Ljava/lang/String;[F)Landroid/animation/ObjectAnimator;",
                &[
                    v.into(),
                    (&self.e.js(key)?).into(),
                    (&self.e.floats(values)?).into(),
                ],
            )?;
            if remove_at_end {
                self.e.v(
                    &a,
                    "addListener",
                    "(Landroid/animation/Animator$AnimatorListener;)V",
                    &[self.a.into()],
                )?;
            }
            self.e.v(&a, "setAutoCancel", "(Z)V", &[true.into()])?;
            self.e.v(
                &a,
                "setDuration",
                "(J)Landroid/animation/ObjectAnimator;",
                &[ms.into()],
            )?;
            self.e.v(&a, "setStartDelay", "(J)V", &[delay.into()])?;
            let curve = if values.len() == 2 {
                "android/view/animation/DecelerateInterpolator"
            } else {
                "android/view/animation/AccelerateDecelerateInterpolator"
            };
            let ease = self.e.make(curve, "()V", &[])?;
            self.e.v(
                &a,
                "setInterpolator",
                "(Landroid/animation/TimeInterpolator;)V",
                &[(&ease).into()],
            )?;
            self.e.v(v, &setter, "(F)V", &[values[0].into()])?;
            self.e.v(&a, "start", "()V", &[])
        })
    }
    pub fn pop(&self, v: &Obj) -> Result {
        for prop in ["scaleX", "scaleY"] {
            self.tween(v, prop, &[0.87, 1.047, 1.0], 0, 270)?
        }
        Ok(())
    }
    pub fn reveal(&self, v: &Obj, delay: i64) -> Result {
        self.tween(v, "alpha", &[0., 1.], delay, 290)?;
        self.tween(v, "translationY", &[self.px(24) as f32, 0.], delay, 400)
    }
    pub fn rise(&self, v: &Obj, from: i32, start: i64, ms: i64) -> Result {
        self.tween(v, "translationY", &[self.px(from) as f32, 0.], start, ms)
    }
    pub fn drift(&self, v: &Obj, offset: i32, ms: i64) -> Result {
        self.tween(
            v,
            "translationX",
            &[(offset.signum() * self.px(offset.abs())) as f32, 0.],
            0,
            ms,
        )
    }
    pub fn coin_drop(&self, v: &Obj, i: i64) -> Result {
        let d = 300 + i * 160;
        self.tween(v, "alpha", &[0., 1.], d, 120)?;
        self.tween(
            v,
            "translationY",
            &[
                -(self.px(84) as f32),
                -(self.px(62) as f32),
                self.px(3) as f32,
                0.,
            ],
            d,
            610,
        )?;
        self.tween(v, "scaleX", &[0.8, 0.14, 1., 0.18, 1.], d, 580)
    }
    pub fn grow(&self, v: &Obj, vertical: bool) -> Result {
        let (key, pivot) = if vertical {
            ("scaleY", "setPivotY")
        } else {
            ("scaleX", "setPivotX")
        };
        self.e.v(
            v,
            pivot,
            "(F)V",
            &[(if vertical {
                self.px((if self.width > 680 {
                    650
                } else {
                    self.width - 24
                }) - 28) as f32
                    * 303.
                    / 900.
            } else {
                0.
            })
            .into()],
        )?;
        self.tween(v, key, &[0.04, 1.], 65, 490)
    }
    pub fn transition(&self, body: &Obj) -> Result {
        match self.motion {
            Motion::Tab(step) => {
                self.drift(body, step * 44, 305)?;
                self.tween(body, "alpha", &[0.42, 1.], 0, 220)
            }
            Motion::Page => self.reveal(body, 0),
            _ => Ok(()),
        }
    }
    pub fn month_change(&self, v: &Obj) -> Result {
        if let Motion::Month(direction) = self.motion {
            self.drift(v, direction * 9, 195)?;
            self.tween(v, "alpha", &[0.35, 1.], 0, 185)?;
        }
        Ok(())
    }
    pub fn receipt(&self, label: &Obj, done: &Obj) -> Result {
        self.tween(label, "alpha", &[0., 1.], 1170, 220)?;
        self.tween(done, "alpha", &[0., 1., 1., 1., 1., 1., 0.], 0, 1190)?;
        self.pop(done)
    }
    pub fn confirmed(&self, v: &Obj) -> Result {
        self.tween(v, "translationY", &[-(self.px(16) as f32), 0.], 0, 275)?;
        self.tween(v, "alpha", &[0., 1.], 0, 220)
    }
}
