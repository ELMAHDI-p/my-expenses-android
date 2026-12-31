//! Same appDataFolder protocol and conflict boundary as version 1.2.
use crate::{
    model::{unique, Book},
    platform::Env,
    Result,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
pub const SCOPE: &str = "https://www.googleapis.com/auth/drive.appdata";
pub fn digest(s: &str) -> String {
    if s.is_empty() {
        String::new()
    } else {
        format!("{:x}", Sha256::digest(s.as_bytes()))
    }
}
#[derive(Debug, PartialEq)]
pub enum Plan {
    Current,
    Download,
    Upload,
    Conflict,
}
pub fn decide(local: &str, remote: &str, base: &str) -> Plan {
    if local == remote {
        Plan::Current
    } else if local.is_empty() {
        Plan::Download
    } else if remote.is_empty() {
        if base.is_empty() {
            Plan::Upload
        } else {
            Plan::Conflict
        }
    } else if digest(local) == base {
        Plan::Download
    } else if digest(remote) == base {
        Plan::Upload
    } else {
        Plan::Conflict
    }
}
pub fn safe(id: &str) -> bool {
    (1..=200).contains(&id.len())
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
}
fn id(v: &Value) -> Result<String> {
    Ok(v.as_str()
        .filter(|x| safe(x))
        .ok_or("Invalid Drive identifier.")?
        .into())
}
pub trait Http {
    fn request(&self, method: &str, path: &str, ty: &str, body: &str) -> Result<(i32, String)>;
}
pub struct Connection<'a, 'b>(pub &'a Env<'b>, pub &'a str);
impl Http for Connection<'_, '_> {
    fn request(&self, method: &str, path: &str, ty: &str, body: &str) -> Result<(i32, String)> {
        let e = self.0;
        e.frame(|| {
            let url = e.make(
                "java/net/URL",
                "(Ljava/lang/String;)V",
                &[(&e.js(&format!("https://www.googleapis.com{path}"))?).into()],
            )?;
            let c = e.obj(&url, "openConnection", "()Ljava/net/URLConnection;", &[])?;
            let response = (|| {
                e.v(&c, "setConnectTimeout", "(I)V", &[12000.into()])?;
                e.v(&c, "setReadTimeout", "(I)V", &[25000.into()])?;
                e.v(&c, "setInstanceFollowRedirects", "(Z)V", &[false.into()])?;
                e.v(&c, "setUseCaches", "(Z)V", &[false.into()])?;
                e.v(
                    &c,
                    "setRequestMethod",
                    "(Ljava/lang/String;)V",
                    &[(&e.js(method)?).into()],
                )?;
                let header = |key: &str, value: &str| {
                    e.v(
                        &c,
                        "setRequestProperty",
                        "(Ljava/lang/String;Ljava/lang/String;)V",
                        &[(&e.js(key)?).into(), (&e.js(value)?).into()],
                    )
                };
                header("Authorization", &format!("Bearer {}", self.1))?;
                if !body.is_empty() {
                    e.v(&c, "setDoOutput", "(Z)V", &[true.into()])?;
                    header("Content-Type", ty)?;
                    e.v(
                        &c,
                        "setFixedLengthStreamingMode",
                        "(I)V",
                        &[(body.len() as i32).into()],
                    )?;
                    e.stream_write(
                        &e.obj(&c, "getOutputStream", "()Ljava/io/OutputStream;", &[])?,
                        body.as_bytes(),
                    )?
                }
                let status = e.call(&c, "getResponseCode", "()I", &[])?.i()?;
                let data = if (200..300).contains(&status) {
                    String::from_utf8(e.stream_read(&e.obj(
                        &c,
                        "getInputStream",
                        "()Ljava/io/InputStream;",
                        &[],
                    )?)?)?
                } else {
                    String::new()
                };
                Ok((status, data))
            })();
            if response.is_err() {
                e.clear()
            }
            e.v(&c, "disconnect", "()V", &[])?;
            response
        })
    }
}
fn ok((code, data): (i32, String)) -> Result<String> {
    if !(200..300).contains(&code) {
        return Err(crate::i18n::phrase(
            "Drive returned HTTP {}. Check access and retry.",
            &[&code],
        )
        .into());
    }
    Ok(data)
}
fn json(text: &str) -> Result<Value> {
    Ok(serde_json::from_str(text)?)
}
pub fn fetch(h: &impl Http, expected: &str) -> Result<(String, String)> {
    let get = |path: &str| ok(h.request("GET", path, "", "")?);
    let owner =
        id(&json(&get("/drive/v3/about?fields=user(permissionId)")?)?["user"]["permissionId"])?;
    if !expected.is_empty() && expected != owner {
        return Err("Wrong Google account. No data transferred.".into());
    }
    let mut next = String::new();
    for _ in 0..100 {
        let page=json(&get(&format!("/drive/v3/files?spaces=appDataFolder&q=name%20%3D%20%27my-expenses-v1.json%27%20and%20trashed%20%3D%20false&orderBy=modifiedTime%20desc&pageSize=10&fields=nextPageToken,incompleteSearch,files(id){next}"))?)?;
        if page["incompleteSearch"].as_bool() == Some(true) {
            break;
        }
        if let Some(file) = page["files"]
            .as_array()
            .ok_or("Missing file list.")?
            .first()
        {
            let raw = get(&format!("/drive/v3/files/{}?alt=media", id(&file["id"])?))?;
            Book::parse(&raw).map_err(|_| "Invalid Drive backup. Neither copy was replaced.")?;
            return Ok((owner, raw));
        }
        let token = page["nextPageToken"].as_str().unwrap_or("");
        if token.is_empty() {
            return Ok((owner, String::new()));
        }
        next = format!(
            "&pageToken={}",
            token
                .bytes()
                .map(|b| format!("%{b:02X}"))
                .collect::<String>()
        );
    }
    Err("Incomplete Drive search. Please retry.".into())
}
pub fn upload(
    h: &impl Http,
    owner: &str,
    own: &str,
    local: &str,
    expected: &str,
) -> Result<String> {
    Book::parse(local)?;
    if fetch(h, owner)?.1 != expected {
        return Err("Drive changed. Sync again to compare copies.".into());
    }
    let mime = "application/json; charset=UTF-8";
    if safe(own) {
        let res = h.request(
            "PATCH",
            &format!("/upload/drive/v3/files/{own}?uploadType=media&fields=id"),
            mime,
            local,
        )?;
        if res.0 != 404 {
            return id(&json(&ok(res)?)?["id"]);
        }
    }
    let b = unique('b');
    let metadata = r#"{"name":"my-expenses-v1.json","parents":["appDataFolder"],"mimeType":"application/json"}"#;
    let body=format!("--{b}\r\nContent-Type: {mime}\r\n\r\n{metadata}\r\n--{b}\r\nContent-Type: {mime}\r\n\r\n{local}\r\n--{b}--\r\n");
    let res = h.request(
        "POST",
        "/upload/drive/v3/files?uploadType=multipart&fields=id",
        &format!("multipart/related; boundary={b}"),
        &body,
    )?;
    id(&json(&ok(res)?)?["id"])
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    #[test]
    fn conflict_rules() {
        let last = digest("base");
        for (phone, cloud, want) in [
            ("base", "new", Plan::Download),
            ("new", "base", Plan::Upload),
            ("", "new", Plan::Download),
            ("new", "other", Plan::Conflict),
            ("new", "", Plan::Conflict),
            ("same", "same", Plan::Current),
        ] {
            assert_eq!(decide(phone, cloud, &last), want);
        }
        assert_eq!(decide("new", "", ""), Plan::Upload)
    }
    struct Mock(RefCell<Vec<(&'static str, i32, &'static str)>>);
    impl Http for Mock {
        fn request(&self, m: &str, _: &str, _: &str, b: &str) -> Result<(i32, String)> {
            let (method, n, text) = self.0.borrow_mut().remove(0);
            assert_eq!(m, method);
            if m == "POST" {
                assert!(b.contains("appDataFolder"))
            }
            Ok((n, text.into()))
        }
    }
    const USER: (&str, i32, &str) = ("GET", 200, r#"{"user":{"permissionId":"abc"}}"#);
    #[test]
    fn account_and_upload() {
        assert!(!safe("../profile"));
        assert!(fetch(&Mock(RefCell::new(vec![USER])), "other").is_err());
        let mock = Mock(RefCell::new(vec![
            USER,
            ("GET", 200, r#"{"files":[],"nextPageToken":"a+"}"#),
            ("GET", 200, r#"{"files":[]}"#),
            ("PATCH", 404, ""),
            ("POST", 200, r#"{"id":"new_file"}"#),
        ]));
        assert_eq!(
            upload(
                &mock,
                "abc",
                "old",
                &serde_json::to_string(&Book::default()).unwrap(),
                ""
            )
            .unwrap(),
            "new_file"
        );
    }

    #[test]
    fn reject_invalid_or_changed_cloud_before_upload() {
        const LIST: (&str, i32, &str) = ("GET", 200, r#"{"files":[{"id":"newest"}]}"#);
        const VALID: &str = r#"{"budget":100,"entries":[],"cats":[]}"#;
        let bad = Mock(RefCell::new(vec![USER, LIST, ("GET", 200, "{}")]));
        assert!(fetch(&bad, "abc").is_err());
        let changed = Mock(RefCell::new(vec![USER, LIST, ("GET", 200, VALID)]));
        assert!(upload(&changed, "abc", "mine", VALID, "older snapshot").is_err());
        assert!(changed.0.borrow().is_empty());
        let incomplete = Mock(RefCell::new(vec![
            USER,
            ("GET", 200, r#"{"incompleteSearch":true,"files":[]}"#),
        ]));
        assert!(fetch(&incomplete, "abc").is_err());
    }
}
