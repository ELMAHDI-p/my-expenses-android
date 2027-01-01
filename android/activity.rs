//! Generate the Android entry points. Only the JVM's mandatory constructor,
//! library load and calls to Activity.super are bytecode. Every event is native.
//! Run on the host before Gradle, independently of the Android target ABI.
use std::{env, fs, path::PathBuf};
fn word(buf: &mut Vec<u8>, n: u16) {
    buf.extend(n.to_be_bytes())
}
#[derive(Default)]
struct Pool(Vec<Vec<u8>>);
impl Pool {
    fn add(&mut self, b: Vec<u8>) -> u16 {
        self.0.push(b);
        self.0.len() as u16
    }
    fn text(&mut self, s: &str) -> u16 {
        assert!(s.is_ascii());
        let mut b = vec![1];
        word(&mut b, s.len() as u16);
        b.extend(s.as_bytes());
        self.add(b)
    }
    fn link(&mut self, kind: u8, a: u16, b: Option<u16>) -> u16 {
        let mut v = vec![kind];
        word(&mut v, a);
        if let Some(i) = b {
            word(&mut v, i)
        }
        self.add(v)
    }
    fn class(&mut self, s: &str) -> u16 {
        let i = self.text(s);
        self.link(7, i, None)
    }
    fn method(&mut self, owner: u16, n: u16, s: u16) -> u16 {
        let t = self.link(12, n, Some(s));
        self.link(10, owner, Some(t))
    }
}
fn main() -> std::io::Result<()> {
    for kind in 0..6 {generate(kind)?;}
    Ok(())
}
fn generate(kind: i32) -> std::io::Result<()> {
    let mut p = Pool::default();
    let (name, base) = match kind {
        1=>("UpdateJob","android/app/job/JobService"),
        2=>("BalanceWidget","android/appwidget/AppWidgetProvider"),
        3=>("ExpenseTile","android/service/quicksettings/TileService"),
        4=>("Unlock","android/hardware/biometrics/BiometricPrompt$AuthenticationCallback"),
        5=>("BillAlarm","android/content/BroadcastReceiver"),
        _=>("MainActivity","android/app/Activity"),
    };
    let this = p.class(&format!("app/myexpenses/{name}"));
    let parent = p.class(base);
    let interfaces = if kind>=2 {vec![]} else if kind==1 {
        vec![p.class("java/lang/Runnable")]
    } else {
        vec![
            p.class("android/view/View$OnClickListener"),
            p.class("java/lang/Runnable"),
            p.class("android/animation/Animator$AnimatorListener"),
            p.class("android/view/View$OnLayoutChangeListener"),
            p.class("android/view/View$OnTouchListener"),
            p.class("com/google/android/gms/tasks/OnCompleteListener"),
        ]
    };
    let code = p.text("Code");
    let void = p.text("()V");
    let mut methods = vec![];
    let mut add = |flags: u16, n: u16, s: u16, locals: u16, body: &[u8]| {
        let mut m = vec![];
        for i in [flags, n, s, (!body.is_empty()) as u16] {
            word(&mut m, i)
        }
        if !body.is_empty() {
            word(&mut m, code);
            m.extend((12 + body.len() as u32).to_be_bytes());
            word(&mut m, 2);
            word(&mut m, locals);
            m.extend((body.len() as u32).to_be_bytes());
            m.extend(body);
            m.extend([0; 4]);
        }
        methods.push(m)
    };
    let lib = p.text("expenses");
    let index = p.link(8, lib, None);
    let system = p.class("java/lang/System");
    let load = p.text("loadLibrary");
    let sig = p.text("(Ljava/lang/String;)V");
    let [h, l] = p.method(system, load, sig).to_be_bytes();
    add(
        8,
        p.text("<clinit>"),
        void,
        0,
        &[0x13, 0, index as u8, 0xb8, h, l, 0xb1],
    );
    let init = p.text("<init>");
    let [h, l] = p.method(parent, init, void).to_be_bytes();
    add(1, init, void, 1, &[0x2a, 0xb7, h, l, 0xb1]);
    if kind==2{
        add(0x101,p.text("onUpdate"),p.text("(Landroid/content/Context;Landroid/appwidget/AppWidgetManager;[I)V"),4,&[]);
    }else if kind==3{
        add(0x101,p.text("onClick"),void,1,&[]);
    }else if kind==4{
        add(0x101,p.text("onAuthenticationSucceeded"),p.text("(Landroid/hardware/biometrics/BiometricPrompt$AuthenticationResult;)V"),2,&[]);
        add(0x101,p.text("onAuthenticationError"),p.text("(ILjava/lang/CharSequence;)V"),3,&[]);
    }else if kind==5{
        add(0x101,p.text("onReceive"),p.text("(Landroid/content/Context;Landroid/content/Intent;)V"),3,&[]);
    }else if kind==1 {
        add(0x101, p.text("run"), void, 0, &[]);
        let params = p.text("(Landroid/app/job/JobParameters;)Z");
        for method in ["onStartJob", "onStopJob"] {
            add(0x101, p.text(method), params, 0, &[]);
        }
    } else {
        for (name, signature, event) in [
            ("onCreate", "(Landroid/os/Bundle;)V", "created"),
            ("onResume", "()V", "resumed"),
            ("onPause", "()V", "paused"),
            ("onUserLeaveHint", "()V", "leaving"),
            ("onStop", "()V", "stopped"),
            ("onDestroy", "()V", "destroyed"),
            (
                "onConfigurationChanged",
                "(Landroid/content/res/Configuration;)V",
                "configured",
            ),
        ] {
            let n = p.text(name);
            let s = p.text(signature);
            let e = p.text(event);
            // Pass savedInstanceState through to distinguish a restored task from a launch.
            let created = name == "onCreate";
            let event_signature = if created { s } else { void };
            add(0x101, e, event_signature, 0, &[]);
            let [a, b] = p.method(parent, n, s).to_be_bytes();
            let [c, d] = p.method(this, e, event_signature).to_be_bytes();
            let arg = signature != "()V";
            let mut body = vec![0x2a];
            if arg {
                body.push(0x2b)
            }
            body.extend([0xb7, a, b, 0x2a]);
            if created {
                body.push(0x2b);
            }
            body.extend([0xb6, c, d, 0xb1]);
            add(1, n, s, 1 + arg as u16, &body)
        }
        for name in ["onAnimationStart", "onAnimationCancel", "onAnimationRepeat"] {
            add(
                1,
                p.text(name),
                p.text("(Landroid/animation/Animator;)V"),
                2,
                &[0xb1],
            );
        }
        for (name, s) in [
            ("onAnimationEnd", "(Landroid/animation/Animator;)V"),
            ("onNewIntent", "(Landroid/content/Intent;)V"),
            ("onClick", "(Landroid/view/View;)V"),
            ("onActivityResult", "(IILandroid/content/Intent;)V"),
            ("onRequestPermissionsResult", "(I[Ljava/lang/String;[I)V"),
            ("onBackPressed", "()V"),
            ("onLayoutChange", "(Landroid/view/View;IIIIIIII)V"),
            (
                "onTouch",
                "(Landroid/view/View;Landroid/view/MotionEvent;)Z",
            ),
            ("run", "()V"),
            ("onComplete", "(Lcom/google/android/gms/tasks/Task;)V"),
        ] {
            add(0x101, p.text(name), p.text(s), 0, &[])
        }
    }
    let mut out = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52];
    word(&mut out, 1 + p.0.len() as u16);
    for c in p.0 {
        out.extend(c)
    }
    for i in [0x31, this, parent, interfaces.len() as u16] {
        word(&mut out, i)
    }
    for i in interfaces {
        word(&mut out, i)
    }
    word(&mut out, 0);
    word(&mut out, methods.len() as u16);
    for m in methods {
        out.extend(m)
    }
    word(&mut out, 0);
    let dir = PathBuf::from(env::args_os().nth(1).expect("classes output directory"))
        .join("app/myexpenses");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(format!("{name}.class")), out)
}
