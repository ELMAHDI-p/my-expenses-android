//! Android shortcuts, local reminders and device authentication.
use crate::{
    app::{profile, App},
    i18n::tr,
    model::*,
    planner::{Op, State},
    platform::{Env, Obj},
    Result,
};
use jni::JNIEnv;
use std::cell::Cell;
thread_local! { static MASK:Cell<bool>=const{Cell::new(false)}; }
pub fn masked() -> bool {
    MASK.get()
}
fn sdk(e: &Env) -> Result<i32> {
    Ok(e.constant("android/os/Build$VERSION", "SDK_INT", "I")?
        .i()?)
}
fn service<'a>(e: &Env<'a>, a: &Obj, key: &str) -> Result<Obj<'a>> {
    e.obj(
        a,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[(&e.js(key)?).into()],
    )
}
pub fn state(e: &Env, a: &Obj) -> Result<State> {
    let p = e.pref(a, "appearance")?;
    let pin = e.get(&p, "lock", "")? == "1";
    let private = e.get(&p, "mask", "")? == "1";
    MASK.set(private);
    Ok(State {
        pin,
        private,
        dynamic: e.get(&p, "dynamic", "")? == "1",
        reminders: e.get(&p, "reminders", "")? == "1",
        ..Default::default()
    })
}
pub fn settings(s: &mut App, e: &Env, a: &Obj, op: Op) -> Result {
    let (key, value) = match op {
        Op::Lock => {
            if !s.plan.pin
                && !e
                    .call(&service(e, a, "keyguard")?, "isDeviceSecure", "()Z", &[])?
                    .z()?
            {
                return Err("Set a device screen lock first.".into());
            }
            ("lock", !s.plan.pin)
        }
        Op::Dynamic => ("dynamic", !s.plan.dynamic),
        Op::Private => ("mask", !s.plan.private),
        Op::Notify => {
            if !s.plan.reminders && sdk(e)? >= 33 && !crate::alerts::permitted(e, a)? {
                e.request_notifications(a)?;
                return e.toast(a, "Allow notifications, then tap again.");
            }
            ("reminders", !s.plan.reminders)
        }
        _ => return Ok(()),
    };
    e.set(
        &e.pref(a, "appearance")?,
        &[(key, if value { "1" } else { "0" })],
        false,
    )?;
    match op {
        Op::Lock => {
            s.plan.pin = value;
            secure(e, a, value)?;
        }
        Op::Dynamic => s.plan.dynamic = value,
        Op::Private => {
            s.plan.private = value;
            MASK.set(value);
        }
        _ => {
            s.plan.reminders = value;
            alarm(e, a, value)?;
        }
    }
    refresh(e, a, s);
    Ok(())
}
pub fn secure(e: &Env, a: &Obj, on: bool) -> Result {
    let w = e.obj(a, "getWindow", "()Landroid/view/Window;", &[])?;
    e.v(
        &w,
        if on { "addFlags" } else { "clearFlags" },
        "(I)V",
        &[8192.into()],
    )
}
pub fn conceal(e: &Env, a: &Obj, on: bool) -> Result {
    e.v(
        &crate::view::find(e, a, 0x01020002)?,
        "setVisibility",
        "(I)V",
        &[if on { 4 } else { 0 }.into()],
    )
}
pub fn prompt(e: &Env, a: &Obj) -> Result<Option<jni::objects::GlobalRef>> {
    if sdk(e)? < 30 {
        let k = service(e, a, "keyguard")?;
        let i = e.obj(
            &k,
            "createConfirmDeviceCredentialIntent",
            "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/Intent;",
            &[
                (&e.js("My Expenses")?).into(),
                (&e.js(tr("Unlock"))?).into(),
            ],
        )?;
        if i.is_null() {
            return Err("Set a device screen lock first.".into());
        }
        e.launch(a, &i, 89)?;
        return Ok(None);
    }
    let b = e.make(
        "android/hardware/biometrics/BiometricPrompt$Builder",
        "(Landroid/content/Context;)V",
        &[a.into()],
    )?;
    e.v(
        &b,
        "setTitle",
        "(Ljava/lang/CharSequence;)Landroid/hardware/biometrics/BiometricPrompt$Builder;",
        &[(&e.js("My Expenses")?).into()],
    )?;
    e.v(
        &b,
        "setAllowedAuthenticators",
        "(I)Landroid/hardware/biometrics/BiometricPrompt$Builder;",
        &[0x80ffi32.into()],
    )?;
    let p = e.obj(
        &b,
        "build",
        "()Landroid/hardware/biometrics/BiometricPrompt;",
        &[],
    )?;
    let signal = e.make("android/os/CancellationSignal", "()V", &[])?;
    let ex = e.obj(
        a,
        "getMainExecutor",
        "()Ljava/util/concurrent/Executor;",
        &[],
    )?;
    let cb = e.make("app/myexpenses/Unlock", "()V", &[])?;
    e.v(&p,"authenticate","(Landroid/os/CancellationSignal;Ljava/util/concurrent/Executor;Landroid/hardware/biometrics/BiometricPrompt$AuthenticationCallback;)V",&[(&signal).into(),(&ex).into(),(&cb).into()])?;
    Ok(Some(e.global(&cb)?))
}
#[no_mangle]
pub extern "system" fn Java_app_myexpenses_Unlock_onAuthenticationSucceeded<'a>(
    env: JNIEnv<'a>,
    cb: Obj<'a>,
    _result: Obj<'a>,
) {
    crate::app::authenticated(&Env::new(env), &cb, true)
}
#[no_mangle]
pub extern "system" fn Java_app_myexpenses_Unlock_onAuthenticationError<'a>(
    env: JNIEnv<'a>,
    cb: Obj<'a>,
    _code: i32,
    _text: Obj<'a>,
) {
    crate::app::authenticated(&Env::new(env), &cb, false)
}
fn open<'a>(e: &Env<'a>, a: &Obj, action: &str) -> Result<Obj<'a>> {
    let i = e.make("android/content/Intent", "()V", &[])?;
    e.v(
        &i,
        "setClassName",
        "(Landroid/content/Context;Ljava/lang/String;)Landroid/content/Intent;",
        &[a.into(), (&e.js("app.myexpenses.MainActivity")?).into()],
    )?;
    e.v(
        &i,
        "setAction",
        "(Ljava/lang/String;)Landroid/content/Intent;",
        &[(&e.js(action)?).into()],
    )?;
    e.v(
        &i,
        "addFlags",
        "(I)Landroid/content/Intent;",
        &[0x34000000i32.into()],
    )?;
    Ok(i)
}
fn pending<'a>(e: &Env<'a>, a: &Obj, i: &Obj, receiver: bool) -> Result<Obj<'a>> {
    e.static_obj(
        "android/app/PendingIntent",
        if receiver {
            "getBroadcast"
        } else {
            "getActivity"
        },
        "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;",
        &[a.into(), 303.into(), i.into(), 0x04000000i32.into()],
    )
}
#[no_mangle]
pub extern "system" fn Java_app_myexpenses_ExpenseTile_onClick<'a>(env: JNIEnv<'a>, tile: Obj<'a>) {
    let e = Env::new(env);
    if (|| -> Result {
        let i = open(&e, &tile, "app.myexpenses.ADD")?;
        if sdk(&e)? >= 34 {
            let p = pending(&e, &tile, &i, false)?;
            e.v(
                &tile,
                "startActivityAndCollapse",
                "(Landroid/app/PendingIntent;)V",
                &[(&p).into()],
            )
        } else {
            e.v(
                &tile,
                "startActivityAndCollapse",
                "(Landroid/content/Intent;)V",
                &[(&i).into()],
            )
        }
    })()
    .is_err()
    {
        e.clear()
    }
}
fn active_book(e: &Env, a: &Obj) -> Result<Book> {
    let id = e.get(&e.pref(a, "drive")?, "active", "")?;
    if !id.is_empty() && !crate::drive::safe(&id) {
        return Err("Invalid profile.".into());
    }
    let dir =
        std::path::PathBuf::from(e.text(&e.obj(a, "getFilesDir", "()Ljava/io/File;", &[])?)?);
    let raw = read(&profile(&dir, &id))?;
    if raw.is_empty() {
        Ok(Book::default())
    } else {
        Book::parse(&raw)
    }
}
fn widget(e: &Env, a: &Obj, b: Option<&Book>) -> Result {
    let manager = e.static_obj(
        "android/appwidget/AppWidgetManager",
        "getInstance",
        "(Landroid/content/Context;)Landroid/appwidget/AppWidgetManager;",
        &[a.into()],
    )?;
    let component = e.make(
        "android/content/ComponentName",
        "(Landroid/content/Context;Ljava/lang/String;)V",
        &[a.into(), (&e.js("app.myexpenses.BalanceWidget")?).into()],
    )?;
    if !e.has_ids(e.obj(
        &manager,
        "getAppWidgetIds",
        "(Landroid/content/ComponentName;)[I",
        &[(&component).into()],
    )?)? {
        return Ok(());
    }
    let r = e.obj(a, "getResources", "()Landroid/content/res/Resources;", &[])?;
    let pkg = e.js("app.myexpenses")?;
    let id = |name: &str, kind: &str| -> Result<i32> {
        Ok(e.call(
            &r,
            "getIdentifier",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
            &[(&e.js(name)?).into(), (&e.js(kind)?).into(), (&pkg).into()],
        )?
        .i()?)
    };
    let ui = e.make(
        "android/widget/RemoteViews",
        "(Ljava/lang/String;I)V",
        &[(&pkg).into(), id("balance", "layout")?.into()],
    )?;
    let p = e.pref(a, "appearance")?;
    let hidden = e.get(&p, "lock", "")? == "1" || e.get(&p, "mask", "")? == "1";
    let data;
    let (balance, left) = if hidden {
        ("••••".into(), tr("Open app").to_string())
    } else {
        let book = if let Some(x) = b {
            x
        } else {
            data = active_book(e, a)?;
            &data
        };
        let d = e.date(now(), "yyyy-MM-dd")?.parse()?;
        (
            book.money(book.balances().into_iter().sum()),
            format!(
                "{}  {}",
                tr("Remaining"),
                book.money(book.budget_for(d) - total(book.in_month(d)))
            ),
        )
    };
    for (key, value) in [("widget_balance", balance), ("widget_left", left)] {
        e.v(
            &ui,
            "setTextViewText",
            "(ILjava/lang/CharSequence;)V",
            &[id(key, "id")?.into(), (&e.js(&value)?).into()],
        )?;
    }
    let i = open(e, a, "app.myexpenses.ADD")?;
    let pi = pending(e, a, &i, false)?;
    e.v(
        &ui,
        "setOnClickPendingIntent",
        "(ILandroid/app/PendingIntent;)V",
        &[id("widget_card", "id")?.into(), (&pi).into()],
    )?;
    e.v(
        &manager,
        "updateAppWidget",
        "(Landroid/content/ComponentName;Landroid/widget/RemoteViews;)V",
        &[(&component).into(), (&ui).into()],
    )
}
pub fn refresh(e: &Env, a: &Obj, s: &App) {
    if e.frame(|| widget(e, a, Some(&s.book))).is_err() {
        e.clear()
    }
}
#[no_mangle]
pub extern "system" fn Java_app_myexpenses_BalanceWidget_onUpdate<'a>(
    env: JNIEnv<'a>,
    _recv: Obj<'a>,
    ctx: Obj<'a>,
    _manager: Obj<'a>,
    _ids: Obj<'a>,
) {
    let e = Env::new(env);
    if crate::i18n::load(&e, &ctx)
        .and_then(|_| widget(&e, &ctx, None))
        .is_err()
    {
        e.clear()
    }
}
fn alarm(e: &Env, a: &Obj, on: bool) -> Result {
    let i = e.make("android/content/Intent", "()V", &[])?;
    e.v(
        &i,
        "setClassName",
        "(Landroid/content/Context;Ljava/lang/String;)Landroid/content/Intent;",
        &[a.into(), (&e.js("app.myexpenses.BillAlarm")?).into()],
    )?;
    let p = pending(e, a, &i, true)?;
    let svc = service(e, a, "alarm")?;
    if !on {
        return e.v(
            &svc,
            "cancel",
            "(Landroid/app/PendingIntent;)V",
            &[(&p).into()],
        );
    }
    e.v(
        &svc,
        "setInexactRepeating",
        "(IJJLandroid/app/PendingIntent;)V",
        &[
            1.into(),
            (now() as i64 + 60000).into(),
            86_400_000i64.into(),
            (&p).into(),
        ],
    )
}
#[no_mangle]
pub extern "system" fn Java_app_myexpenses_BillAlarm_onReceive<'a>(
    env: JNIEnv<'a>,
    _recv: Obj<'a>,
    ctx: Obj<'a>,
    intent: Obj<'a>,
) {
    let e = Env::new(env);
    if (|| -> Result {
        if e.get(&e.pref(&ctx, "appearance")?, "reminders", "")? != "1" {
            return Ok(());
        }
        let action = e.obj(&intent, "getAction", "()Ljava/lang/String;", &[])?;
        if !action.is_null() {
            return alarm(&e, &ctx, true);
        }
        crate::i18n::load(&e, &ctx)?;
        let today: Day = e.date(now(), "yyyy-MM-dd")?.parse()?;
        if active_book(&e, &ctx)?.ledger.rules.iter().any(|r| {
            r.kind != crate::finance::Repeat::Salary && r.next <= today + chrono::Duration::days(1)
        }) {
            crate::alerts::remind(&e, &ctx)?
        }
        Ok(())
    })()
    .is_err()
    {
        e.clear()
    }
}
