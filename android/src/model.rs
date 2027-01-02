use crate::Result;
use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{Read, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
pub type Day = NaiveDate;
pub type Money = i128;
pub const LIMIT: usize = 16 * 1024 * 1024;
pub const COLORS: [&str; 12] = [
    "#1F6F6B", "#E9A23B", "#6BAA75", "#D96C4F", "#4C78A8", "#8E6BBF", "#A0A7A7", "#C9B037",
    "#B5527C", "#2A9D8F", "#E76F51", "#7B8CDE",
];
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
pub fn month(date: Day) -> Day {
    date.with_day(1).unwrap()
}
pub fn shift(date: Day, n: i32) -> Day {
    month(date)
        .checked_add_months(chrono::Months::new(n.max(0) as u32))
        .and_then(|d| d.checked_sub_months(chrono::Months::new((-n).max(0) as u32)))
        .filter(|d| (100..=9999).contains(&d.year()))
        .unwrap_or(month(date))
}
pub fn days(d: Day) -> u32 {
    (28..=31).rev().find(|x| d.with_day(*x).is_some()).unwrap()
}
pub fn elapsed_days(m: Day, today: Day) -> u32 {
    match month(m).cmp(&month(today)) {
        std::cmp::Ordering::Equal => today.day(),
        std::cmp::Ordering::Greater => 1,
        std::cmp::Ordering::Less => days(m),
    }
}
pub fn cents(n: f64) -> Money {
    (n * 100.).round() as Money
}
pub fn format_amount(n: Money) -> String {
    let abs = n.abs();
    let s = if abs % 100 == 0 {
        format!("{}", abs / 100)
    } else {
        format!("{}.{:02}", abs / 100, abs % 100)
    };
    if n < 0 {
        format!("-{s}")
    } else {
        s
    }
}
fn default_currency() -> String {
    "MAD".into()
}
pub fn normalize_number(s: &str) -> String {
    s.trim()
        .chars()
        .map(|c| match c {
            ',' | '٫' => '.',
            '٠'..='٩' => char::from(b'0' + (c as u32 - 0x660) as u8),
            '۰'..='۹' => char::from(b'0' + (c as u32 - 0x6f0) as u8),
            _ => c,
        })
        .collect()
}
pub fn amount(s: &str) -> Result<f64> {
    let text = normalize_number(s);
    let (whole, frac) = text.split_once('.').unwrap_or((&text, ""));
    if (whole.is_empty() && frac.is_empty())
        || frac.len() > 2
        || !whole
            .bytes()
            .chain(frac.bytes())
            .all(|c| c.is_ascii_digit())
    {
        return Err("Use a positive amount with up to two decimal places.".into());
    }
    let n = text.parse::<f64>()?;
    if !valid_amount(n) {
        return Err("Amount is too large.".into());
    }
    Ok(n)
}
fn valid_amount(a: f64) -> bool {
    (0.0..=90_071_992_547_409.9).contains(&a)
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub color: String,
    // Empty keeps the automatic icon and preserves the original JSON format.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub symbols: Vec<String>,
}
impl Category {
    // Match both the stable default ID and a known built-in label. Never
    // translate custom input, even when it matches a button or symbol.
    pub fn display(&self) -> &str {
        let key = match (self.id.as_str(), self.name.as_str()) {
            ("c0", "Bread" | "Pain") => "Bread",
            ("c1", "Vegetables" | "Légumes") => "Vegetables",
            ("c2", "Fruit" | "Fruits") => "Fruit",
            ("c3", "Meat & fish" | "Viande & poisson" | "Viande et poisson") => "Meat & fish",
            ("c4", "Groceries" | "Épicerie") => "Groceries",
            ("c5", "Rent" | "Loyer") => "Rent",
            ("c6", "Transport") => "Transport",
            ("c7", "Phone & internet" | "Téléphone & internet" | "Téléphone et internet") => {
                "Phone & internet"
            }
            ("c8", "Other" | "Autre") => "Other",
            _ => return &self.name,
        };
        if crate::i18n::index() == 0 {
            return &self.name;
        }
        crate::i18n::tr(key)
    }
    pub fn draft(index: usize) -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            color: COLORS[index % COLORS.len()].into(),
            symbols: vec![],
        }
    }
    pub fn toggle(&mut self, key: &str) -> Result {
        if let Some(i) = self.symbols.iter().position(|s| s == key) {
            self.symbols.remove(i);
        } else {
            if self.symbols.len() >= crate::symbols::MAX {
                return Err(
                    "Choose up to three symbols. Tap a selected symbol to remove it.".into(),
                );
            }
            if crate::symbols::lookup(key).is_none() {
                return Err("Unknown symbol.".into());
            }
            self.symbols.push(key.into());
        }
        Ok(())
    }
}
pub type AddedAt = DateTime<FixedOffset>;

/// Keep the offset in effect at the instant of saving, even after travel or a restore.
pub fn local_instant(ms: i64, offset_ms: i32) -> Option<AddedAt> {
    let offset = FixedOffset::east_opt(offset_ms / 1000)?;
    Some(DateTime::<Utc>::from_timestamp_millis(ms)?.with_timezone(&offset))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    #[serde(default, skip_serializing_if = "crate::finance::Details::empty")]
    pub details: crate::finance::Details,
    pub id: String,
    pub date: Day,
    #[serde(default, rename = "addedAt", skip_serializing_if = "Option::is_none")]
    pub added_at: Option<AddedAt>,
    // Pre-2.8.1 IDs carry an instant but no zone. Never write the viewing
    // device's inferred offset into an older record or its backup.
    #[serde(skip)]
    pub legacy_added_at: Option<AddedAt>,
    pub cat: String,
    pub amt: f64,
    #[serde(default)]
    pub note: Option<String>,
}
impl Entry {
    pub fn added(&self) -> Option<AddedAt> {
        self.added_at.or(self.legacy_added_at)
    }
    pub fn legacy_millis(&self) -> Option<i64> {
        if self.added().is_some() {
            return None;
        }
        let key = self.id.strip_prefix('e')?;
        if !key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        {
            return None;
        }
        let ms = match key.len() {
            // Rust unique('e') used lowercase hexadecimal Unix nanoseconds.
            16 => i64::from_str_radix(key, 16).ok()? / 1_000_000,
            // Legacy HTML used Date.now().toString(36) and a 3-character suffix.
            11 => i64::from_str_radix(&key[..8], 36).ok()?,
            _ => return None,
        };
        // Only accept plausible app-era dates, never a short or arbitrary ID.
        (1_577_836_800_000..4_102_444_800_000)
            .contains(&ms)
            .then_some(ms)
    }
    pub fn note(&self) -> &str {
        self.note.as_deref().unwrap_or("")
    }
    pub fn value(&self) -> Money {
        cents(self.amt)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Book {
    #[serde(default, skip_serializing_if = "crate::finance::Ledger::empty")]
    pub ledger: crate::finance::Ledger,
    pub cats: Vec<Category>,
    pub entries: Vec<Entry>,
    pub budget: f64,
    #[serde(default = "default_currency")]
    pub currency: String,
    #[serde(default)]
    pub ts: u64,
}
impl Default for Book {
    fn default() -> Self {
        let names = [
            "Bread",
            "Vegetables",
            "Fruit",
            "Meat & fish",
            "Groceries",
            "Rent",
            "Transport",
            "Phone & internet",
            "Other",
        ];
        Self {
            ledger: Default::default(),
            cats: names
                .iter()
                .enumerate()
                .map(|(i, n)| Category {
                    id: format!("c{i}"),
                    name: n.to_string(),
                    ..Category::draft(i)
                })
                .collect(),
            entries: vec![],
            budget: 2000.,
            currency: default_currency(),
            ts: 0,
        }
    }
}
pub fn color(s: &str) -> Option<u32> {
    (s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(&s[1..], 16).ok())
        .flatten()
}
pub fn total<'a>(items: impl IntoIterator<Item = &'a Entry>) -> Money {
    items.into_iter().map(Entry::value).sum()
}
pub fn unique(prefix: char) -> String {
    // Batch imports may generate more than one ID per clock tick.
    use std::sync::atomic::{AtomicU64, Ordering};
    static LAST: AtomicU64 = AtomicU64::new(0);
    let clock = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    let mut prev = LAST.load(Ordering::Relaxed);
    loop {
        let id = clock.max(prev.saturating_add(1));
        match LAST.compare_exchange_weak(prev, id, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return format!("{prefix}{id:x}"),
            Err(observed) => prev = observed,
        }
    }
}
impl Book {
    pub fn unit(&self) -> &str {
        if self.currency == "MAD" {
            "DH"
        } else {
            &self.currency
        }
    }
    pub fn money(&self, n: Money) -> String {
        if crate::device::masked() {
            return "••••".into();
        }
        format!("{} {}", crate::i18n::decimal(format_amount(n)), self.unit())
    }
    pub fn parse(raw: &str) -> Result<Self> {
        if raw.len() > LIMIT {
            return Err("Backup exceeds 16 MB.".into());
        }
        let book: Self = serde_json::from_str(raw)?;
        let mut cats = HashSet::new();
        let mut ids = HashSet::new();
        if crate::currency::name(&book.currency).is_none()
            || !valid_amount(book.budget)
            || !book.cats.iter().all(|c| {
                !c.id.is_empty()
                    && cats.insert(&c.id)
                    && !c.name.trim().is_empty()
                    && color(&c.color).is_some()
                    && crate::symbols::valid(&c.symbols)
            })
            || !book.entries.iter().all(|e| {
                !e.id.is_empty()
                    && ids.insert(&e.id)
                    && cats.contains(&e.cat)
                    && (100..=9999).contains(&e.date.year())
                    && e.added_at.is_none_or(|t| (100..=9999).contains(&t.year()))
                    && valid_amount(e.amt)
                    && e.amt > 0.
            })
        {
            return Err("Invalid expense data.".into());
        }
        book.validate_ledger()?;
        Ok(book)
    }
    pub fn category(&self, id: &str) -> &Category {
        self.cats
            .iter()
            .find(|c| c.id == id)
            .expect("validated category")
    }
    pub fn first(&self) -> String {
        self.cats.first().map(|c| c.id.clone()).unwrap_or_default()
    }
    pub fn in_month(&self, m: Day) -> impl Iterator<Item = &Entry> {
        self.entries
            .iter()
            .filter(move |e| month(e.date) == month(m))
    }
    pub fn ranks(&self, m: Day) -> Vec<(&Category, usize, Money)> {
        let mut sums = HashMap::new();
        for e in self.in_month(m) {
            let t = sums.entry(&e.cat).or_insert((0, 0));
            t.0 += 1;
            t.1 += e.value()
        }
        let mut rows: Vec<_> = self
            .cats
            .iter()
            .filter_map(|c| sums.get(&c.id).map(|&(n, a)| (c, n, a)))
            .collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.2));
        rows
    }
    pub fn trend(&self, m: Day, mode: usize) -> Vec<Money> {
        if mode == 2 {
            return (-11..=0)
                .map(|i| total(self.in_month(shift(m, i))))
                .collect();
        }
        let mut v = vec![0; days(m) as usize];
        for e in self.in_month(m) {
            v[e.date.day0() as usize] += e.value()
        }
        if mode == 0 {
            let mut sum = 0;
            for a in &mut v {
                sum += *a;
                *a = sum
            }
        }
        v
    }
}
/// Preserve original bytes for the v1.2 sync digest until an actual edit.
pub fn read(dir: &Path) -> Result<String> {
    match File::open(dir.join("expenses.json")) {
        Ok(f) => {
            let mut s = String::new();
            f.take(LIMIT as u64 + 1).read_to_string(&mut s)?;
            Book::parse(&s)?;
            Ok(s)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e.into()),
    }
}
pub fn replace(dir: &Path, expected: &str, next: &str) -> Result {
    Book::parse(next)?;
    fs::create_dir_all(dir)?;
    if read(dir)? != expected {
        return Err("Records changed. Reopen the app before saving.".into());
    }
    let scratch = dir.join("expenses.tmp");
    let mut file = File::create(&scratch)?;
    file.write_all(next.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(scratch, dir.join("expenses.json"))?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = r##"{"budget":2000,"cats":[{"id":"c1","name":"Légumes","color":"#123ABC"}],"entries":[{"id":"e1","date":"2024-02-29","cat":"c1","amt":45.50,"note":"Market 🥕"}]}"##;
    #[test]
    fn legacy_data() {
        let b = Book::parse(SAMPLE).unwrap();
        let d = b.entries[0].date;
        assert_eq!(b.trend(d, 0)[28], 4550);
        assert_eq!(b.trend(d, 2)[11], 4550);
        assert_eq!(b.ranks(d)[0].2, 4550);
        for s in [
            SAMPLE.replace("2024", "2025"),
            SAMPLE.replace("45.50", "-1"),
            SAMPLE.replace("#123ABC", "invalid"),
            SAMPLE.replacen("c1", "c2", 1),
        ] {
            assert!(Book::parse(&s).is_err())
        }
        if let Some(file) = std::env::var_os("TEST_BACKUP") {
            let raw = fs::read_to_string(file).unwrap();
            let b = Book::parse(&raw).unwrap();
            assert_eq!(
                Book::parse(&serde_json::to_string(&b).unwrap())
                    .unwrap()
                    .entries
                    .len(),
                b.entries.len()
            )
        }
    }
    #[test]
    fn creation_time_survives_restore_without_moving_the_expense() {
        let mut book = Book::parse(SAMPLE).unwrap();
        let added = local_instant(1_735_689_600_123, -3_600_000).unwrap();
        assert_eq!(added.to_rfc3339(), "2024-12-31T23:00:00.123-01:00");
        book.entries[0].added_at = Some(added);
        book.entries[0].id = "e1816687ec7abd4c0".into();
        let raw = serde_json::to_string(&book).unwrap();
        assert!(raw.contains(r#""addedAt":"2024-12-31T23:00:00.123-01:00""#));
        let restored = Book::parse(&raw).unwrap();
        let row = &restored.entries[0];
        assert_eq!(row.added().unwrap().to_rfc3339(), added.to_rfc3339());
        assert_eq!(row.legacy_millis(), None);
        assert_eq!(row.date.to_string(), "2024-02-29");
        assert_eq!(restored.trend(row.date, 0)[28], 4550);
        assert!(Book::parse(&raw.replace("23:00:00", "25:10:10")).is_err());
    }
    #[test]
    fn original_id_times_are_display_only() {
        let mut book = Book::parse(SAMPLE).unwrap();
        let row = &mut book.entries[0];
        for id in [
            "e1",
            "external-id",
            "e00000000xyz",
            "e1816687ec7abd4cx",
            "e0000000😀",
        ] {
            row.id = id.into();
            assert_eq!(row.legacy_millis(), None);
        }
        for id in ["em5d4rurfabc", "e1816687ec7abd4c0"] {
            row.id = id.into();
            assert_eq!(row.legacy_millis(), Some(1_735_689_600_123));
        }
        row.legacy_added_at = local_instant(row.legacy_millis().unwrap(), 3_600_000);
        assert_eq!(
            row.added().unwrap().to_rfc3339(),
            "2025-01-01T01:00:00.123+01:00"
        );
        let json = serde_json::to_value(row).unwrap();
        assert_eq!(json.as_object().unwrap().len(), 5);
        assert!(json.get("addedAt").is_none());
    }
    #[test]
    fn protected_writes() {
        let dir = std::env::temp_dir().join(unique('t'));
        replace(&dir, "", SAMPLE).unwrap();
        assert!(replace(&dir, SAMPLE, "broken").is_err());
        assert!(replace(&dir, "", SAMPLE).is_err());
        assert_eq!(read(&dir).unwrap(), SAMPLE);
        fs::remove_file(dir.join("expenses.json")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn currency_roundtrip() {
        let mut b = Book::parse(SAMPLE).unwrap();
        assert_eq!(b.unit(), "DH");
        let before = total(&b.entries);
        b.currency = "USD".into();
        let json = serde_json::to_string(&b).unwrap();
        let copy = Book::parse(&json).unwrap();
        assert_eq!(copy.money(999), "9.99 USD");
        assert_eq!(total(&copy.entries), before);
        assert!(Book::parse(&json.replace("USD", "bad")).is_err());
    }
    #[test]
    fn decimal_input() {
        assert_eq!(cents(amount("0,29").unwrap()), 29);
        assert!(amount("-20").is_err());
        assert!(amount("12.345").is_err());
        assert_eq!(Book::default().money(-350), "-3.50 DH");
    }
}
