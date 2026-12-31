//! Public GitHub release metadata only. No account, Drive token or local book.
use crate::{
    alerts,
    app::Action,
    art,
    model::now,
    platform::{Env, Obj},
    view::*,
    Result,
};
use serde_json::Value;
use std::sync::{mpsc, Mutex};

pub fn store_build() -> bool {
    option_env!("MY_EXPENSES_STORE_BUILD") == Some("yes")
}
pub const INSTALLED: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/ELMAHDI-p/my-expenses-android/releases/latest";
pub const RELEASES: &str = "https://github.com/ELMAHDI-p/my-expenses-android/releases";
pub const DOWNLOAD: &str = "M12 3V15M7 10L12 15L17 10M4 15V19Q4 21 6 21H18Q20 21 20 19V15";
const HOUR: u64 = 3_600_000;
// The scheduled job and the foreground can race. Only serialize worker threads.
static CHECK: Mutex<()> = Mutex::new(());

fn number(v: &str) -> Option<[u32; 3]> {
    let mut parts = v.split('.');
    let part = |s: &str| {
        if s.is_empty()
            || (s.len() > 1 && s.starts_with('0'))
            || !s.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        s.parse().ok()
    };
    let result = [
        part(parts.next()?)?,
        part(parts.next()?)?,
        part(parts.next().unwrap_or("0"))?,
    ];
    parts.next().is_none().then_some(result)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub size: u64,
    pub digest: String,
}
impl Release {
    fn newer(version: &str, size: u64) -> Option<Self> {
        (number(version)? > number(INSTALLED)? && (1..=128 * 1024 * 1024).contains(&size)).then(
            || Self {
                version: version.into(),
                size,
                digest: String::new(),
            },
        )
    }
    pub fn filename(&self) -> String {
        format!("My-Expenses-{}.apk", self.version)
    }
    pub fn apk(&self) -> String {
        format!("{RELEASES}/download/v{}/{}", self.version, self.filename())
    }
    pub fn notes(&self) -> String {
        format!("{RELEASES}/tag/v{}", self.version)
    }
}

// Construct both destinations from trusted constants and a numeric version.
// A release description, redirect or unrelated asset cannot supply a URL.
fn parse(bytes: &[u8]) -> Result<Option<Release>> {
    let data: Value = serde_json::from_slice(bytes)?;
    if data["draft"] != false || data["prerelease"] != false {
        return Err("Not a stable release.".into());
    }
    let version = data["tag_name"]
        .as_str()
        .and_then(|s| s.strip_prefix('v'))
        .ok_or("Invalid tag.")?;
    if number(version).ok_or("Invalid version.")? <= number(INSTALLED).ok_or("Invalid build.")? {
        return Ok(None);
    }
    for a in data["assets"].as_array().ok_or("Missing assets.")? {
        let Some(mut item) = Release::newer(version, a["size"].as_u64().unwrap_or(0)) else {
            continue;
        };
        if a["state"] == "uploaded"
            && a["name"] == item.filename()
            && a["browser_download_url"] == item.apk()
        {
            item.digest = a["digest"]
                .as_str()
                .and_then(|s| s.strip_prefix("sha256:"))
                .filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
                .ok_or("Missing APK checksum.")?
                .to_ascii_lowercase();
            return Ok(Some(item));
        }
    }
    Err("No matching APK.".into())
}

fn fetch(e: &Env) -> Result<Option<Release>> {
    let url = e.make(
        "java/net/URL",
        "(Ljava/lang/String;)V",
        &[(&e.js(API)?).into()],
    )?;
    let c = e.obj(&url, "openConnection", "()Ljava/net/URLConnection;", &[])?;
    let result = (|| {
        e.v(&c, "setConnectTimeout", "(I)V", &[6000.into()])?;
        e.v(&c, "setReadTimeout", "(I)V", &[8000.into()])?;
        e.v(&c, "setInstanceFollowRedirects", "(Z)V", &[false.into()])?;
        e.v(&c, "setUseCaches", "(Z)V", &[false.into()])?;
        for (k, v) in [
            ("Accept", "application/vnd.github+json"),
            ("User-Agent", "My-Expenses-Android"),
        ] {
            e.v(
                &c,
                "setRequestProperty",
                "(Ljava/lang/String;Ljava/lang/String;)V",
                &[(&e.js(k)?).into(), (&e.js(v)?).into()],
            )?;
        }
        if e.call(&c, "getResponseCode", "()I", &[])?.i()? != 200 {
            return Err("Release check unavailable.".into());
        }
        let input = e.obj(&c, "getInputStream", "()Ljava/io/InputStream;", &[])?;
        parse(&e.stream_read(&input)?)
    })();
    if result.is_err() {
        e.clear();
    }
    e.v(&c, "disconnect", "()V", &[])?;
    result
}

fn recent(time: u64, last: u64, interval: u64) -> bool {
    last != 0 && time.checked_sub(last).is_some_and(|d| d < interval)
}
pub fn check(e: &Env, context: &Obj, refresh: bool) -> Result<Option<Release>> {
    if store_build() {
        return Ok(None);
    }
    let _lock = CHECK.lock().map_err(|_| "Update check unavailable.")?;
    let p = e.pref(context, "updates")?;
    let read = |key| -> Result<u64> { Ok(e.get(&p, key, "0")?.parse().unwrap_or(0)) };
    let t = now();
    if !refresh {
        if recent(t, read("checked")?, 12 * HOUR) {
            let mut cached = Release::newer(&e.get(&p, "version", "")?, read("bytes")?);
            if let Some(r) = &mut cached {
                r.digest = e.get(&p, "sha256", "")?;
                if r.digest.len() == 64 {
                    return Ok(cached);
                }
            } else {
                return Ok(None);
            }
        } else if recent(t, read("attempt")?, HOUR) {
            return Err("Try again later.".into());
        }
    }
    e.set(&p, &[("attempt", &t.to_string())], false)?;
    let result = fetch(e)?;
    let version = result.as_ref().map_or("", |r| r.version.as_str());
    let bytes = result.as_ref().map_or(0, |r| r.size);
    e.set(
        &p,
        &[
            ("checked", &t.to_string()),
            ("version", version),
            ("bytes", &bytes.to_string()),
            ("sha256", result.as_ref().map_or("", |r| r.digest.as_str())),
        ],
        false,
    )?;
    Ok(result)
}

pub fn unseen(e: &Env, a: &Obj, release: &Release) -> Result<bool> {
    let last = e.get(&e.pref(a, "updates")?, "seen", "")?;
    Ok(number(&last) < number(&release.version))
}
pub fn seen(e: &Env, a: &Obj, release: &Release) -> Result {
    e.set(&e.pref(a, "updates")?, &[("seen", &release.version)], false)
}

type Checked = std::result::Result<(Option<Release>, Option<std::path::PathBuf>), ()>;
#[derive(Default)]
pub struct State {
    pub release: Option<Release>,
    pub download: crate::download::Download,
    pub automatic: bool,
    opened: bool,
    offered: Option<String>,
    pub deferred: bool,
    pub retries: u8,
    failed: bool,
    inbox: Option<mpsc::Receiver<Checked>>,
}
impl State {
    // A system notification and the choice shown on opening are independent.
    // Resuming a file picker or a permission screen is not another launch.
    pub fn new_opening(&mut self) {
        self.opened = false;
        self.offered = None;
    }
    pub fn should_offer(&self, release: &Release) -> bool {
        self.offered.as_deref() != Some(&release.version)
    }
    pub fn mark_offered(&mut self, e: &Env, a: &Obj) -> Result {
        if let Some(r) = &self.release {
            self.offered = Some(r.version.clone());
            if unseen(e, a, r)? {
                seen(e, a, r)?;
            }
        }
        Ok(())
    }
    pub fn start_on_open(&mut self, e: &Env, a: &Obj) -> Result {
        let opening = !self.opened;
        self.opened = true;
        self.start(e, a, opening)
    }
    pub fn start(&mut self, e: &Env, a: &Obj, refresh: bool) -> Result {
        if self.inbox.is_some() || self.download.active() {
            return Ok(());
        }
        let rx = crate::worker::spawn(
            e,
            a,
            "release-check",
            move |j, ctx, emit| {
                let release = check(j, ctx, refresh)?;
                let file =
                    crate::download::recover(j, ctx, release.as_ref()).unwrap_or_else(|_| {
                        j.clear();
                        None
                    });
                emit(Ok((release, file)));
                Ok(())
            },
            Err(()),
        )?;
        self.retries = 0;
        self.deferred = false;
        self.inbox = Some(rx);
        Ok(())
    }
    pub fn receive(&mut self) -> bool {
        let Some(rx) = &self.inbox else { return false };
        let result = match rx.try_recv() {
            Ok(v) => v,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(_) => Err(()),
        };
        self.inbox = None;
        self.failed = result.is_err();
        let (next, file) = result.unwrap_or_default();
        if self.failed && self.download.ready() {
            return true;
        }
        if self.release != next {
            self.download = Default::default()
        }
        self.download.restore(file);
        self.release = next;
        true
    }
}

impl Ui<'_, '_> {
    pub(crate) fn updates(&self, p: &Obj, state: &State) -> Result {
        use Action::*;
        if store_build() {
            return self.info(
                p,
                crate::i18n::tr("Check Google Play for updates to this installation."),
            );
        }
        let waiting = state.inbox.is_some();
        let release = state.release.as_ref();
        let hero = self.col(p, FILL)?;
        self.shape(&hero, self.bg, 18, Some(self.line))?;
        self.pad(&hero, 14, 15)?;
        let row = self.row(&hero)?;
        let symbol = self.label(&row, "", 0, self.accent, false, 48)?;
        self.shape(&symbol, self.soft, 16, None)?;
        self.int(&symbol, "setGravity", 17)?;
        self.pad(&symbol, 0, 10)?;
        let (title, subtitle, icon) = if waiting {
            (
                crate::i18n::tr("Checking GitHub…").into(),
                crate::i18n::phrase("Installed  ·  {}", &[&INSTALLED]),
                art::CLOCK,
            )
        } else if let Some(r) = release {
            (
                format!("My Expenses {}", r.version),
                crate::i18n::phrase("Installed  ·  {}", &[&INSTALLED]),
                DOWNLOAD,
            )
        } else if state.failed {
            (
                crate::i18n::tr("Check unavailable").into(),
                crate::i18n::phrase("Installed  ·  {}", &[&INSTALLED]),
                art::CLOUD,
            )
        } else {
            (
                crate::i18n::tr("You're up to date").into(),
                format!("My Expenses {INSTALLED}"),
                art::CHECK,
            )
        };
        self.icon(&symbol, icon, self.accent, 25, true)?;
        self.int(&symbol, "setCompoundDrawablePadding", 0)?;
        let column = self.col(&row, FLEX)?;
        self.pad(&column, 10, 0)?;
        self.label(&column, &title, 17, self.ink, true, FILL)?;
        self.label(&column, &subtitle, 14, self.dim, false, FILL)?;
        if waiting {
            self.space(&hero, 12)?;
            let bar = self.widget("android/widget/ProgressBar")?;
            self.place(&hero, &bar, FILL, 24, 0)?;
        } else if let Some(r) = release {
            self.space(&hero, 10)?;
            state.download.panel(self, &hero, r)?;
        } else if state.failed {
            self.space(&hero, 10)?;
            self.info(
                &hero,
                crate::i18n::tr("Try again later or open GitHub to see available releases."),
            )?;
        }
        self.space(p, 12)?;
        if release.is_some() && !waiting {
            if state.download.active() {
                self.btn(
                    p,
                    crate::i18n::tr("Cancel download"),
                    CancelApk,
                    FILL,
                    false,
                )?;
                self.btn(p, crate::i18n::tr("Continue using app"), Back, FILL, true)?;
                return Ok(());
            }
            if state.download.ready() {
                self.btn(p, crate::i18n::tr("Install update"), InstallApk, FILL, true)?;
            } else {
                self.btn(
                    p,
                    crate::i18n::tr("Download update"),
                    DownloadApk,
                    FILL,
                    true,
                )?;
            }
            if state.automatic {
                self.btn(p, crate::i18n::tr("Not now"), Back, FILL, false)?;
            }
            self.button(
                p,
                crate::i18n::tr("Release notes on GitHub"),
                Releases,
                FILL,
                self.card,
                self.accent,
                15,
            )?;
        } else {
            if !waiting {
                self.btn(
                    p,
                    crate::i18n::tr("Check for updates"),
                    CheckUpdates,
                    FILL,
                    true,
                )?;
            }
            self.button(
                p,
                crate::i18n::tr("GitHub releases"),
                Releases,
                FILL,
                self.card,
                self.accent,
                15,
            )?;
        }
        if !state.automatic {
            self.space(p, 8)?;
            let on = alerts::enabled(self.e, self.a).unwrap_or_else(|_| {
                self.e.clear();
                false
            });
            let panel = self.col(p, FILL)?;
            self.shape(&panel, self.bg, 16, Some(self.line))?;
            self.pad(&panel, 12, 11)?;
            self.label(
                &panel,
                crate::i18n::tr("Update notifications"),
                16,
                self.ink,
                true,
                FILL,
            )?;
            self.info(
                &panel,
                if on {
                    crate::i18n::tr("Android alerts are on. You choose when to download.")
                } else {
                    crate::i18n::tr("Get an alert even when the app is closed.")
                },
            )?;
            self.space(&panel, 6)?;
            self.btn(
                &panel,
                if on {
                    crate::i18n::tr("Notification settings")
                } else {
                    crate::i18n::tr("Enable notifications")
                },
                NotificationSettings,
                FILL,
                false,
            )?;
            self.space(p, 10)?;
            self.info(
                p,
                crate::i18n::tr(
                    "Checks use the public GitHub release list. Your expenses stay private.",
                ),
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Value {
        serde_json::json!({"tag_name":"v9.10","draft":false,"prerelease":false,"assets":[
            {"name":"My-Expenses-9.10.apk","state":"uploaded","size":7200100,"digest":format!("sha256:{}", "a".repeat(64)),
            "browser_download_url":format!("{RELEASES}/download/v9.10/My-Expenses-9.10.apk")}]})
    }
    #[test]
    fn android_and_rust_versions_match() {
        let gradle = include_str!("../build.gradle");
        assert!(gradle
            .lines()
            .any(|s| s.trim() == format!("versionName \"{INSTALLED}\"")));
    }
    #[test]
    fn version_order() {
        assert_eq!(number("2.6"), number("2.6.0"));
        assert!(number("2.10") > number("2.9.9"));
        assert!(number("2.6.10") > number("2.6.2"));
        for v in [
            "2", "2.0.0.1", "2.01", "2..3", "../bad", "3.0-rc1", "1.+4", "4.0?",
        ] {
            assert_eq!(number(v), None);
        }
        for v in ["1.2", "2.5", INSTALLED] {
            let mut r = sample();
            r["tag_name"] = format!("v{v}").into();
            assert_eq!(parse(r.to_string().as_bytes()).unwrap(), None);
        }
    }
    #[test]
    fn direct_link_and_notes() {
        let r = parse(&serde_json::to_vec(&sample()).unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(r.apk(),"https://github.com/ELMAHDI-p/my-expenses-android/releases/download/v9.10/My-Expenses-9.10.apk");
        assert_eq!(r.notes(), format!("{RELEASES}/tag/v9.10"));
    }
    #[test]
    fn only_ready_stable_apks_from_this_repo() {
        for (ptr, val) in [
            ("/draft", true.into()),
            ("/prerelease", true.into()),
            ("/tag_name", "v3.0-beta".into()),
            ("/assets", serde_json::json!([])),
            ("/assets/0/size", 0.into()),
            ("/assets/0/size", (129 * 1024 * 1024).into()),
            ("/assets/0/digest", "sha256:123".into()),
            ("/assets/0/digest", Value::Null),
            ("/assets/0/state", "open".into()),
            ("/assets/0/name", "other.apk".into()),
            (
                "/assets/0/browser_download_url",
                "https://github.com/some/other.apk".into(),
            ),
            (
                "/assets/0/browser_download_url",
                "http://example.org/app.apk".into(),
            ),
        ] {
            let mut bad = sample();
            *bad.pointer_mut(ptr).unwrap() = val;
            assert!(parse(bad.to_string().as_bytes()).is_err(), "{ptr}");
        }
        assert!(parse(b"not JSON").is_err());
    }
    #[test]
    fn offer_once_each_opening() {
        let mut state = State::default();
        let r = Release::newer("8.9", 100).unwrap();
        assert!(state.should_offer(&r));
        state.offered = Some(r.version.clone());
        assert!(!state.should_offer(&r));
        assert!(state.should_offer(&Release::newer("8.10", 100).unwrap()));
        state.new_opening();
        assert!(state.should_offer(&r));
    }
    #[test]
    fn check_throttling_and_clock_change() {
        assert!(!recent(100, 0, HOUR));
        assert!(recent(HOUR, 1, HOUR));
        assert!(!recent(HOUR + 1, 1, HOUR));
        assert!(!recent(100, 101, HOUR));
    }
}
