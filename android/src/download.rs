//! Download only an exact public GitHub release. Android owns installation.
use crate::{
    platform::{Env, Obj},
    updates::Release,
    view::*,
    worker, Result,
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::Receiver,
        Arc,
    },
};

const PROGRESS: i32 = 201;
const PERCENT: i32 = 202;
const PACKAGE: &str = "app.myexpenses";
enum Notice {
    Progress(i32),
    Ready(PathBuf),
    Failed,
}
#[derive(Default)]
pub struct Download {
    rx: Option<Receiver<Notice>>,
    stop: Arc<AtomicBool>,
    percent: i32,
    file: Option<PathBuf>,
    failed: bool,
    pub permission: bool,
}
impl Drop for Download {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed)
    }
}
impl Download {
    pub fn active(&self) -> bool {
        self.rx.is_some()
    }
    pub fn ready(&self) -> bool {
        self.file.is_some()
    }
    pub fn restore(&mut self, file: Option<PathBuf>) {
        if self.file != file {
            *self = Self::default();
            self.file = file;
        }
    }
    pub fn begin(&mut self, e: &Env, a: &Obj, r: &Release) -> Result {
        if self.active() {
            return Ok(());
        }
        *self = Self::default();
        let r = r.clone();
        let stop = self.stop.clone();
        self.rx = Some(worker::spawn(
            e,
            a,
            "apk-transfer",
            move |j, ctx, emit| {
                let dir = PathBuf::from(j.text(&j.obj(
                    ctx,
                    "getCacheDir",
                    "()Ljava/io/File;",
                    &[],
                )?)?);
                let output = dir.join("verified-updates");
                fs::create_dir_all(&output)?;
                let dest = output.join(r.filename());
                let temp = dir.join(format!("update-{}.apk", crate::model::unique('u')));
                let run = || -> Result {
                    let mut file = fs::File::create_new(&temp)?;
                    let mut sha = Sha256::new();
                    let mut size = 0;
                    let mut last = 0;
                    transfer(j, &r, &stop, |block| {
                        size += block.len() as u64;
                        if size > r.size || stop.load(Ordering::Relaxed) {
                            return Err("Cancelled".into());
                        }
                        file.write_all(block)?;
                        sha.update(block);
                        let percent = (size * 100 / r.size) as i32;
                        if percent > last {
                            last = percent;
                            if !emit(Notice::Progress(percent)) {
                                return Err("Closed".into());
                            }
                        }
                        Ok(())
                    })?;
                    file.sync_all()?;
                    drop(file);
                    if !matches_digest(&r, size, &sha.finalize()) {
                        return Err("APK mismatch".into());
                    }
                    verify_package(j, ctx, &temp, &r)?;
                    if !stop.load(Ordering::Relaxed) {
                        fs::rename(&temp, &dest)?;
                        emit(Notice::Ready(dest));
                    }
                    Ok(())
                };
                let result = run();
                let _ = fs::remove_file(temp);
                result
            },
            Notice::Failed,
        )?);
        Ok(())
    }
    pub fn poll(&mut self, e: &Env, a: &Obj, visible: bool) -> Result<bool> {
        let Some(rx) = &self.rx else { return Ok(false) };
        let old = self.percent;
        loop {
            match rx.try_recv() {
                Ok(Notice::Progress(p)) => self.percent = p,
                Ok(Notice::Ready(path)) => {
                    self.file = Some(path);
                    break;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    if visible && old != self.percent {
                        let bar = find(e, a, PROGRESS)?;
                        if !bar.is_null() {
                            e.v(
                                &bar,
                                "setProgress",
                                "(IZ)V",
                                &[self.percent.into(), true.into()],
                            )?;
                            set_text(e, &find(e, a, PERCENT)?, &self.caption())?;
                        }
                    }
                    return Ok(false);
                }
                _ => {
                    self.failed = true;
                    break;
                }
            }
        }
        self.rx = None;
        Ok(true)
    }
    fn caption(&self) -> String {
        if self.percent == 100 {
            crate::i18n::tr("Checking signature…").into()
        } else {
            crate::i18n::phrase("Downloading  ·  {}%", &[&self.percent])
        }
    }
    pub fn panel(&self, ui: &Ui, p: &Obj, r: &Release) -> Result {
        if self.active() {
            let title = ui.label(p, &self.caption(), 15, ui.accent, true, FILL)?;
            ui.int(&title, "setId", PERCENT)?;
            let style =
                ui.e.constant("android/R$attr", "progressBarStyleHorizontal", "I")?
                    .i()?;
            let bar = ui.e.make(
                "android/widget/ProgressBar",
                "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                &[ui.a.into(), (&Obj::null()).into(), style.into()],
            )?;
            ui.int(&bar, "setId", PROGRESS)?;
            ui.int(&bar, "setProgress", self.percent)?;
            ui.place(p, &bar, FILL, 20, 0)?;
            ui.info(
                p,
                crate::i18n::tr("You can keep using My Expenses during the download."),
            )?;
        } else {
            let message = if self.ready() {
                crate::i18n::tr("Download verified. Android will ask you to confirm the update.")
                    .to_owned()
            } else if self.failed {
                crate::i18n::tr("Download or verification failed. Check your connection and storage, then try again.").to_owned()
            } else {
                crate::i18n::phrase(
                    "{} MB  ·  Download here, then confirm the update in Android.",
                    &[&crate::i18n::decimal(format!(
                        "{:.1}",
                        r.size as f64 / 1_000_000.
                    ))],
                )
            };
            ui.info(p, &message)?;
        }
        Ok(())
    }
    pub fn install(&mut self, e: &Env, a: &Obj, returning: bool) -> Result {
        self.permission = false;
        let Some(path) = &self.file else {
            return Ok(());
        };
        if !path.is_file() {
            self.file = None;
            self.failed = true;
            return Ok(());
        }
        let pm = manager(e, a)?;
        if e.constant("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()?
            >= 26
            && !e.call(&pm, "canRequestPackageInstalls", "()Z", &[])?.z()?
        {
            if returning {
                return e.toast(
                    a,
                    crate::i18n::tr("Permission was not granted. You can try again later."),
                );
            }
            let settings = e.link_intent("package:app.myexpenses")?;
            e.v(
                &settings,
                "setAction",
                "(Ljava/lang/String;)Landroid/content/Intent;",
                &[(&e.js("android.settings.MANAGE_UNKNOWN_APP_SOURCES")?).into()],
            )?;
            e.toast(
                a,
                crate::i18n::tr("Allow updates from My Expenses, then return here."),
            )?;
            e.v(
                a,
                "startActivity",
                "(Landroid/content/Intent;)V",
                &[(&settings).into()],
            )?;
            self.permission = true;
            return Ok(());
        }
        let file = e.make(
            "java/io/File",
            "(Ljava/lang/String;)V",
            &[(&e.js(&path.to_string_lossy())?).into()],
        )?;
        let uri = e.static_obj(
            "androidx/core/content/FileProvider",
            "getUriForFile",
            "(Landroid/content/Context;Ljava/lang/String;Ljava/io/File;)Landroid/net/Uri;",
            &[
                a.into(),
                (&e.js("app.myexpenses.updates")?).into(),
                (&file).into(),
            ],
        )?;
        let intent = e.make(
            "android/content/Intent",
            "(Ljava/lang/String;)V",
            &[(&e.js("android.intent.action.INSTALL_PACKAGE")?).into()],
        )?;
        e.v(
            &intent,
            "setDataAndType",
            "(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/Intent;",
            &[
                (&uri).into(),
                (&e.js("application/vnd.android.package-archive")?).into(),
            ],
        )?;
        e.v(
            &intent,
            "addFlags",
            "(I)Landroid/content/Intent;",
            &[1.into()],
        )?;
        e.v(
            a,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[(&intent).into()],
        )
    }
}
// Android may kill the process while permission settings are open. Recover
// only an APK that still matches the latest release and the installed signer.
pub fn recover(e: &Env, ctx: &Obj, release: Option<&Release>) -> Result<Option<PathBuf>> {
    let dir = PathBuf::from(e.text(&e.obj(ctx, "getCacheDir", "()Ljava/io/File;", &[])?)?);
    let output = dir.join("verified-updates");
    let keep = release.map(|r| output.join(r.filename()));
    if let Ok(entries) = fs::read_dir(&output) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().is_some_and(|v| v == "apk") && Some(&p) != keep.as_ref() {
                let _ = fs::remove_file(p);
            }
        }
    }
    let (Some(r), Some(path)) = (release, keep) else {
        return Ok(None);
    };
    if !path.is_file() {
        return Ok(None);
    }
    let mut file = fs::File::open(&path)?;
    if file.metadata()?.len() == r.size {
        let mut hash = Sha256::new();
        let len = std::io::copy(&mut file, &mut hash)?;
        if matches_digest(r, len, &hash.finalize()) && verify_package(e, ctx, &path, r).is_ok() {
            return Ok(Some(path));
        }
        e.clear();
    }
    let _ = fs::remove_file(path);
    Ok(None)
}
fn manager<'a>(e: &Env<'a>, ctx: &Obj) -> Result<Obj<'a>> {
    e.obj(
        ctx,
        "getPackageManager",
        "()Landroid/content/pm/PackageManager;",
        &[],
    )
}
fn verify_package(e: &Env, ctx: &Obj, path: &Path, r: &Release) -> Result {
    let pm = manager(e, ctx)?;
    // GET_SIGNATURES works back to API 24. Android verifies the update again.
    let info = |method: &str, arg: &str| {
        e.obj(
            &pm,
            method,
            "(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;",
            &[(&e.js(arg)?).into(), 64.into()],
        )
    };
    let installed = info("getPackageInfo", PACKAGE)?;
    let update = info("getPackageArchiveInfo", &path.to_string_lossy())?;
    if update.is_null() || installed.is_null() {
        return Err("No APK information.".into());
    }
    let text = |key| e.string(e.field(&update, key, "Ljava/lang/String;")?.l()?);
    let code = |obj: &Obj| -> Result<i32> { Ok(e.field(obj, "versionCode", "I")?.i()?) };
    if text("packageName")? != PACKAGE
        || text("versionName")? != r.version
        || code(&update)? <= code(&installed)?
        || !e.signers_match(&installed, &update)?
    {
        return Err("Package mismatch.".into());
    }
    Ok(())
}
fn matches_digest(r: &Release, size: u64, bytes: &[u8]) -> bool {
    size == r.size && r.digest == bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
}
fn allowed(location: &str) -> bool {
    [
        "https://release-assets.githubusercontent.com/",
        "https://objects.githubusercontent.com/",
    ]
    .iter()
    .any(|base| location.starts_with(base))
        && !location.contains(['\\', '\r', '\n'])
}
fn transfer(
    e: &Env,
    r: &Release,
    stop: &AtomicBool,
    mut chunk: impl FnMut(&[u8]) -> Result,
) -> Result {
    let mut link = r.apk();
    for _ in 0..4 {
        if stop.load(Ordering::Relaxed) {
            return Err("Cancelled".into());
        }
        let url = e.make(
            "java/net/URL",
            "(Ljava/lang/String;)V",
            &[(&e.js(&link)?).into()],
        )?;
        let c = e.obj(&url, "openConnection", "()Ljava/net/URLConnection;", &[])?;
        let result = (|| -> Result<Option<String>> {
            e.v(&c, "setInstanceFollowRedirects", "(Z)V", &[false.into()])?;
            e.v(&c, "setUseCaches", "(Z)V", &[false.into()])?;
            e.v(&c, "setConnectTimeout", "(I)V", &[12000.into()])?;
            e.v(&c, "setReadTimeout", "(I)V", &[20000.into()])?;
            for (k, v) in [
                ("User-Agent", "My-Expenses-Android"),
                ("Accept-Encoding", "identity"),
            ] {
                e.v(
                    &c,
                    "setRequestProperty",
                    "(Ljava/lang/String;Ljava/lang/String;)V",
                    &[(&e.js(k)?).into(), (&e.js(v)?).into()],
                )?;
            }
            match e.call(&c, "getResponseCode", "()I", &[])?.i()? {
                301 | 302 | 303 | 307 | 308 => {
                    let s = e.string(e.obj(
                        &c,
                        "getHeaderField",
                        "(Ljava/lang/String;)Ljava/lang/String;",
                        &[(&e.js("Location")?).into()],
                    )?)?;
                    if !allowed(&s) {
                        return Err("Untrusted host.".into());
                    }
                    Ok(Some(s))
                }
                200 => {
                    let input = e.obj(&c, "getInputStream", "()Ljava/io/InputStream;", &[])?;
                    let res = e.stream_chunks(&input, &mut chunk);
                    if res.is_err() {
                        e.clear()
                    }
                    e.v(&input, "close", "()V", &[])?;
                    res?;
                    Ok(None)
                }
                _ => Err("Download unavailable.".into()),
            }
        })();
        if result.is_err() {
            e.clear()
        }
        e.v(&c, "disconnect", "()V", &[])?;
        match result? {
            None => return Ok(()),
            Some(s) => link = s,
        }
    }
    Err("Too many redirects.".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn github_assets_only() {
        assert!(allowed(
            "https://release-assets.githubusercontent.com/path?x=123"
        ));
        for bad in [
            "http://release-assets.githubusercontent.com/path",
            "https://release-assets.githubusercontent.com.evil/a",
            "https://objects.githubusercontent.com@other/a",
            "file:///app",
        ] {
            assert!(!allowed(bad))
        }
    }
    #[test]
    fn reject_wrong_or_truncated_file() {
        let r = Release {
            version: "9.0".into(),
            size: 3,
            digest: crate::drive::digest("abc"),
        };
        assert!(matches_digest(&r, 3, &Sha256::digest(b"abc")));
        assert!(!matches_digest(&r, 3, &Sha256::digest(b"abd")));
        assert!(!matches_digest(&r, 2, &Sha256::digest(b"abc")));
    }
}
