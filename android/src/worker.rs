//! UI work is signalled independently of Drive's delayed sync handler.
use crate::{
    platform::{Env, Obj},
    Result,
};
use std::sync::mpsc::{channel, Receiver};
pub fn spawn<T: Send + 'static>(
    e: &Env,
    a: &Obj,
    name: &str,
    work: impl FnOnce(&Env, &Obj, &dyn Fn(T) -> bool) -> Result + Send + 'static,
    failure: T,
) -> Result<Receiver<T>> {
    let vm = e.vm()?;
    let activity = e.global(a)?;
    let ctx = e.global(&e.obj(
        a,
        "getApplicationContext",
        "()Landroid/content/Context;",
        &[],
    )?)?;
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
    let (send, rx) = channel();
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            let Ok(_guard) = vm.attach_current_thread() else {
                return;
            };
            let Ok(env) = vm.get_env() else { return };
            let j = Env::new(env);
            let emit = |t| {
                send.send(t).is_ok()
                    && j.v(
                        handler.as_obj(),
                        "post",
                        "(Ljava/lang/Runnable;)Z",
                        &[activity.as_obj().into()],
                    )
                    .is_ok()
            };
            if work(&j, ctx.as_obj(), &emit).is_err() {
                j.clear();
                emit(failure);
                j.clear()
            }
        })?;
    Ok(rx)
}
