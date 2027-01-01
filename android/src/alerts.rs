//! Android delivery of an optional update alert. Works without a signed-in profile.
use crate::{
    platform::{Env, Obj},
    updates::{self, Release},
    Result,
};
use jni::JNIEnv;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

const CHANNEL: &str = "app_updates";
const JOB: i32 = 262;
pub static FOREGROUND: AtomicBool = AtomicBool::new(false);

fn sdk(e: &Env) -> Result<i32> {
    Ok(e.constant("android/os/Build$VERSION", "SDK_INT", "I")?
        .i()?)
}
fn service<'l>(e: &Env<'l>, ctx: &Obj, key: &str) -> Result<Obj<'l>> {
    e.obj(
        ctx,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[(&e.js(key)?).into()],
    )
}
pub(crate) fn permitted(e: &Env, ctx: &Obj) -> Result<bool> {
    Ok(sdk(e)? < 33
        || e.call(
            ctx,
            "checkSelfPermission",
            "(Ljava/lang/String;)I",
            &[(&e.js("android.permission.POST_NOTIFICATIONS")?).into()],
        )?
        .i()?
            == 0)
}
pub fn enabled(e: &Env, ctx: &Obj) -> Result<bool> {
    if !permitted(e, ctx)? {
        return Ok(false);
    }
    let manager = service(e, ctx, "notification")?;
    if !e
        .call(&manager, "areNotificationsEnabled", "()Z", &[])?
        .z()?
    {
        return Ok(false);
    }
    if sdk(e)? >= 26 {
        let channel = e.obj(
            &manager,
            "getNotificationChannel",
            "(Ljava/lang/String;)Landroid/app/NotificationChannel;",
            &[(&e.js(CHANNEL)?).into()],
        )?;
        if !channel.is_null() && e.call(&channel, "getImportance", "()I", &[])?.i()? == 0 {
            return Ok(false);
        }
    }
    Ok(true)
}

fn channel(e: &Env, manager: &Obj) -> Result {
    make_channel(e, manager, CHANNEL, "App updates")
}
fn make_channel(e: &Env, manager: &Obj, key: &str, label: &str) -> Result {
    if sdk(e)? >= 26 {
        let info = e.make(
            "android/app/NotificationChannel",
            "(Ljava/lang/String;Ljava/lang/CharSequence;I)V",
            &[
                (&e.js(key)?).into(),
                (&e.js(crate::i18n::tr(label))?).into(),
                3.into(),
            ],
        )?;
        e.v(
            manager,
            "createNotificationChannel",
            "(Landroid/app/NotificationChannel;)V",
            &[(&info).into()],
        )?;
    }
    Ok(())
}

pub fn settings(e: &Env, a: &Obj) -> Result {
    let p = e.pref(a, "updates")?;
    if !permitted(e, a)? && e.get(&p, "asked", "")? != "yes" {
        e.request_notifications(a)?;
        return e.set(&p, &[("asked", "yes")], false);
    }
    let intent = if sdk(e)? >= 26 {
        channel(e, &service(e, a, "notification")?)?;
        let action = if enabled(e, a)? {
            "android.settings.CHANNEL_NOTIFICATION_SETTINGS"
        } else {
            "android.settings.APP_NOTIFICATION_SETTINGS"
        };
        let i = e.make(
            "android/content/Intent",
            "(Ljava/lang/String;)V",
            &[(&e.js(action)?).into()],
        )?;
        for (key, value) in [
            ("android.provider.extra.APP_PACKAGE", "app.myexpenses"),
            ("android.provider.extra.CHANNEL_ID", CHANNEL),
        ] {
            e.v(
                &i,
                "putExtra",
                "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
                &[(&e.js(key)?).into(), (&e.js(value)?).into()],
            )?;
        }
        i
    } else {
        let i = e.link_intent("package:app.myexpenses")?;
        e.v(
            &i,
            "setAction",
            "(Ljava/lang/String;)Landroid/content/Intent;",
            &[(&e.js("android.settings.APPLICATION_DETAILS_SETTINGS")?).into()],
        )?;
        i
    };
    e.v(
        a,
        "startActivity",
        "(Landroid/content/Intent;)V",
        &[(&intent).into()],
    )
}

pub fn schedule(e: &Env, ctx: &Obj) -> Result {
    let scheduler = service(e, ctx, "jobscheduler")?;
    let job = e.obj(
        &scheduler,
        "getPendingJob",
        "(I)Landroid/app/job/JobInfo;",
        &[JOB.into()],
    )?;
    if !enabled(e, ctx)? {
        if !job.is_null() {
            e.v(&scheduler, "cancel", "(I)V", &[JOB.into()])?;
        }
        return Ok(());
    }
    if !job.is_null() {
        return Ok(());
    }
    channel(e, &service(e, ctx, "notification")?)?;
    let component = e.make(
        "android/content/ComponentName",
        "(Landroid/content/Context;Ljava/lang/String;)V",
        &[ctx.into(), (&e.js("app.myexpenses.UpdateJob")?).into()],
    )?;
    let b = e.make(
        "android/app/job/JobInfo$Builder",
        "(ILandroid/content/ComponentName;)V",
        &[JOB.into(), (&component).into()],
    )?;
    e.v(
        &b,
        "setRequiredNetworkType",
        "(I)Landroid/app/job/JobInfo$Builder;",
        &[1.into()],
    )?;
    e.v(
        &b,
        "setPeriodic",
        "(J)Landroid/app/job/JobInfo$Builder;",
        &[86_400_000i64.into()],
    )?;
    e.v(
        &b,
        "setPersisted",
        "(Z)Landroid/app/job/JobInfo$Builder;",
        &[true.into()],
    )?;
    let info = e.obj(&b, "build", "()Landroid/app/job/JobInfo;", &[])?;
    e.v(
        &scheduler,
        "schedule",
        "(Landroid/app/job/JobInfo;)I",
        &[(&info).into()],
    )
}

fn post(e: &Env, ctx: &Obj, r: &Release) -> Result {
    let title = crate::i18n::phrase("My Expenses {} is available", &[&r.version]);
    notify(
        e,
        ctx,
        false,
        &title,
        "Open My Expenses to download this update.",
    )
}
pub fn remind(e: &Env, ctx: &Obj) -> Result {
    if !permitted(e, ctx)? {
        return Ok(());
    }
    notify(
        e,
        ctx,
        true,
        crate::i18n::tr("Bills & repeats"),
        "A payment is due soon. Open My Expenses to review it.",
    )
}
fn notify(e: &Env, ctx: &Obj, bill: bool, title: &str, message: &str) -> Result {
    let manager = service(e, ctx, "notification")?;
    let key = if bill { "bills" } else { CHANNEL };
    make_channel(
        e,
        &manager,
        key,
        if bill {
            "Bills & repeats"
        } else {
            "App updates"
        },
    )?;
    let builder = if sdk(e)? >= 26 {
        e.make(
            "android/app/Notification$Builder",
            "(Landroid/content/Context;Ljava/lang/String;)V",
            &[ctx.into(), (&e.js(key)?).into()],
        )?
    } else {
        e.make(
            "android/app/Notification$Builder",
            "(Landroid/content/Context;)V",
            &[ctx.into()],
        )?
    };
    let pending = |code: i32| {
        let intent = e.make("android/content/Intent", "()V", &[])?;
        e.v(
            &intent,
            "setClassName",
            "(Landroid/content/Context;Ljava/lang/String;)Landroid/content/Intent;",
            &[ctx.into(), (&e.js("app.myexpenses.MainActivity")?).into()],
        )?;
        e.v(
            &intent,
            "setAction",
            "(Ljava/lang/String;)Landroid/content/Intent;",
            &[(&e.js(if bill {
                "app.myexpenses.BILLS"
            } else {
                "app.myexpenses.UPDATES"
            })?)
                .into()],
        )?;
        e.v(
            &intent,
            "addFlags",
            "(I)Landroid/content/Intent;",
            &[0x30000000i32.into()],
        )?;
        e.static_obj(
            "android/app/PendingIntent",
            "getActivity",
            "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;",
            &[
                ctx.into(),
                code.into(),
                (&intent).into(),
                0x04000000i32.into(),
            ],
        ) // FLAG_IMMUTABLE
    };
    let icon = e
        .constant(
            "android/R$drawable",
            if bill {
                "ic_dialog_info"
            } else {
                "stat_sys_download_done"
            },
            "I",
        )?
        .i()?;
    e.v(
        &builder,
        "setSmallIcon",
        "(I)Landroid/app/Notification$Builder;",
        &[icon.into()],
    )?;
    e.v(
        &builder,
        "setColor",
        "(I)Landroid/app/Notification$Builder;",
        &[crate::view::argb(crate::view::PURPLE).into()],
    )?;

    for (method, text) in [
        ("setContentTitle", title),
        ("setContentText", crate::i18n::tr(message)),
    ] {
        e.v(
            &builder,
            method,
            "(Ljava/lang/CharSequence;)Landroid/app/Notification$Builder;",
            &[(&e.js(text)?).into()],
        )?;
    }
    e.v(
        &builder,
        "setAutoCancel",
        "(Z)Landroid/app/Notification$Builder;",
        &[true.into()],
    )?;
    e.v(
        &builder,
        "setContentIntent",
        "(Landroid/app/PendingIntent;)Landroid/app/Notification$Builder;",
        &[(&pending(1)?).into()],
    )?;
    e.v(
        &builder,
        "addAction",
        "(ILjava/lang/CharSequence;Landroid/app/PendingIntent;)Landroid/app/Notification$Builder;",
        &[
            icon.into(),
            (&e.js(crate::i18n::tr(if bill {
                "Open app"
            } else {
                "View update"
            }))?)
                .into(),
            (&pending(2)?).into(),
        ],
    )?;
    let notification = e.obj(&builder, "build", "()Landroid/app/Notification;", &[])?;
    e.v(
        &manager,
        "notify",
        "(ILandroid/app/Notification;)V",
        &[
            (if bill { 303 } else { JOB }).into(),
            (&notification).into(),
        ],
    )
}

// JobService lifecycle callbacks and notification delivery run on Android's
// main looper. Only fetching public release metadata runs on the worker.
// Dropping the receiver on stop invalidates any outstanding result.
struct Pending {
    service: jni::objects::GlobalRef,
    args: jni::objects::GlobalRef,
    inbox: std::sync::mpsc::Receiver<Option<Release>>,
}
thread_local! { static PENDING: std::cell::RefCell<Option<Pending>>=const{std::cell::RefCell::new(None)}; }

fn start(e: &Env, job: &Obj, params: &Obj) -> Result<bool> {
    crate::i18n::load(e, job)?;
    if FOREGROUND.load(SeqCst) || !enabled(e, job)? {
        return Ok(false);
    }
    let vm = e.vm()?;
    let owner = e.global(job)?;
    let args = e.global(params)?;
    let main = e.static_obj(
        "android/os/Looper",
        "getMainLooper",
        "()Landroid/os/Looper;",
        &[],
    )?;
    let handler = e.global(&e.make(
        "android/os/Handler",
        "(Landroid/os/Looper;)V",
        &[(&main).into()],
    )?)?;
    let (tx, inbox) = std::sync::mpsc::channel();
    let service = owner.clone();
    std::thread::Builder::new()
        .name("update-notification".into())
        .spawn(move || {
            let Ok(_attached) = vm.attach_current_thread() else {
                return;
            };
            let Ok(env) = vm.get_env() else { return };
            let j = Env::new(env);
            let result = updates::check(&j, owner.as_obj(), false).unwrap_or_else(|_| {
                j.clear();
                None
            });
            if tx.send(result).is_ok()
                && j.v(
                    handler.as_obj(),
                    "post",
                    "(Ljava/lang/Runnable;)Z",
                    &[owner.as_obj().into()],
                )
                .is_err()
            {
                j.clear();
            }
        })?;
    PENDING.with(|p| {
        p.replace(Some(Pending {
            service,
            args,
            inbox,
        }))
    });
    Ok(true)
}

fn finish(e: &Env, job: &Obj) -> Result {
    PENDING.with(|p| -> Result {
        let Some(saved) = p.take() else { return Ok(()) };
        if !e.same(job, saved.service.as_obj()) {
            p.replace(Some(saved));
            return Ok(());
        }
        let release = match saved.inbox.try_recv() {
            Ok(v) => v,
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                p.replace(Some(saved));
                return Ok(());
            }
            Err(_) => None,
        };
        let deliver = || -> Result {
            if let Some(r) = release {
                if !FOREGROUND.load(SeqCst) && enabled(e, job)? && updates::unseen(e, job, &r)? {
                    post(e, job, &r)?;
                    updates::seen(e, job, &r)?;
                }
            }
            Ok(())
        };
        if deliver().is_err() {
            e.clear();
        }
        e.v(
            job,
            "jobFinished",
            "(Landroid/app/job/JobParameters;Z)V",
            &[saved.args.as_obj().into(), false.into()],
        )
    })
}

#[no_mangle]
pub extern "system" fn Java_app_myexpenses_UpdateJob_onStartJob<'l>(
    env: JNIEnv<'l>,
    job: Obj<'l>,
    params: Obj<'l>,
) -> u8 {
    let e = Env::new(env);
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| start(&e, &job, &params)));
    if let Ok(Ok(value)) = result {
        value as u8
    } else {
        e.clear();
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_app_myexpenses_UpdateJob_run<'l>(env: JNIEnv<'l>, job: Obj<'l>) {
    let e = Env::new(env);
    if !matches!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| finish(&e, &job))),
        Ok(Ok(()))
    ) {
        e.clear();
    }
}

#[no_mangle]
pub extern "system" fn Java_app_myexpenses_UpdateJob_onStopJob(
    _: JNIEnv,
    _job: Obj,
    _params: Obj,
) -> u8 {
    PENDING.with(|p| p.take());
    0
}
