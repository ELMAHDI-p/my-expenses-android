//! v1.2 workbook. The XML templates contain only the original layouts, print settings,
//! styles, chart structure and relationships. Rows and chart caches are built in Rust.
use crate::{model::*, Result};
use chrono::{Datelike, Timelike};
use std::{
    collections::HashMap,
    fmt::Write as _,
    io::{Cursor, Write},
};
use zip::{write::SimpleFileOptions, ZipWriter};

const PARTS: &[(&str, &str)] = &[
    ("[Content_Types].xml", include_str!("excel/types.xml")),
    ("_rels/.rels", include_str!("excel/rels.xml")),
    (
        "xl/_rels/workbook.xml.rels",
        include_str!("excel/workbook-rels.xml"),
    ),
    ("xl/workbook.xml", include_str!("excel/workbook.xml")),
    (
        "xl/worksheets/_rels/sheet2.xml.rels",
        include_str!("excel/sheet2-rels.xml"),
    ),
    (
        "xl/worksheets/_rels/sheet1.xml.rels",
        include_str!("excel/sheet1-rels.xml"),
    ),
    (
        "xl/drawings/_rels/drawing1.xml.rels",
        include_str!("excel/drawing1-rels.xml"),
    ),
    (
        "xl/drawings/drawing1.xml",
        include_str!("excel/drawing1.xml"),
    ),
];

// Style numbers index the fixed v1.2 cellXfs table. Text never becomes a formula.
fn xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, c) in s.char_indices() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            '\n' | '\t' => out.push(c),
            '\0'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => (),
            '_' => {
                let rest = &s.as_bytes()[i..];
                if rest.len() >= 7
                    && rest[1].eq_ignore_ascii_case(&b'x')
                    && rest[6] == b'_'
                    && rest[2..6].iter().all(u8::is_ascii_hexdigit)
                {
                    out.push_str("_x005F_")
                } else {
                    out.push('_')
                }
            }
            _ => out.push(c),
        }
    }
    out
}
fn col(i: usize) -> char {
    (b'A' + i as u8) as char
}
fn serial(date: Day) -> i32 {
    date.num_days_from_ce() - Day::from_ymd_opt(1899, 12, 30).unwrap().num_days_from_ce()
}
fn cash(n: Money) -> f64 {
    n as f64 / 100.
}
fn ratio(n: Money, d: Money) -> f64 {
    if d == 0 {
        0.
    } else {
        n as f64 / d as f64
    }
}
fn filter(date: &str) -> String {
    format!(r#"Journal[Date],">="&{date},Journal[Date],"<"&DATE(YEAR({date}),MONTH({date})+1,1)"#)
}
fn exact(r: &str) -> String {
    format!(
        r#"Journal[Category],"="&SUBSTITUTE(SUBSTITUTE(SUBSTITUTE({r},"~","~~"),"*","~*"),"?","~?")"#
    )
}
#[derive(Default)]
struct Rows(String);
impl Rows {
    fn row(&mut self, n: usize, h: usize, items: impl IntoIterator<Item = Cell>) {
        write!(self.0, r#"<row r="{n}" ht="{h}" customHeight="1">"#).unwrap();
        for (i, cell) in items.into_iter().enumerate() {
            if let Cell::Value(style, content) = cell {
                write!(self.0, r#"<c r="{}{n}" s="{style}"{content}</c>"#, col(i)).unwrap();
            }
        }
        self.0.push_str("</row>");
    }
    fn band(&mut self, title: &str, date: &str, cut: usize) {
        let mut cells = vec![txt(title, 1)];
        cells.resize_with(cut, || Skip);
        cells.push(txt(date, 2));
        self.row(1, 38, cells)
    }
    fn headers(&mut self, n: usize, h: usize, headers: &[&str]) {
        self.row(
            n,
            h,
            headers
                .iter()
                .enumerate()
                .map(|(i, x)| txt(x, if i == 0 { 3 } else { 4 })),
        );
    }
}
enum Cell {
    Skip,
    Value(u8, String),
}
use Cell::{Skip, Value};
fn txt(s: &str, style: u8) -> Cell {
    Value(
        style,
        format!(
            r#" t="inlineStr"><is><t xml:space="preserve">{}</t></is>"#,
            xml(s)
        ),
    )
}
fn num(v: impl std::fmt::Display, style: u8) -> Cell {
    Value(style, format!("><v>{v}</v>"))
}
const SHEETS: [&str; 4] = ["Summary", "Entries", "Daily", "Monthly"];
const FIELDS: [&str; 5] = ["Date", "Category", "Description", "Amount", "Added at"];
// Match translated table headers and quoted sheet names without performing
// substitutions on the contents of user note or category cells.
fn formula(f: &str) -> String {
    use crate::i18n::tr;
    let mut out = f.to_owned();
    if crate::i18n::index() != 0 {
        for key in SHEETS {
            out = out.replace(&format!("{key}!"), &format!("'{}'!", tr(key)));
        }
        for key in FIELDS {
            out = out.replace(&format!("Journal[{key}]"), &format!("Journal[{}]", tr(key)));
        }
    }
    out
}
fn localize_part(path: &str, src: &str) -> String {
    use crate::i18n::{code, rtl, tr};
    let mut part = src.to_owned();
    if code() == "en" {
        return part;
    }
    match path {
        "xl/workbook.xml" => {
            for name in SHEETS {
                part = part
                    .replace(
                        &format!("name=\"{name}\""),
                        &format!("name=\"{}\"", tr(name)),
                    )
                    .replace(&format!("'{name}'!"), &format!("'{}'!", tr(name)));
            }
        }
        "xl/tables/table1.xml" => {
            for key in FIELDS {
                part = part.replace(&format!("name=\"{key}\""), &format!("name=\"{}\"", tr(key)));
            }
        }
        "xl/drawings/drawing1.xml" => part = part.replace("Daily spending", tr("Daily spending")),
        "xl/styles.xml" => {
            part = part
                .replace(
                    "[$-809]",
                    match code() {
                        "fr" => "[$-40C]",
                        "ary" => "[$-1801]",
                        _ => "[$-C01]",
                    },
                )
                .replace(" expenses&quot;", &format!(" {}&quot;", tr("expenses")))
                .replace(" expense&quot;", &format!(" {}&quot;", tr("expense")))
        }
        _ if path.starts_with("xl/worksheets/sheet") => {
            if rtl() {
                part = part.replace("<sheetView ", "<sheetView rightToLeft=\"1\" ");
            }
            for name in SHEETS {
                part = part.replace(
                    &format!("     /     {name}&amp;R"),
                    &format!("     /     {}&amp;R", tr(name)),
                );
            }
        }
        _ => {}
    }
    part
}
fn calc(f: impl AsRef<str>, v: impl std::fmt::Display, style: u8) -> Cell {
    Value(
        style,
        format!("><f>{}</f><v>{v}</v>", xml(&formula(f.as_ref()))),
    )
}

struct Group<'a> {
    name: &'a str,
    sums: [Money; 12],
    count: usize,
}
struct Report<'a> {
    book: &'a Book,
    m: Day,
    period: String,
    months: [Day; 12],
    cats: Vec<Group<'a>>,
    counts: [usize; 12],
    totals: [Money; 12],
    daily: Vec<(usize, Money)>,
    elapsed: u32,
    budget: Money,
}
impl<'a> Report<'a> {
    fn new(book: &'a Book, m: Day, made: Day) -> Self {
        let months = std::array::from_fn(|i| shift(m, i as i32 - 11));
        let mut cats: Vec<_> = book
            .cats
            .iter()
            .map(|cat| Group {
                name: cat.display(),
                sums: [0; 12],
                count: 0,
            })
            .collect();
        let ids: HashMap<_, _> = book
            .cats
            .iter()
            .enumerate()
            .map(|(i, c)| (&c.id, i))
            .collect();
        let mut counts = [0; 12];
        let mut totals = [0; 12];
        let mut daily = vec![(0, 0); days(m) as usize];
        for row in &book.entries {
            if let Some(j) = months.iter().position(|&d| d == month(row.date)) {
                let g = &mut cats[ids[&row.cat]];
                g.sums[j] += row.value();
                counts[j] += 1;
                totals[j] += row.value();
                if j == 11 {
                    let day = &mut daily[row.date.day0() as usize];
                    day.0 += 1;
                    day.1 += row.value();
                    g.count += 1;
                }
            }
        }
        cats.sort_by_key(|g| std::cmp::Reverse(g.sums[11]));
        Self {
            book,
            m,
            period: crate::i18n::date(m, "%B %Y"),
            months,
            cats,
            counts,
            totals,
            daily,
            elapsed: elapsed_days(m, made),
            budget: book.budget_for(m),
        }
    }
    fn log(&self) -> Result<String> {
        let mut entries: Vec<_> = self.book.entries.iter().collect();
        entries.sort_by_key(|e| std::cmp::Reverse(e.date));
        let mut rows = Rows::default();
        rows.band(
            crate::i18n::tr("Expense log"),
            crate::i18n::tr("Full history"),
            2,
        );
        rows.row(
            2,
            29,
            [
                txt(crate::i18n::tr("Visible totals"), 9),
                Skip,
                calc("SUBTOTAL(102,Journal[Amount])", entries.len(), 10),
                calc(
                    "SUBTOTAL(109,Journal[Amount])",
                    cash(total(&self.book.entries)),
                    11,
                ),
            ],
        );
        rows.row(
            3,
            24,
            [txt(
                crate::i18n::tr(
                    "Filter by date, category or amount. Other sheets still show the full totals.",
                ),
                8,
            )],
        );
        rows.row(4, 6, []);
        rows.row(5, 26, FIELDS.map(|key| txt(crate::i18n::tr(key), 5)));
        let names: HashMap<_, _> = self
            .book
            .cats
            .iter()
            .map(|c| (&c.id, c.display()))
            .collect();
        for (i, e) in entries.iter().enumerate() {
            let name = names[&e.cat];
            let note = e.note();
            let size = note.encode_utf16().count();
            if size > 32767 {
                return Err(
                    "A description exceeds the Excel cell limit of 32,767 characters.".into(),
                );
            }
            let height = 23
                .max(name.chars().count().div_ceil(25) * 17)
                .max(size.div_ceil(43) * 17)
                .min(409);
            let f = (i % 2) as u8 * 4;
            rows.row(
                i + 6,
                height,
                [
                    num(serial(e.date), 12 + f),
                    txt(name, 13 + f),
                    txt(note, 14 + f),
                    num(cash(e.value()), 15 + f),
                    // Keep the accounting date an integer for SUMIF and COUNTIF.
                    // Store a separate sortable Excel local date-time, to the second.
                    e.added().map_or(Skip, |t| {
                        let value = f64::from(serial(t.date_naive()))
                            + f64::from(t.num_seconds_from_midnight()) / 86400.;
                        num(value, 47 + (i % 2) as u8)
                    }),
                ],
            );
        }
        if entries.is_empty() {
            rows.row(6, 24, [txt("", 12), txt("", 0), txt("", 0), txt("", 21)]);
        }
        Ok(format!(
            include_str!("excel/sheet2.xml"),
            last = 5 + entries.len().max(1),
            rows = rows.0
        ))
    }
    fn days(&self) -> String {
        let mut rows = Rows::default();
        rows.band(crate::i18n::tr("Daily spending"), &self.period, 4);
        rows.row(2,26,[txt(crate::i18n::tr("The balance is the monthly budget minus all expenses up to and including that date."),8)]);
        rows.headers(
            4,
            25,
            &[
                crate::i18n::tr("Date"),
                crate::i18n::tr("Expenses"),
                crate::i18n::tr("Amount"),
                crate::i18n::tr("Running total"),
                crate::i18n::tr("Balance"),
                crate::i18n::tr("Budget used"),
            ],
        );
        let mut running = 0;
        for (i, &(count, value)) in self.daily.iter().enumerate() {
            let r = i + 5;
            let f = (i % 2) as u8;
            running += value;
            rows.row(
                r,
                21,
                [
                    num(serial(self.m) + i as i32, 12 + f * 4),
                    calc(format!("COUNTIF(Journal[Date],A{r})"), count, 20 + f * 3),
                    calc(
                        format!("SUMIF(Journal[Date],A{r},Journal[Amount])"),
                        cash(value),
                        15 + f * 4,
                    ),
                    calc(format!("SUM(C$5:C{r})"), cash(running), 21 + f * 3),
                    calc(
                        format!("Summary!$A$4-D{r}"),
                        cash(self.budget - running),
                        21 + f * 3,
                    ),
                    calc(
                        format!("IFERROR(D{r}/Summary!$A$4,0)"),
                        ratio(running, self.budget),
                        22 + f * 3,
                    ),
                ],
            );
        }
        let end = 4 + self.daily.len();
        rows.row(
            end + 1,
            26,
            [
                txt(crate::i18n::tr("Monthly total"), 5),
                calc(format!("SUM(B5:B{end})"), self.counts[11], 7),
                calc(format!("SUM(C5:C{end})"), cash(running), 6),
                calc(format!("D{end}"), cash(running), 6),
                calc(format!("E{end}"), cash(self.budget - running), 6),
                calc(format!("F{end}"), ratio(running, self.budget), 26),
            ],
        );
        format!(
            include_str!("excel/sheet3.xml"),
            last = end + 1,
            rows = rows.0
        )
    }
    fn monthly(&self) -> String {
        let mut rows = Rows::default();
        let unit = self.book.unit();
        rows.band(
            crate::i18n::tr("12 months of spending"),
            &format!(
                "{} – {}",
                crate::i18n::date(self.months[0], "%B %Y"),
                self.period
            ),
            10,
        );
        rows.row(2,25,[txt(&crate::i18n::phrase("Amounts in {}. The budget on the Summary sheet applies to all 12 months. A dash means zero.",&[&unit]),8)]);
        let heading = |name: &str| {
            let mut out = vec![txt(name, 3)];
            out.extend(self.months.map(|d| num(serial(d), 27)));
            out.push(txt(crate::i18n::tr("Total"), 4));
            out
        };
        rows.row(4, 25, heading(crate::i18n::tr("Monthly spending")));
        for (i, title) in [
            crate::i18n::tr("Expenses"),
            crate::i18n::tr("Budget"),
            crate::i18n::tr("Balance"),
            crate::i18n::tr("Expense count"),
        ]
        .iter()
        .enumerate()
        {
            let r = 5 + i;
            let mut cells = vec![txt(title, if i % 2 == 0 { 28 } else { 31 })];
            let mut sum = 0;
            for j in 0..12 {
                let c = col(j + 1);
                let dates = filter(&format!("{c}$4"));
                let (formula, v, style) = match i {
                    0 => (
                        format!("SUMIFS(Journal[Amount],{dates})"),
                        self.totals[j],
                        29,
                    ),
                    1 => ("Summary!$A$4".into(), self.budget, 32),
                    2 => (format!("{c}6-{c}5"), self.budget - self.totals[j], 33),
                    _ => (
                        format!("COUNTIFS({dates})"),
                        self.counts[j] as Money * 100,
                        23,
                    ),
                };
                sum += v;
                cells.push(calc(formula, cash(v), style));
            }
            cells.push(calc(
                format!("SUM(B{r}:M{r})"),
                cash(sum),
                if i == 3 { 34 } else { 30 },
            ));
            rows.row(r, 24, cells)
        }
        rows.row(9, 12, []);
        rows.row(10, 26, heading(crate::i18n::tr("Category")));
        for (i, g) in self.cats.iter().enumerate() {
            let r = i + 11;
            let mut cells = vec![txt(g.name, if i % 2 == 0 { 13 } else { 17 })];
            let criteria = exact(&format!("$A{r}"));
            for (j, v) in g.sums.iter().enumerate() {
                let dates = filter(&format!("{}$4", col(j + 1)));
                cells.push(calc(
                    format!("SUMIFS(Journal[Amount],{criteria},{dates})"),
                    cash(*v),
                    if i % 2 == 0 { 33 } else { 32 },
                ));
            }
            cells.push(calc(
                format!("SUM(B{r}:M{r})"),
                cash(g.sums.iter().sum()),
                30,
            ));
            rows.row(r, if g.name.chars().count() > 25 { 34 } else { 22 }, cells);
        }
        let last = 11 + self.cats.len();
        let mut end = vec![txt(&crate::i18n::phrase("Total in {}", &[&unit]), 5)];
        for (j, v) in self
            .totals
            .into_iter()
            .chain([self.totals.iter().sum()])
            .enumerate()
        {
            end.push(calc(format!("{}5", col(j + 1)), cash(v), 35));
        }
        rows.row(last, 26, end);
        format!(include_str!("excel/sheet4.xml"), last = last, rows = rows.0)
    }

    fn summary(&self) -> String {
        let mut rows = Rows::default();
        let total = self.totals[11];
        let count = self.counts[11];
        let end = 4 + self.daily.len();
        rows.band("My Expenses", &self.period, 4);
        rows.row(2, 10, []);
        rows.row(
            3,
            22,
            [
                txt(crate::i18n::tr("Monthly budget"), 36),
                txt(crate::i18n::tr("Spent"), 3),
                Skip,
                txt(crate::i18n::tr("Monthly balance"), 3),
                Skip,
                txt(crate::i18n::tr("Daily average"), 3),
            ],
        );
        rows.row(
            4,
            31,
            [
                num(cash(self.budget), 37),
                calc(format!("SUM(Daily!C5:C{end})"), cash(total), 38),
                Skip,
                calc("A4-B4", cash(self.budget - total), 39),
                Skip,
                calc(
                    format!("B4/{}", self.elapsed),
                    cash(total) / self.elapsed as f64,
                    39,
                ),
            ],
        );
        rows.row(5,23,[txt(crate::i18n::tr("Edit the budget in blue or change transactions on the Entries sheet to update the summary."),8)]);
        rows.row(
            6,
            25,
            [
                txt(
                    &crate::i18n::phrase("Daily spending in {}", &[&self.book.unit()]),
                    40,
                ),
                Skip,
                Skip,
                Skip,
                calc(format!("SUM(Daily!B5:B{end})"), count, 41),
            ],
        );
        for i in 7..=15 {
            rows.row(i, 17, []);
        }
        rows.row(16, 8, []);
        rows.headers(
            17,
            26,
            &[
                crate::i18n::tr("Category"),
                crate::i18n::tr("Expenses"),
                crate::i18n::tr("Average"),
                crate::i18n::tr("Monthly share"),
                crate::i18n::tr("Relative size"),
                crate::i18n::tr("Amount"),
            ],
        );
        let mut active = 0;
        for (index, g) in self.cats.iter().enumerate().filter(|(_, g)| g.count > 0) {
            let r = 18 + active;
            let f = (active % 2) as u8;
            let value = g.sums[11];
            let share = ratio(value, total);
            rows.row(
                r,
                if g.name.chars().count() > 22 { 34 } else { 22 },
                [
                    txt(g.name, 13 + f * 4),
                    calc(
                        format!(
                            "COUNTIFS({},{})",
                            exact(&format!("A{r}")),
                            filter("Monthly!$M$4")
                        ),
                        g.count,
                        20 + f * 3,
                    ),
                    calc(
                        format!("IFERROR(F{r}/B{r},0)"),
                        cash(value) / g.count as f64,
                        21 + f * 3,
                    ),
                    calc(format!("IFERROR(F{r}/$B$4,0)"), share, 42 + f * 2),
                    calc(format!("D{r}"), share, 43 + f * 2),
                    calc(format!("Monthly!M{}", index + 11), cash(value), 15 + f * 4),
                ],
            );
            active += 1;
        }
        let (merges, extra, bars) = if active == 0 {
            rows.row(
                18,
                30,
                [txt(crate::i18n::tr("No expenses recorded this month."), 8)],
            );
            (10, r#"<mergeCell ref="A18:F18"/>"#, String::new())
        } else {
            (
                9,
                "",
                format!(
                    r#"<conditionalFormatting sqref="E18:E{}"><cfRule type="dataBar" priority="1"><dataBar minLength="0" maxLength="100" showValue="0"><cfvo type="num" val="0"/><cfvo type="max"/><color rgb="FF8769F5"/></dataBar></cfRule></conditionalFormatting>"#,
                    17 + active
                ),
            )
        };
        let last = 18 + active.max(1);
        rows.row(
            last,
            25,
            [
                txt(crate::i18n::tr("Monthly total"), 5),
                calc("E6", count, 7),
                calc("IFERROR(B4/E6,0)", cash(total) / count.max(1) as f64, 6),
                calc("IF(B4>0,1,0)", u8::from(total > 0), 46),
                txt("", 5),
                calc("B4", cash(total), 6),
            ],
        );
        format!(
            include_str!("excel/sheet1.xml"),
            last = last,
            rows = rows.0,
            merges = merges,
            extra = extra,
            bars = bars
        )
    }
    fn chart(&self) -> String {
        let mut dates = String::new();
        let mut values = String::new();
        for (i, (_, day)) in self.daily.iter().enumerate() {
            write!(
                dates,
                r#"<c:pt idx="{i}"><c:v>{}</c:v></c:pt>"#,
                serial(self.m) + i as i32
            )
            .unwrap();
            write!(
                values,
                r#"<c:pt idx="{i}"><c:v>{}</c:v></c:pt>"#,
                cash(*day)
            )
            .unwrap();
        }
        let raw = format!(
            include_str!("excel/chart1.xml"),
            unit = self.book.unit(),
            end = self.daily.len() + 4,
            days = self.daily.len(),
            dates = dates,
            values = values
        );
        let unit = self.book.unit();
        formula(&raw).replace(
            &format!("Amount in {unit}"),
            &crate::i18n::phrase("Amount in {}", &[&unit]),
        )
    }
}
pub fn workbook(b: &Book, m: Day, made: Day) -> Result<Vec<u8>> {
    let report = Report::new(b, month(m), made);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut add = |path: &str, xml: &str| -> Result {
        zip.start_file(
            path,
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
        )?;
        zip.write_all(localize_part(path, xml).as_bytes())?;
        Ok(())
    };
    for &(path, xml) in PARTS {
        add(path, xml)?;
    }
    add(
        "xl/styles.xml",
        &format!(include_str!("excel/styles.xml"), unit = b.unit()),
    )?;
    add("xl/worksheets/sheet1.xml", &report.summary())?;
    add("xl/worksheets/sheet2.xml", &report.log()?)?;
    add("xl/worksheets/sheet3.xml", &report.days())?;
    add("xl/worksheets/sheet4.xml", &report.monthly())?;
    add(
        "xl/tables/table1.xml",
        &format!(
            include_str!("excel/table1.xml"),
            last = b.entries.len().max(1) + 5
        ),
    )?;
    add("xl/charts/chart1.xml", &report.chart())?;
    Ok(zip.finish()?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workbook_roundtrip() {
        let mut b = Book::default();
        let m = "2024-02-01".parse().unwrap();
        let made = "2024-02-11".parse().unwrap();
        let empty = Report::new(&b, m, made);
        assert!(empty.summary().contains("No expenses recorded"));
        assert!(empty.days().contains("A1:F34"));
        b.entries.push(Entry {
            details: Default::default(),
            id: "one".into(),
            added_at: Some("2026-12-12T19:05:07+01:00".parse().unwrap()),
            legacy_added_at: None,
            date: m,
            cat: b.first(),
            amt: 3.25,
            note: Some("=1+2 &_x000D_".into()),
        });
        let report = Report::new(&b, m, made);
        assert!(report
            .log()
            .unwrap()
            .contains(">=1+2 &amp;_x005F_x000D_</t>"));
        let stamp = serial("2026-12-12".parse().unwrap()) as f64 + 68707.0 / 86400.;
        assert!(report
            .log()
            .unwrap()
            .contains(&format!(r#"r="E6" s="47"><v>{stamp}</v>"#)));
        assert!(report
            .log()
            .unwrap()
            .contains(&format!(r#"r="A6" s="12"><v>{}</v>"#, serial(m))));
        assert!(report.chart().contains("Daily!$C$5:$C$33"));
        assert!(report.summary().contains("B4/11"));
        let bytes = workbook(&b, m, made).unwrap();
        let mut zip = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        assert_eq!(zip.len(), 15);
        assert!(zip.by_name("xl/tables/table1.xml").is_ok());
        if let Some(f) = std::env::var_os("TEST_XLSX") {
            std::fs::write(f, bytes).unwrap()
        }
    }
}
