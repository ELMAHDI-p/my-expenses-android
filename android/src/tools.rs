//! Android document actions. A selected document never writes into the book
//! until the user reviews the import and explicitly confirms it.
use crate::{
    app::{profile, App, Done},
    finance::*,
    i18n::tr,
    model::*,
    planner::{parse_day, Op, Panel},
    platform::{Env, Obj},
    Result,
};
use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit, Nonce};
use chrono::{Datelike, Duration};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

pub fn snapshot(dir: &Path, old: &str) {
    if old.is_empty() {
        return;
    }
    let tmp = dir.join("prior.tmp");
    if fs::write(&tmp, old).is_err() {
        return;
    }
    for n in (1..=2).rev() {
        let _ = fs::rename(
            dir.join(format!("prior{}", n - 1)),
            dir.join(format!("prior{n}")),
        );
    }
    let _ = fs::rename(tmp, dir.join("prior0"));
}
const MAGIC: &[u8] = b"MYEXP3\x01";
fn protect(data: &[u8], pass: &str, encrypt: bool) -> Result<Vec<u8>> {
    if pass.chars().count() < 10 {
        return Err("Use at least 10 characters.".into());
    }
    let mut salt = [0u8; 16];
    let mut iv = [0u8; 12];
    if encrypt {
        getrandom::getrandom(&mut salt).map_err(|_| "Cannot create backup.")?;
        getrandom::getrandom(&mut iv).map_err(|_| "Cannot create backup.")?;
    } else {
        if data.len() < 51 || !data.starts_with(MAGIC) {
            return Err("Invalid encrypted backup.".into());
        }
        salt.copy_from_slice(&data[7..23]);
        iv.copy_from_slice(&data[23..35]);
    }
    let mut key = [0; 32];
    pbkdf2::pbkdf2_hmac::<Sha256>(pass.as_bytes(), &salt, 600_000, &mut key);
    let aes = Aes256Gcm::new_from_slice(&key).map_err(|_| "Cannot create backup.")?;
    let nonce = Nonce::from_slice(&iv);
    if encrypt {
        let mut out = [MAGIC, &salt, &iv].concat();
        out.extend(
            aes.encrypt(nonce, data)
                .map_err(|_| "Cannot create backup.")?,
        );
        Ok(out)
    } else {
        Ok(aes
            .decrypt(nonce, &data[35..])
            .map_err(|_| "Wrong password or damaged backup.")?)
    }
}
fn safe(s: &str) -> String {
    if s.trim_start().starts_with(['=', '+', '-', '@']) || s.starts_with(['\r', '\n', '\t']) {
        format!("'{s}")
    } else {
        s.into()
    }
}
fn csv_bytes(b: &Book, rows: &[&Entry]) -> Result<Vec<u8>> {
    let mut out = csv::Writer::from_writer(Vec::new());
    out.write_record([
        "Date",
        "Category",
        "Description",
        "Amount",
        "Currency",
        "Wallet",
        "Subcategory",
        "Tags",
        "Added at",
    ])?;
    for x in rows {
        out.write_record([
            x.date.to_string(),
            safe(&b.category(&x.cat).name),
            safe(x.note()),
            format_amount(x.value()),
            b.currency.clone(),
            safe(b.ledger.name(x.details.wallet)),
            safe(&x.details.sub),
            safe(&x.details.tags),
            x.added().map(|t| t.to_rfc3339()).unwrap_or_default(),
        ])?;
    }
    Ok(out.into_inner()?)
}
fn parse_csv(b: &Book, data: &[u8]) -> Result<Vec<Entry>> {
    let raw = std::str::from_utf8(data)?.trim_start_matches('\u{feff}');
    let sep = if raw.lines().next().is_some_and(|s| s.contains(';')) {
        b';'
    } else {
        b','
    };
    let mut csv = csv::ReaderBuilder::new()
        .delimiter(sep)
        .trim(csv::Trim::All)
        .from_reader(raw.as_bytes());
    let h = csv.headers()?.clone();
    let index = |names: &[&str]| {
        h.iter()
            .position(|v| names.contains(&v.to_lowercase().as_str()))
    };
    let date = index(&["date", "date opération", "date opérationnelle", "التاريخ"])
        .ok_or("Check the CSV headers.")?;
    let amt = index(&["amount", "montant", "debit", "débit", "المبلغ"])
        .ok_or("Check the CSV headers.")?;
    let cat = index(&["category", "catégorie", "الفئة"]);
    let note = index(&["description", "note", "libellé", "merchant", "الوصف"]);
    let currency = index(&["currency", "devise"]);
    let tags = index(&["tags"]);
    let sub = index(&["subcategory"]);
    let wallet = index(&["wallet"]);
    let stamp = index(&["added at"]);
    let mut result = vec![];
    // Compare occurrence counts so two real identical purchases survive a round trip.
    let mut seen = std::collections::HashMap::new();
    for e in &b.entries {
        *seen
            .entry((
                e.date,
                e.value(),
                e.cat.clone(),
                e.note().to_string(),
                e.details.wallet,
            ))
            .or_insert(0usize) += 1;
    }
    for row in csv.records() {
        let row = row.map_err(|_| "Check the CSV headers.")?;
        let col = |idx: Option<usize>| idx.and_then(|i| row.get(i)).unwrap_or("");
        if !col(currency).is_empty() && !col(currency).eq_ignore_ascii_case(&b.currency) {
            return Err("CSV currency does not match.".into());
        }
        let d = row[date]
            .parse::<Day>()
            .or_else(|_| Day::parse_from_str(&row[date], "%d/%m/%Y"))
            .map_err(|_| "Use YYYY-MM-DD.")?;
        if row[amt].trim().is_empty() {
            continue;
        }
        let value = minor(row[amt].strip_prefix('-').unwrap_or(&row[amt]))?;
        let memo = col(note).to_string();
        let label = col(cat);
        let id = b
            .cats
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(label) || c.display().eq_ignore_ascii_case(label))
            .map(|c| c.id.clone())
            .unwrap_or_else(|| b.guess(&memo));
        if id.is_empty() {
            return Err("Choose a category.".into());
        }
        let w = (0..=b.ledger.wallets.len())
            .find(|i| b.ledger.name(*i) == col(wallet))
            .unwrap_or_default();
        let count = seen
            .entry((d, value as Money, id.clone(), memo.clone(), w))
            .or_default();
        if *count > 0 {
            *count -= 1;
        } else {
            result.push(Entry {
                id: unique('i'),
                cat: id,
                date: d,
                amt: value as f64 / 100.,
                note: Some(memo),
                added_at: col(stamp).parse().ok(),
                legacy_added_at: None,
                details: Details {
                    wallet: w,
                    tags: col(tags).into(),
                    sub: col(sub).into(),
                    source: "CSV".into(),
                },
            });
            if result.len() > 10000 {
                return Err("Import up to 10,000 rows at once.".into());
            }
        }
    }
    Ok(result)
}
// Local question grammar. Show the inferred filters so users can correct them.
pub fn question(b: &Book, raw: &str, today: Day) -> Result<(Day, Day, String)> {
    let query = raw.trim().to_lowercase();
    let contains = |words: &[&str]| words.iter().any(|w| query.contains(w));
    let category = b
        .cats
        .iter()
        .filter(|c| {
            query.contains(&c.name.to_lowercase()) || query.contains(&c.display().to_lowercase())
        })
        .max_by_key(|c| c.name.len());
    let term = if let Some(cat) = category {
        cat.display().to_string()
    } else if let Some(tag) = query.split_whitespace().find_map(|s| s.strip_prefix('#')) {
        tag.trim_end_matches(['?', '؟']).into()
    } else if contains(&[
        "total",
        "all expenses",
        "tout",
        "dépenses",
        "المصاريف",
        "المصروفات",
        "المجموع",
    ]) {
        String::new()
    } else {
        return Err("Use a category name, #tag or total.".into());
    };
    let (start, end) = if contains(&["yesterday", "hier", "البارح", "أمس"]) {
        let d = today - Duration::days(1);
        (d, d)
    } else if contains(&["today", "aujourd", "اليوم"]) {
        (today, today)
    } else if contains(&["week", "semaine", "سيمانة", "أسبوع"]) {
        let end = if contains(&["last", "derni", "اللي فات", "الماضي"]) {
            today - Duration::days(today.weekday().num_days_from_monday() as i64 + 1)
        } else {
            today
        };
        (
            end - Duration::days(end.weekday().num_days_from_monday() as i64),
            end,
        )
    } else if contains(&["year", "année", "العام", "السنة"]) {
        let yr = today.year()
            - if contains(&["last", "derni", "اللي فات", "الماضي"]) {
                1
            } else {
                0
            };
        (
            Day::from_ymd_opt(yr, 1, 1).unwrap(),
            Day::from_ymd_opt(yr, 12, 31).unwrap(),
        )
    } else {
        let first = shift(
            today,
            if contains(&["last", "dernier", "اللي فات", "الماضي"]) {
                -1
            } else {
                0
            },
        );
        (first, first.with_day(days(first)).unwrap())
    };
    Ok((start, end, term))
}
pub fn spoken(raw: &str, today: Day) -> Result<(Money, String, Day)> {
    let normalized = normalize_number(raw);
    let words: Vec<_> = normalized.split_whitespace().collect();
    let mut when = today;
    let mut candidates = vec![];
    for (i, t) in words.iter().enumerate() {
        let word = t.to_lowercase();
        if ["yesterday", "hier", "أمس", "البارح"].contains(&word.as_str()) {
            when = today - Duration::days(1);
            continue;
        }
        if let Ok(d) = t
            .parse::<Day>()
            .or_else(|_| Day::parse_from_str(t, "%d/%m/%Y"))
        {
            when = d;
            continue;
        }
        if t.contains(':') || t.contains('/') || t.contains('*') {
            continue;
        }
        let digits = t.trim_matches(|c: char| !c.is_ascii_digit());
        if let Ok(v) = minor(digits) {
            let near = words[i.saturating_sub(1)..=(i + 1).min(words.len() - 1)]
                .join(" ")
                .to_lowercase();
            let weight = if ["dh", "mad", "درهم", "dhs", "dirham", "eur", "usd", "دراهم"]
                .iter()
                .any(|s| near.contains(s))
            {
                3
            } else if digits.contains('.') {
                2
            } else {
                1
            };
            candidates.push((weight, i, v))
        }
    }
    let (_, i, n) = candidates
        .into_iter()
        .max_by_key(|c| c.0)
        .ok_or("Include an amount in digits.")?;
    let memo = words
        .into_iter()
        .enumerate()
        .filter(|(k, _)| *k != i)
        .map(|(_, v)| v)
        .collect::<Vec<_>>()
        .join(" ");
    Ok((n as Money, memo, when))
}
fn intent<'a>(e: &Env<'a>, name: &str) -> Result<Obj<'a>> {
    e.make(
        "android/content/Intent",
        "(Ljava/lang/String;)V",
        &[(&e.js(name)?).into()],
    )
}
fn put(e: &Env, i: &Obj, key: &str, value: &str) -> Result {
    e.v(
        i,
        "putExtra",
        "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
        &[(&e.js(key)?).into(), (&e.js(value)?).into()],
    )
}
impl App {
    pub fn reset_plan(&mut self) {
        let st = &mut self.plan;
        let flags = (st.pin, st.private, st.reminders, st.dynamic);
        *st = Default::default();
        (st.pin, st.private, st.reminders, st.dynamic) = flags;
        if self.tab == 3 {
            self.go(Panel::Home)
        }
    }
    pub fn versions(&self, e: &Env) -> [Option<String>; 3] {
        std::array::from_fn(|i| {
            let dir = profile(&self.dir, &self.id);
            let raw = fs::read_to_string(dir.join(format!("prior{i}"))).ok()?;
            let b = Book::parse(&raw).ok()?;
            let time = e.date(b.ts, "dd/MM/yyyy HH:mm:ss").ok()?;
            Some(format!(
                "{time} · {}",
                crate::i18n::expenses(b.entries.len())
            ))
        })
    }
    pub fn filtered(&self) -> Result<Vec<&Entry>> {
        let v = &self.plan.fields;
        let start = parse_day(&v[0], self.today)?;
        let end = parse_day(&v[1], self.today)?;
        let low = if v[3].is_empty() {
            0
        } else {
            cents(amount(&v[3])?)
        };
        let high = if v[4].is_empty() {
            Money::MAX
        } else {
            cents(amount(&v[4])?)
        };
        if low > high || start > end {
            return Err("Check the selected range.".into());
        }
        let term = v[2].trim().to_lowercase();
        Ok(self
            .book
            .entries
            .iter()
            .filter(|x| {
                (start..=end).contains(&x.date)
                    && (self.plan.choice[0] == 0 || self.plan.choice[0] == x.details.wallet + 1)
                    && (low..=high).contains(&x.value())
                    && (term.is_empty()
                        || [
                            self.book.category(&x.cat).display(),
                            &self.book.category(&x.cat).name,
                            x.note(),
                            &x.details.tags,
                            &x.details.sub,
                            self.book.ledger.name(x.details.wallet),
                        ]
                        .iter()
                        .any(|s| s.to_lowercase().contains(&term)))
            })
            .collect())
    }
    fn receipt_key(&self, id: &str) -> String {
        format!("{:x}", Sha256::digest(format!("{}\0{id}", self.id)))
    }
    pub fn has_receipt(&self, e: &Env, a: &Obj, x: &Entry) -> Result<bool> {
        Ok(!e
            .get(&e.pref(a, "receipts")?, &self.receipt_key(&x.id), "")?
            .is_empty())
    }
    pub fn attach_saved(&mut self, e: &Env, a: &Obj) {
        if !self.plan.attached.is_empty() {
            let path = std::mem::take(&mut self.plan.attached);
            if let Some(x) = self.book.entries.last() {
                if e.pref(a, "receipts")
                    .and_then(|prefs| e.set(&prefs, &[(&self.receipt_key(&x.id), &path)], false))
                    .is_err()
                {
                    e.clear();
                    let _ = e.toast(a, "Cannot attach receipt.");
                }
            }
        }
    }
    pub fn external(&mut self, e: &Env, a: &Obj, op: Op) -> Result {
        match op {
            Op::Read => {
                self.filtered()?;
                self.plan.confirm = Some(0);
            }
            Op::Backup(i) => self.plan.confirm = Some(i),
            Op::ConfirmBackup => {
                let i = self.plan.confirm.take().ok_or("Choose a backup.")?;
                let prior =
                    fs::read_to_string(profile(&self.dir, &self.id).join(format!("prior{i}")))?;
                let b = crate::app::load_book(e, &prior)?;
                self.change(e, a, b)?;
                self.reset_plan();
                self.selected = self.book.first();
                self.undo = None;
                self.tab = 0;
                self.go(Panel::Home);
            }
            Op::Share => {
                let entries = self.filtered()?;
                let summary = format!(
                    "My Expenses\n{} — {}\n{} · {}",
                    self.plan.fields[0],
                    self.plan.fields[1],
                    crate::i18n::expenses(entries.len()),
                    self.book.money(total(entries))
                );
                let i = intent(e, "android.intent.action.SEND")?;
                e.v(
                    &i,
                    "setType",
                    "(Ljava/lang/String;)Landroid/content/Intent;",
                    &[(&e.js("text/plain")?).into()],
                )?;
                put(e, &i, "android.intent.extra.TEXT", &summary)?;
                let chooser = e.static_obj(
                    "android/content/Intent",
                    "createChooser",
                    "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;",
                    &[(&i).into(), (&e.js(tr("Share summary"))?).into()],
                )?;
                e.v(
                    a,
                    "startActivity",
                    "(Landroid/content/Intent;)V",
                    &[(&chooser).into()],
                )?;
            }
            Op::Voice => {
                let i = intent(e, "android.speech.action.RECOGNIZE_SPEECH")?;
                put(e, &i, "android.speech.extra.LANGUAGE_MODEL", "free_form")?;
                put(
                    e,
                    &i,
                    "android.speech.extra.LANGUAGE",
                    ["en-US", "fr-FR", "ar-SA", "ar-MA"][crate::i18n::index()],
                )?;
                e.v(
                    &i,
                    "putExtra",
                    "(Ljava/lang/String;Z)Landroid/content/Intent;",
                    &[
                        (&e.js("android.speech.extra.PREFER_OFFLINE")?).into(),
                        true.into(),
                    ],
                )?;
                e.launch(a, &i, 81)?;
            }
            Op::Receipt(id) => {
                let link = e.get(&e.pref(a, "receipts")?, &self.receipt_key(&id), "")?;
                if !link.starts_with("content://") {
                    return Err("Cannot open file.".into());
                }
                let uri = e.static_obj(
                    "android/net/Uri",
                    "parse",
                    "(Ljava/lang/String;)Landroid/net/Uri;",
                    &[(&e.js(&link)?).into()],
                )?;
                let i = intent(e, "android.intent.action.VIEW")?;
                e.v(
                    &i,
                    "setData",
                    "(Landroid/net/Uri;)Landroid/content/Intent;",
                    &[(&uri).into()],
                )?;
                e.v(&i, "addFlags", "(I)Landroid/content/Intent;", &[1.into()])?;
                e.v(
                    a,
                    "startActivity",
                    "(Landroid/content/Intent;)V",
                    &[(&i).into()],
                )?;
            }
            Op::Csv(_) | Op::Attach | Op::Encrypted(_) | Op::Scan => {
                let (code, name, mime) = match op {
                    Op::Csv(false) => {
                        self.filtered()?;
                        (82, "expenses.csv", "text/csv")
                    }
                    Op::Csv(true) => (83, "", "*/*"),
                    Op::Attach => (84, "", "image/*"),
                    Op::Scan => (85, "", "image/*"),
                    Op::Encrypted(read) => {
                        if self.plan.fields[6].chars().count() < 10 {
                            return Err("Use at least 10 characters.".into());
                        }
                        if read {
                            (87, "", "*/*")
                        } else {
                            (86, "My-Expenses.mex", "application/octet-stream")
                        }
                    }
                    _ => unreachable!(),
                };
                let i = intent(
                    e,
                    if name.is_empty() {
                        "android.intent.action.OPEN_DOCUMENT"
                    } else {
                        "android.intent.action.CREATE_DOCUMENT"
                    },
                )?;
                e.v(
                    &i,
                    "addCategory",
                    "(Ljava/lang/String;)Landroid/content/Intent;",
                    &[(&e.js("android.intent.category.OPENABLE")?).into()],
                )?;
                e.v(
                    &i,
                    "setType",
                    "(Ljava/lang/String;)Landroid/content/Intent;",
                    &[(&e.js(mime)?).into()],
                )?;
                if !name.is_empty() {
                    put(e, &i, "android.intent.extra.TITLE", name)?;
                }
                e.launch(a, &i, code)?;
            }
            _ => crate::device::settings(self, e, a, op)?,
        }
        Ok(())
    }

    pub fn external_result<'a>(
        &mut self,
        e: &Env<'a>,
        a: &Obj<'a>,
        req: i32,
        code: i32,
        i: &Obj,
    ) -> Result {
        if code != -1 || i.is_null() {
            return Ok(());
        }
        if req == 81 {
            let arr = e.obj(
                i,
                "getStringArrayListExtra",
                "(Ljava/lang/String;)Ljava/util/ArrayList;",
                &[(&e.js("android.speech.extra.RESULTS")?).into()],
            )?;
            self.go(Panel::Smart);
            self.plan.fields[0] =
                e.string(e.obj(&arr, "get", "(I)Ljava/lang/Object;", &[0.into()])?)?;
            return self.draw(e, a, false, false);
        }
        let uri = e.obj(i, "getData", "()Landroid/net/Uri;", &[])?;
        if uri.is_null() || !e.text(&uri)?.starts_with("content://") {
            return Err("Cannot open file.".into());
        }
        let cr = e.obj(
            a,
            "getContentResolver",
            "()Landroid/content/ContentResolver;",
            &[],
        )?;
        if req == 84 {
            e.v(
                &cr,
                "takePersistableUriPermission",
                "(Landroid/net/Uri;I)V",
                &[(&uri).into(), 1.into()],
            )?;
            self.plan.attached = e.text(&uri)?;
            self.plan.refresh = true;
            return self.draw(e, a, true, false);
        }
        if req == 85 {
            return self.scan(e, a, &uri);
        }
        let resolver = e.global(&cr)?;
        let uri = e.global(&uri)?;
        let data = if req == 82 {
            csv_bytes(&self.book, &self.filtered()?)?
        } else {
            vec![]
        };
        let pass = std::mem::take(&mut self.plan.fields[6]);
        let b = self.book.clone();
        self.job(e, a, move |j| {
            if matches!(req, 82 | 86) {
                let bytes = if req == 86 {
                    protect(&serde_json::to_vec(&b)?, &pass, true)?
                } else {
                    data
                };
                let out = j.obj(
                    resolver.as_obj(),
                    "openOutputStream",
                    "(Landroid/net/Uri;Ljava/lang/String;)Ljava/io/OutputStream;",
                    &[uri.as_obj().into(), (&j.js("wt")?).into()],
                )?;
                j.stream_write(&out, &bytes)?;
                return Ok(Done::Saved);
            }
            let input = j.obj(
                resolver.as_obj(),
                "openInputStream",
                "(Landroid/net/Uri;)Ljava/io/InputStream;",
                &[uri.as_obj().into()],
            )?;
            let bytes = j.stream_read(&input)?;
            if req == 83 {
                return Ok(Done::Csv(parse_csv(&b, &bytes)?));
            }
            Ok(Done::Imported(crate::app::load_book(
                j,
                std::str::from_utf8(&protect(&bytes, &pass, false)?)?,
            )?))
        })?;
        if matches!(req, 86 | 87) {
            self.draw(e, a, true, false)?
        }
        e.toast(a, "Working…")
    }
    pub fn scan(&mut self, e: &Env, a: &Obj, uri: &Obj) -> Result {
        let ctx = e.global(&e.obj(
            a,
            "getApplicationContext",
            "()Landroid/content/Context;",
            &[],
        )?)?;
        let file = e.global(uri)?;
        // Resolve app classes on the Activity thread, before attaching the I/O thread.
        let opts = e
            .constant(
                "com/google/mlkit/vision/text/latin/TextRecognizerOptions",
                "DEFAULT_OPTIONS",
                "Lcom/google/mlkit/vision/text/latin/TextRecognizerOptions;",
            )?
            .l()?;
        let reader=e.global(&e.static_obj("com/google/mlkit/vision/text/TextRecognition","getClient","(Lcom/google/mlkit/vision/text/TextRecognizerOptionsInterface;)Lcom/google/mlkit/vision/text/TextRecognizer;",&[(&opts).into()])?)?;
        let loader = e.global(&e.obj(a, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?)?;
        self.job(e,a,move|j|{
   let run=||->Result<Done>{
    let image=j.app_static(loader.as_obj(),"com.google.mlkit.vision.common.InputImage","fromFilePath","(Landroid/content/Context;Landroid/net/Uri;)Lcom/google/mlkit/vision/common/InputImage;",&[ctx.as_obj().into(),file.as_obj().into()])?;
    let task=j.obj(reader.as_obj(),"process","(Lcom/google/mlkit/vision/common/InputImage;)Lcom/google/android/gms/tasks/Task;",&[(&image).into()])?;
    let result=j.app_static(loader.as_obj(),"com.google.android.gms.tasks.Tasks","await","(Lcom/google/android/gms/tasks/Task;)Ljava/lang/Object;",&[(&task).into()])?;
    let text=j.string(j.obj(&result,"getText","()Ljava/lang/String;",&[])?)?;
    Ok(Done::Scan(text))
   };
   let result=run();if result.is_err(){j.clear()}
   j.v(reader.as_obj(),"close","()V",&[])?;
   result
  })?;
        e.toast(a, "Scanning receipt…")
    }
}
pub fn receipt_text(text: &str) -> String {
    let first = text
        .lines()
        .find(|s| !s.trim().is_empty())
        .unwrap_or_default();
    let mut best = (0, String::new());
    let mut date = "";
    for line in text.lines() {
        let lower = line.to_lowercase();
        let weight = if lower.contains("total") && !lower.contains("sous") && !lower.contains("sub")
            || lower.contains("payer")
        {
            4
        } else if lower.contains("mad") || lower.contains("dh") {
            2
        } else {
            1
        };
        for part in line.split_whitespace() {
            if part.parse::<Day>().is_ok() || Day::parse_from_str(part, "%d/%m/%Y").is_ok() {
                date = part
            }
            if let Ok(v) = minor(part.trim_matches(|c: char| !c.is_ascii_digit())) {
                if !part.contains('/')
                    && !part.contains(':')
                    && !part.contains('%')
                    && weight >= best.0
                {
                    best = (weight, format_amount(v as Money));
                }
            }
        }
    }
    format!(
        "{} MAD {} {}",
        best.1,
        first.chars().take(52).collect::<String>(),
        date
    )
    .trim()
    .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_questions() {
        let b = Book::default();
        let today: Day = "2027-01-01".parse().unwrap();
        let (a, z, term) = question(&b, "How much on transport last month?", today).unwrap();
        assert_eq!(a.to_string(), "2026-12-01");
        assert_eq!(z.to_string(), "2026-12-31");
        assert_eq!(term, "Transport");
        assert!(question(&b, "Unrecognized request", today).is_err());
        let (start, end, term) = question(&b, "#trip last week", today).unwrap();
        assert_eq!(start.to_string(), "2026-12-21");
        assert_eq!(end.to_string(), "2026-12-27");
        assert_eq!(term, "trip");
    }
    #[test]
    fn voice_and_receipt_review() {
        let d: Day = "2027-01-01".parse().unwrap();
        let (n, _, when) = spoken("طاكسي ٢٥٫٥٠ درهم البارح", d).unwrap();
        assert_eq!(n, 2550);
        assert_eq!(when.to_string(), "2026-12-31");
        let parsed = receipt_text("Mini Market\n12/12/2026\nBread 3,00\nTOTAL 18,50 DH\nCash 20");
        let (n, _, when) = spoken(&parsed, d).unwrap();
        assert_eq!(n, 1850);
        assert_eq!(when.to_string(), "2026-12-12");
        assert_eq!(Book::default().guess("Taxi 25 MAD"), "c6");
    }
    #[test]
    fn duplicate_purchases_survive_round_trip() {
        let mut b = Book::default();
        let data = b"Date,Amount\n2027-01-01,12\n2027-01-01,12";
        b.entries = parse_csv(&b, data).unwrap();
        assert_eq!(b.entries.len(), 2);
        assert!(parse_csv(&b, data).unwrap().is_empty());
        assert!(b.entries.iter().all(|x| x.legacy_millis().is_none()));
    }
    #[test]
    fn csv_preview_round_trip_and_sheet_safety() {
        let mut b = Book::default();
        let rows = parse_csv(
            &b,
            "Date;Catégorie;Description;Montant\n31/01/2027;Bread;=12+2;5,20\n".as_bytes(),
        )
        .unwrap();
        assert_eq!(rows[0].value(), 520);
        let bytes = csv_bytes(&b, &rows.iter().collect::<Vec<_>>()).unwrap();
        assert!(std::str::from_utf8(&bytes).unwrap().contains("'=12+2"));
        b.entries = parse_csv(&b, &bytes).unwrap();
        assert!(parse_csv(&b, &bytes).unwrap().is_empty());
        assert!(parse_csv(&b, b"Date,Amount,Currency\n2027-01-03,1,EUR").is_err());
        assert!(parse_csv(&b, b"Date,Amount\nnot-a-day,12").is_err());
    }
    #[test]
    fn private_versions_rotate() {
        let dir = std::env::temp_dir().join(unique('p'));
        fs::create_dir(&dir).unwrap();
        for version in ["1", "2", "3", "4"] {
            snapshot(&dir, version)
        }
        for (i, expected) in ["4", "3", "2"].iter().enumerate() {
            let p = dir.join(format!("prior{i}"));
            assert_eq!(fs::read_to_string(&p).unwrap(), *expected);
            fs::remove_file(p).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn encrypted_copy_round_trip() {
        let p = "sample sentence for testing";
        let raw = serde_json::to_vec(&Book::default()).unwrap();
        let data = protect(&raw, p, true).unwrap();
        assert_eq!(protect(&data, p, false).unwrap(), raw);
        assert!(protect(&data, "different sentence", false).is_err());
    }
}
