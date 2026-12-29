//! Storage and backup validation for My Expenses. The WebView cannot choose paths.
use jni::{
    objects::{JClass, JString},
    sys::{jboolean, jstring},
    JNIEnv,
};
use serde_json::Value;
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{self, Write},
    path::Path,
    ptr,
};

const DATA: &str = "expenses.json";
const MAX_SIZE: usize = 16 * 1024 * 1024;

fn valid_day(day: &str) -> bool {
    if day.len() != 10 || !day.is_ascii() {
        return false;
    }
    let fields: Vec<_> = day.split('-').collect();
    if fields.len() != 3
        || fields[0].len() != 4
        || fields[1].len() != 2
        || fields[2].len() != 2
        || !fields.iter().all(|f| f.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    let year = fields[0].parse::<u32>().unwrap_or_default();
    let month = fields[1].parse::<u32>().unwrap_or_default();
    let date = fields[2].parse::<u32>().unwrap_or_default();
    let max = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    year >= 100 && (1..=max).contains(&date)
}

fn valid(text: &str) -> bool {
    if text.len() > MAX_SIZE {
        return false;
    }
    let Ok(root) = serde_json::from_str::<Value>(text) else {
        return false;
    };
    let (Some(cats), Some(entries), Some(budget)) = (
        root["cats"].as_array(),
        root["entries"].as_array(),
        root["budget"].as_f64(),
    ) else {
        return false;
    };
    let mut ids = HashSet::new();
    let mut keys = HashSet::new();
    let amount_ok = |a: f64| a.is_finite() && (0.0..=90_071_992_547_409.9).contains(&a);
    amount_ok(budget)
        && cats.iter().all(|c| {
            let (Some(id), Some(name), Some(color)) =
                (c["id"].as_str(), c["name"].as_str(), c["color"].as_str())
            else {
                return false;
            };
            !id.is_empty()
                && ids.insert(id)
                && !name.trim().is_empty()
                && color.len() == 7
                && color.starts_with('#')
                && color[1..].bytes().all(|b| b.is_ascii_hexdigit())
        })
        && entries.iter().all(|e| {
            let (Some(id), Some(cat), Some(day), Some(amt)) = (
                e["id"].as_str(),
                e["cat"].as_str(),
                e["date"].as_str(),
                e["amt"].as_f64(),
            ) else {
                return false;
            };
            !id.is_empty()
                && keys.insert(id)
                && ids.contains(cat)
                && valid_day(day)
                && amount_ok(amt)
                && amt > 0.0
                && (e["note"].is_null() || e["note"].is_string())
        })
}

fn load(dir: &Path) -> io::Result<String> {
    match fs::read_to_string(dir.join(DATA)) {
        Ok(text) if valid(&text) => Ok(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e),
        _ => Err(io::ErrorKind::InvalidData.into()),
    }
}

fn save(dir: &Path, text: &str) -> io::Result<()> {
    if !valid(text) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let scratch = dir.join("expenses.tmp");
    let mut file = File::create(&scratch)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(&scratch, dir.join(DATA))
}

fn string(env: &mut JNIEnv, s: JString) -> Option<String> {
    env.get_string(&s).ok().map(Into::into)
}

#[no_mangle]
pub extern "system" fn Java_app_myexpenses_MainActivity_readData(
    mut env: JNIEnv,
    _: JClass,
    directory: JString,
) -> jstring {
    string(&mut env, directory)
        .and_then(|d| load(Path::new(&d)).ok())
        .and_then(|s| env.new_string(s).ok())
        .map(|s| s.into_raw())
        .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_app_myexpenses_MainActivity_writeData(
    mut env: JNIEnv,
    _: JClass,
    directory: JString,
    json: JString,
) -> jboolean {
    let (Some(dir), Some(text)) = (string(&mut env, directory), string(&mut env, json)) else {
        return 0;
    };
    save(Path::new(&dir), &text).is_ok() as jboolean
}

#[no_mangle]
pub extern "system" fn Java_app_myexpenses_MainActivity_validBackup(
    mut env: JNIEnv,
    _: JClass,
    json: JString,
) -> jboolean {
    string(&mut env, json).is_some_and(|s| valid(&s)) as jboolean
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = r##"{"budget":2000,"cats":[{"id":"c1","name":"Légumes","color":"#123ABC"}],"entries":[{"id":"e1","date":"2024-02-29","cat":"c1","amt":45.50,"note":"Market 🥕"}]}"##;
    #[test]
    fn checks_backups() {
        assert!(valid(SAMPLE));
        assert!(!valid(&SAMPLE.replace("2024", "2025")));
        assert!(!valid(&SAMPLE.replace("45.50", "-1")));
        assert!(!valid(&SAMPLE.replace("#123ABC", "not-rgb")));
        assert!(!valid(&SAMPLE.replacen("c1", "c2", 1)));
        assert!(!valid("{}"));
        if let Some(file) = std::env::var_os("TEST_BACKUP") {
            assert!(valid(&fs::read_to_string(file).unwrap()));
        }
    }

    #[test]
    fn keeps_previous_data_on_invalid_write() {
        let dir = std::env::temp_dir().join(format!("expenses-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        assert_eq!(load(&dir).unwrap(), "");
        save(&dir, SAMPLE).unwrap();
        assert!(save(&dir, "malformed").is_err());
        assert_eq!(load(&dir).unwrap(), SAMPLE);
        fs::remove_file(dir.join(DATA)).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
