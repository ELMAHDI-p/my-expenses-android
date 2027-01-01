//! Local display strings only. Persisted records and protocol values stay unchanged.
use crate::{
    model::Day,
    platform::{Env, Obj},
    Result,
};
use chrono::Datelike;
use std::{cell::Cell, collections::HashMap, sync::LazyLock};
pub const LANGUAGES: [(&str, &str); 4] = [
    ("en", "English"),
    ("fr", "Français"),
    ("ar", "العربية"),
    ("ary", "Moroccan Darija · الدارجة المغربية"),
];
thread_local! {static LANGUAGE:Cell<usize>=const{Cell::new(0)};}
pub fn index() -> usize {
    LANGUAGE.get()
}
pub fn code() -> &'static str {
    LANGUAGES[index()].0
}
pub fn rtl() -> bool {
    index() >= 2
}
pub fn select(value: &str) {
    LANGUAGE.set(
        LANGUAGES
            .iter()
            .position(|(key, _)| *key == value)
            .unwrap_or_default(),
    );
}
pub fn load(e: &Env, a: &Obj) -> Result {
    select(&e.get(&e.pref(a, "appearance")?, "language", "en")?);
    Ok(())
}
const TEXT: &str = include_str!("strings.tsv");
static WORDS: LazyLock<HashMap<&str, [&str; 3]>> = LazyLock::new(|| {
    TEXT.lines()
        .map(|line| {
            let mut cells = line.split('\t');
            (
                cells.next().unwrap(),
                std::array::from_fn(|_| cells.next().unwrap()),
            )
        })
        .collect()
});
pub fn tr(s: &str) -> &str {
    match index() {
        0 => s,
        i => WORDS.get(s).map_or(s, |row| row[i - 1]),
    }
}
// Replace template slots only. Never interpret the contents of a user field.
pub fn phrase(key: &str, values: &[&dyn std::fmt::Display]) -> String {
    use std::fmt::Write;
    let mut parts = tr(key).split("{}");
    let mut out = parts.next().unwrap().to_owned();
    for value in values {
        let _ = write!(&mut out, "{value}{}", parts.next().unwrap_or_default());
    }
    out
}
pub fn decimal(value: String) -> String {
    if code() == "fr" {
        value.replace('.', ",")
    } else {
        value
    }
}
pub fn expenses(n: usize) -> String {
    match index() {
        2 | 3 => format!("{}  {n}", tr("Expenses")),
        _ => format!("{n} {}", tr(if n == 1 { "expense" } else { "expenses" })),
    }
}
const MONTHS: [[&str; 12]; 4] = [
    [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ],
    [
        "يناير",
        "فبراير",
        "مارس",
        "أبريل",
        "مايو",
        "يونيو",
        "يوليو",
        "أغسطس",
        "سبتمبر",
        "أكتوبر",
        "نوفمبر",
        "ديسمبر",
    ],
    [
        "يناير",
        "فبراير",
        "مارس",
        "أبريل",
        "ماي",
        "يونيو",
        "يوليوز",
        "غشت",
        "شتنبر",
        "أكتوبر",
        "نونبر",
        "دجنبر",
    ],
];
const SHORT: [[&str; 12]; 4] = [
    [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ],
    [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ],
    MONTHS[2],
    MONTHS[3],
];
const WEEK: [[&str; 7]; 4] = [
    ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
    ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."],
    [
        "الاثنين",
        "الثلاثاء",
        "الأربعاء",
        "الخميس",
        "الجمعة",
        "السبت",
        "الأحد",
    ],
    [
        "التنين",
        "التلات",
        "الربع",
        "الخميس",
        "الجمعة",
        "السبت",
        "الحد",
    ],
];
pub fn initials() -> [&'static str; 7] {
    match index() {
        0 => ["M", "T", "W", "T", "F", "S", "S"],
        1 => ["L", "M", "M", "J", "V", "S", "D"],
        _ => ["ن", "ث", "ر", "خ", "ج", "س", "ح"],
    }
}
pub fn date(d: Day, pattern: &str) -> String {
    let lang = index();
    let m = d.month0() as usize;
    pattern
        .replace("%B", MONTHS[lang][m])
        .replace("%b", SHORT[lang][m])
        .replace(
            "%a",
            WEEK[lang][d.weekday().num_days_from_monday() as usize],
        )
        .replace("%Y", &format!("{:04}", d.year()))
        .replace("%d", &format!("{:02}", d.day()))
        .replace(", ", if rtl() { "، " } else { ", " })
}
/// A date picker changes the accounting day, never the time the user saved.
pub fn entry_stamp(day: Day, added: crate::model::AddedAt) -> String {
    let time = added.format("%H:%M:%S");
    if day == added.date_naive() {
        return time.to_string();
    }
    let when = date(
        added.date_naive(),
        if added.year() == day.year() {
            "%d %b"
        } else {
            "%d %b %Y"
        },
    );
    phrase("Added {}", &[&format!("{when} · {time}")])
}
pub fn stamp(e: &Env, ms: u64, year: bool) -> Result<String> {
    let d = e.date(ms, "yyyy-MM-dd")?.parse::<Day>()?;
    let time = e.date(ms, "HH:mm")?;
    Ok(format!(
        "{}  ·  {time}",
        date(d, if year { "%d %b %Y" } else { "%d %b" })
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translations_complete() {
        assert_eq!(WORDS.len(), TEXT.lines().count());
        for line in TEXT.lines() {
            let parts: Vec<_> = line.split('\t').collect();
            assert_eq!(parts.len(), 4, "{line}");
            for value in &parts {
                assert!(!value.trim().is_empty());
                assert_eq!(
                    parts[0].matches("{}").count(),
                    value.matches("{}").count(),
                    "{line}"
                );
            }
        }
        for &(_, name) in crate::currency::UNITS {
            assert!(WORDS.contains_key(name), "{name}")
        }
    }
    #[test]
    fn calendars_and_templates() {
        let d = Day::from_ymd_opt(2026, 12, 31).unwrap();
        for (lang, month) in [
            ("en", "December"),
            ("fr", "décembre"),
            ("ar", "ديسمبر"),
            ("ary", "دجنبر"),
        ] {
            select(lang);
            assert_eq!(date(d, "%B %Y"), format!("{month} 2026"));
            assert_eq!(rtl(), matches!(lang, "ar" | "ary"));
            assert!(phrase("Symbols for {}", &[&"{}"]).ends_with("{}"));
        }
        select("unknown");
        assert_eq!(code(), "en");
    }

    #[test]
    fn locale_changes_are_display_only() {
        use crate::model::{amount, Book, Category};
        let b = Book::default();
        let original = serde_json::to_string(&b).unwrap();
        let mut custom = Category::draft(7);
        custom.id = "user-1".into();
        custom.name = "Bread".into();
        for (lang, name) in [
            ("fr", "Pain"),
            ("ar", "خبز"),
            ("ary", "الخبز"),
            ("en", "Bread"),
        ] {
            select(lang);
            assert_eq!(b.cats[0].display(), name);
            assert_eq!(custom.display(), "Bread");
            assert_eq!(serde_json::to_string(&b).unwrap(), original);
        }
        for number in ["12.50", "12,50", "١٢٫٥٠", "۱۲٫۵۰"] {
            assert_eq!(amount(number).unwrap(), 12.5)
        }
        assert!(amount("١٢٫٥٠٠").is_err());
        select("fr");
        assert_eq!(b.money(1250), "12,50 DH");
        assert_eq!(crate::currency::choices("dollar")[0].0, "USD");
        select("ary");
        assert_eq!(crate::currency::choices("درهم")[0].0, "MAD");
        select("en");
    }
    #[test]
    fn time_of_entry_and_backdated_labels() {
        let added = "2026-12-12T00:05:07+01:00"
            .parse::<crate::model::AddedAt>()
            .unwrap();
        for code in ["en", "fr", "ar", "ary"] {
            select(code);
            assert_eq!(entry_stamp(added.date_naive(), added), "00:05:07");
            let label = entry_stamp("2025-12-12".parse().unwrap(), added);
            assert!(label.contains("2026") && label.contains("00:05:07"));
            if code != "en" {
                assert!(!label.contains("Added"));
            }
        }
        select("en");
    }
    #[test]
    fn reports_keep_notes_and_translated_formula_references() {
        use crate::model::{Book, Entry};
        use std::io::{Cursor, Read};
        let mut b = Book::default();
        let day: Day = "2026-12-12".parse().unwrap();
        let note = "Coffee 123 · خبز · Journal[Date] · Daily!test";
        b.entries.push(Entry {
            details: Default::default(),
            id: "demo".into(),
            added_at: Some("2026-12-12T19:05:07+01:00".parse().unwrap()),
            legacy_added_at: None,
            cat: b.first(),
            date: day,
            amt: 12.5,
            note: Some(note.into()),
        });
        for lang in ["fr", "ar", "ary"] {
            select(lang);
            let bytes = crate::excel::workbook(&b, day, day).unwrap();
            let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
            let mut part = |name| {
                let mut s = String::new();
                archive
                    .by_name(name)
                    .unwrap()
                    .read_to_string(&mut s)
                    .unwrap();
                s
            };
            let workbook = part("xl/workbook.xml");
            let logs = part("xl/worksheets/sheet2.xml");
            let days = part("xl/worksheets/sheet3.xml");
            let chart = part("xl/charts/chart1.xml");
            let table = part("xl/tables/table1.xml");
            assert!(table.contains("A5:E6") && table.contains(tr("Added at")));
            assert!(logs.contains(tr("Added at")) && logs.contains(r#"r="E6" s="47""#));
            assert!(workbook.contains(tr("Entries")));
            assert!(logs.contains(note) && logs.contains(tr("Bread")));
            assert_eq!(logs.contains("rightToLeft=\"1\""), rtl());
            assert!(days.contains(&format!("Journal[{}]", tr("Amount"))));
            assert!(chart.contains(&format!("'{}'!$C$5", tr("Daily"))));
            let pdf = crate::reports::pdf(&b, day, day, false).unwrap();
            assert!(pdf.starts_with(b"%PDF-"));
            if let Some(dir) = std::env::var_os("TEST_LANG_REPORTS") {
                let dir = std::path::PathBuf::from(dir);
                std::fs::write(dir.join(format!("{lang}.pdf")), pdf).unwrap();
                std::fs::write(dir.join(format!("{lang}.xlsx")), bytes).unwrap();
            }
        }
        select("en");
    }
}
