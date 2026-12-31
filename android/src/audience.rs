//! Opt-in presence and private aggregate counts. No Drive access or expense data.
use crate::{
    app::Action,
    drive::digest,
    platform::{Env, Obj},
    view::*,
    worker, Result,
};
use jni::objects::GlobalRef;
use serde_json::Value;
use std::{
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};

const ENDPOINT: &str = match option_env!("MY_EXPENSES_ACTIVITY_URL") {
    Some(url) => url,
    None => "",
};
const OWNER: &str = match option_env!("MY_EXPENSES_OWNER_HASH") {
    Some(hash) => hash,
    None => "",
};
const KEY: i32 = 203;
const PERIOD: Duration = Duration::from_secs(120);

fn configured() -> bool {
    ENDPOINT.starts_with("https://my-expenses-activity.")
        && ENDPOINT.ends_with(".workers.dev")
        && OWNER.len() == 64
}
fn is_owner(email: &str, profile: &str, expected: &str) -> bool {
    !email.is_empty()
        && !profile.is_empty()
        && expected.len() == 64
        && digest(&email.trim().to_ascii_lowercase()) == expected
}
fn pseudonym(profile: &str) -> String {
    digest(&format!("my-expenses:activity:v1:{profile}"))
}
fn normalize(text: &str) -> Option<String> {
    let key: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect::<String>()
        .to_ascii_uppercase();
    (key.len() == 26
        && key
            .bytes()
            .all(|c| b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789".contains(&c)))
    .then_some(key)
}

enum Request<'a> {
    Count(&'a str),
    Share(&'a str, bool),
    Releases(u32),
}
fn send(e: &Env, req: Request) -> Result<(i32, Value)> {
    e.frame(||{
        let link=match req {
            Request::Count(_)=>format!("{ENDPOINT}/count"),
            Request::Share(_,on)=>format!("{ENDPOINT}/{}",if on {"active"}else{"forget"}),
            Request::Releases(n)=>format!("https://api.github.com/repos/ELMAHDI-p/my-expenses-android/releases?per_page=100&page={n}"),
        };
        let url=e.make("java/net/URL","(Ljava/lang/String;)V",&[(&e.js(&link)?).into()])?;
        let c=e.obj(&url,"openConnection","()Ljava/net/URLConnection;",&[])?;
        let result=(||->Result<(i32,Value)>{
            e.v(&c,"setConnectTimeout","(I)V",&[8000.into()])?;
            e.v(&c,"setReadTimeout","(I)V",&[10000.into()])?;
            e.v(&c,"setInstanceFollowRedirects","(Z)V",&[false.into()])?;
            e.v(&c,"setUseCaches","(Z)V",&[false.into()])?;
            let header=|k:&str,v:&str|e.v(&c,"setRequestProperty","(Ljava/lang/String;Ljava/lang/String;)V",&[(&e.js(k)?).into(),(&e.js(v)?).into()]);
            header("User-Agent","My-Expenses-Android")?;
            if !matches!(req,Request::Releases(_)){
                if !configured(){return Err("Unavailable".into())}
                e.v(&c,"setRequestMethod","(Ljava/lang/String;)V",&[(&e.js("POST")?).into()])?;
                let data=match req{
                    Request::Count(key)=>{header("Authorization",&format!("Bearer {key}"))?;""}
                    Request::Share(token,_)=>token,
                    _=>unreachable!(),
                };
                header("Content-Type","text/plain")?;
                e.v(&c,"setDoOutput","(Z)V",&[true.into()])?;
                e.v(&c,"setFixedLengthStreamingMode","(I)V",&[(data.len() as i32).into()])?;
                e.stream_write(&e.obj(&c,"getOutputStream","()Ljava/io/OutputStream;",&[])?,data.as_bytes())?;
            }
            let status=e.call(&c,"getResponseCode","()I",&[])?.i()?;
            if status!=200 {return Ok((status,Value::Null))}
            let input=e.obj(&c,"getInputStream","()Ljava/io/InputStream;",&[])?;
            Ok((status,serde_json::from_slice(&e.stream_read(&input)?)?))
        })();
        if result.is_err(){e.clear()}
        e.v(&c,"disconnect","()V",&[])?;
        result
    })
}
fn total(data: &[Value]) -> u64 {
    data.iter()
        .filter(|r| r["draft"] == false && r["prerelease"] == false)
        .flat_map(|r| r["assets"].as_array().into_iter().flatten())
        .filter(|a| {
            a["state"] == "uploaded"
                && a["name"]
                    .as_str()
                    .is_some_and(|s| s.to_ascii_lowercase().ends_with(".apk"))
        })
        .filter_map(|a| a["download_count"].as_u64())
        .fold(0, u64::saturating_add)
}
fn downloads(e: &Env) -> Result<u64> {
    let mut sum = 0u64;
    for page in 1..=20 {
        let (_, data) = send(e, Request::Releases(page))?;
        let list = data.as_array().ok_or("Missing release data")?;
        sum = sum.saturating_add(total(list));
        if list.len() < 100 {
            return Ok(sum);
        }
    }
    Err("Incomplete list".into())
}

struct Counts {
    active: u64,
    recent: u64,
    downloads: Option<u64>,
}
enum Response {
    Stats(Counts),
    Denied,
    Failed,
}
#[derive(Default)]
pub struct State {
    token: String,
    pub owner: bool,
    pub sharing: bool,
    due: Option<Instant>,
    handler: Option<GlobalRef>,
    ping: Option<Receiver<bool>>,
    removing: bool,
    key: String,
    pending: Option<Receiver<Response>>,
    counts: Option<Counts>,
    pub message: &'static str,
}
impl State {
    pub fn new(e: &Env, a: &Obj, email: &str, id: &str) -> Result<Self> {
        if id.is_empty() || !configured() {
            return Ok(Self::default());
        }
        let token = pseudonym(id);
        let p = e.pref(a, "activity_v1")?;
        let owner = is_owner(email, id, OWNER);
        let key = if owner {
            e.get(&p, "owner_key", "")?
        } else {
            String::new()
        };
        let setting = e.get(&p, &token, "off")?;
        Ok(Self {
            token,
            owner,
            key,
            sharing: setting == "on",
            removing: setting == "forget",
            ..Default::default()
        })
    }
    pub fn available(&self) -> bool {
        !self.token.is_empty()
    }
    pub fn pause(&mut self, e: &Env, a: &Obj) -> Result {
        if let Some(h) = self.handler.take() {
            e.v(
                h.as_obj(),
                "removeCallbacks",
                "(Ljava/lang/Runnable;)V",
                &[a.into()],
            )?;
        }
        Ok(())
    }
    pub fn toggle(&mut self, e: &Env, a: &Obj) -> Result {
        if !self.available() {
            return Ok(());
        }
        let on = !self.sharing;
        e.set(
            &e.pref(a, "activity_v1")?,
            &[(&self.token, if on { "on" } else { "forget" })],
            false,
        )?;
        self.sharing = on;
        self.removing = !on;
        self.due = None;
        self.pause(e, a)?;
        self.pulse(e, a, true)
    }
    pub fn pulse(&mut self, e: &Env, a: &Obj, foreground: bool) -> Result {
        if let Some(rx) = &self.ping {
            match rx.try_recv() {
                Err(std::sync::mpsc::TryRecvError::Empty) => return Ok(()),
                value => {
                    self.ping = None;
                    if matches!(value, Ok(true)) && self.removing && self.due.is_some() {
                        e.set(&e.pref(a, "activity_v1")?, &[(&self.token, "off")], false)?;
                        self.removing = false;
                        self.pause(e, a)?;
                    }
                }
            }
        }
        if !foreground || (!self.sharing && !self.removing) {
            return Ok(());
        }
        let now = Instant::now();
        if self.due.is_none_or(|t| t <= now) {
            self.pause(e, a)?;
            self.due = Some(now + PERIOD);
            let token = self.token.clone();
            let on = self.sharing;
            self.ping = Some(worker::spawn(
                e,
                a,
                "activity-checkin",
                move |j, _, emit| {
                    emit(send(j, Request::Share(&token, on))?.0 == 200);
                    Ok(())
                },
                false,
            )?);
        }
        if self.handler.is_none() {
            let main = e.static_obj(
                "android/os/Looper",
                "getMainLooper",
                "()Landroid/os/Looper;",
                &[],
            )?;
            let h = e.make(
                "android/os/Handler",
                "(Landroid/os/Looper;)V",
                &[(&main).into()],
            )?;
            let delay = self.due.unwrap().saturating_duration_since(now).as_millis() as i64 + 1;
            e.v(
                &h,
                "postDelayed",
                "(Ljava/lang/Runnable;J)Z",
                &[a.into(), delay.into()],
            )?;
            self.handler = Some(e.global(&h)?);
        }
        Ok(())
    }
    pub fn forget_key(&mut self, e: &Env, a: &Obj) -> Result {
        self.pending = None;
        self.key.clear();
        self.counts = None;
        self.message = "";
        e.set(&e.pref(a, "activity_v1")?, &[("owner_key", "")], false)
    }
    pub fn load(&mut self, e: &Env, a: &Obj, enter: bool) -> Result {
        if !self.owner || self.pending.is_some() {
            return Ok(());
        }
        if enter {
            let Some(key) = normalize(&input(e, a, KEY)?) else {
                self.message =
                    crate::i18n::tr("Enter the 26 characters from your private setup key.");
                return Ok(());
            };
            self.key = key;
        }
        if self.key.is_empty() {
            return Ok(());
        }
        self.message = "";
        let key = self.key.clone();
        self.pending = Some(worker::spawn(
            e,
            a,
            "owner-dashboard",
            move |j, _, emit| {
                let (status, data) = send(j, Request::Count(&key))?;
                if status == 403 {
                    emit(Response::Denied);
                    return Ok(());
                }
                let active = data["active"].as_u64().ok_or("Missing active count")?;
                let recent = data["recent"].as_u64().ok_or("Missing monthly count")?;
                if active > recent {
                    return Err("Invalid counts".into());
                }
                let downloads = downloads(j).map_err(|_| j.clear()).ok();
                emit(Response::Stats(Counts {
                    active,
                    recent,
                    downloads,
                }));
                Ok(())
            },
            Response::Failed,
        )?);
        Ok(())
    }
    pub fn poll(&mut self, e: &Env, a: &Obj) -> Result<bool> {
        let Some(rx) = &self.pending else {
            return Ok(false);
        };
        let result = match rx.try_recv() {
            Err(std::sync::mpsc::TryRecvError::Empty) => return Ok(false),
            other => other.unwrap_or(Response::Failed),
        };
        self.pending = None;
        match result {
            Response::Stats(counts) => {
                self.counts = Some(counts);
                self.message = "";
                e.set(
                    &e.pref(a, "activity_v1")?,
                    &[("owner_key", &self.key)],
                    false,
                )?;
            }
            Response::Denied => {
                self.forget_key(e, a)?;
                self.message = crate::i18n::tr("The setup key was not accepted.")
            }
            Response::Failed => {
                self.counts = None;
                self.message =
                    crate::i18n::tr("Could not refresh. Check your connection and retry.")
            }
        }
        Ok(true)
    }
}
impl Ui<'_, '_> {
    pub fn privacy_choice(&self, p: &Obj, s: &State) -> Result {
        self.title(
            p,
            if s.sharing {
                crate::i18n::tr("Activity sharing is on")
            } else {
                crate::i18n::tr("Activity sharing is off")
            },
        )?;
        self.space(p, 8)?;
        self.info(p,crate::i18n::tr("Help count active accounts. While you use the app, it sends a coded account ID to My Expenses on Cloudflare about every two minutes."))?;
        self.space(p, 8)?;
        self.info(p,crate::i18n::tr("Only a protected ID and last check-in are stored for up to 30 days, with hourly cleanup. The owner sees totals. No email, expenses or Google tokens are sent."))?;
        self.space(p, 8)?;
        self.info(p,crate::i18n::tr("This choice applies to this account on this device. Turning it off requests deletion. Another opted-in phone may check in again."))?;
        self.space(p, 14)?;
        self.btn(
            p,
            if s.sharing {
                crate::i18n::tr("Turn off and remove")
            } else {
                crate::i18n::tr("Share activity")
            },
            Action::ShareActivity,
            FILL,
            true,
        )?;
        self.btn(p, crate::i18n::tr("Done"), Action::Back, FILL, false)?;
        Ok(())
    }
    pub fn audience(&self, p: &Obj, s: &State) -> Result {
        if !s.owner {
            return Ok(());
        }
        if !s.message.is_empty() {
            self.info(p, s.message)?;
            self.space(p, 10)?
        }
        if s.key.is_empty() {
            self.title(p, crate::i18n::tr("Verify this device"))?;
            self.info(p,crate::i18n::tr("Enter your private owner setup key once on this phone. It is separate from your Google password."))?;
            self.space(p, 12)?;
            self.field(p, KEY, crate::i18n::tr("Owner setup key"), "", false, FILL)?;
            let field = find(self.e, p, KEY)?;
            self.int(&field, "setInputType", 129)?;
            self.e
                .v(&field, "setSaveEnabled", "(Z)V", &[false.into()])?;
            self.space(p, 12)?;
            self.btn(
                p,
                crate::i18n::tr("Unlock dashboard"),
                Action::UnlockOwner,
                FILL,
                true,
            )?;
            return Ok(());
        }
        if let Some(c) = &s.counts {
            let main = self.col(p, FILL)?;
            self.shape(&main, PURPLE, 20, None)?;
            self.pad(&main, 18, 16)?;
            self.label(
                &main,
                crate::i18n::tr("Active in the last 5 minutes"),
                15,
                WHITE,
                true,
                FILL,
            )?;
            self.label(&main, &c.active.to_string(), 38, WHITE, true, FILL)?;
            self.space(p, 10)?;
            let row = self.row(p)?;
            for (title, number) in [
                (crate::i18n::tr("Last 30 days"), c.recent.to_string()),
                (
                    crate::i18n::tr("APK downloads"),
                    c.downloads.map_or("—".to_owned(), |n| n.to_string()),
                ),
            ] {
                let tile = self.col(&row, FLEX)?;
                self.shape(&tile, self.bg, 16, Some(self.line))?;
                self.pad(&tile, 12, 14)?;
                self.label(&tile, title, 14, self.dim, false, FILL)?;
                self.label(&tile, &number, 25, self.accent, true, FILL)?;
            }
            self.space(p, 12)?;
            self.info(p,crate::i18n::tr("Activity counts opted-in Google accounts, once per account across devices. GitHub downloads include repeat downloads and updates."))?;
            if c.downloads.is_none() {
                self.info(
                    p,
                    crate::i18n::tr("GitHub counts are unavailable. Try refreshing later."),
                )?
            }
        }
        self.space(p, 12)?;
        if s.pending.is_some() {
            self.info(p, crate::i18n::tr("Refreshing totals…"))?;
            let bar = self.widget("android/widget/ProgressBar")?;
            self.place(p, &bar, FILL, 26, 0)?;
        } else {
            self.btn(
                p,
                crate::i18n::tr("Refresh totals"),
                Action::RefreshOwner,
                FILL,
                true,
            )?;
            self.btn(
                p,
                crate::i18n::tr("Forget setup key"),
                Action::ForgetOwner,
                FILL,
                false,
            )?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn owner_requires_matching_signed_in_profile() {
        let h = digest("owner@example.org");
        assert!(is_owner("Owner@Example.org", "123", &h));
        assert!(!is_owner("owner@example.org", "", &h));
        assert!(!is_owner("friend@example.org", "123", &h));
        assert!(!is_owner("owner@example.org", "123", ""));
        assert!(normalize(&"b".repeat(26)).is_some());
        assert!(normalize("abcd").is_none());
        assert_ne!(pseudonym("a"), pseudonym("b"));
    }
    #[test]
    fn count_only_stable_uploaded_apks() {
        let data = serde_json::json!([
          {"draft":false,"prerelease":false,"assets":[{"name":"a.apk","state":"uploaded","download_count":12},
             {"name":"a.zip","state":"uploaded","download_count":42},{"name":"a.apk","state":"new","download_count":1}]},
          {"draft":false,"prerelease":true,"assets":[{"name":"a.apk","state":"uploaded","download_count":3}]},
          {"draft":false,"prerelease":false,"assets":[{"name":"b.apk","state":"uploaded","download_count":5}]}]);
        assert_eq!(total(data.as_array().unwrap()), 17)
    }
}
