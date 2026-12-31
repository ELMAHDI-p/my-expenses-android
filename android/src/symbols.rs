//! Stable keys go in backups. Only built-in vector paths are drawn.
use crate::{
    app::{Action, App},
    model::{color, Category},
    platform::Obj,
    view::*,
    Result,
};
pub const MAX: usize = 3;
pub const GROUPS: [&str; 4] = ["Food", "Home", "Travel", "More"];
type Icon = (&'static str, &'static str, &'static str);

#[rustfmt::skip]
const LIBRARY: [[Icon; 12]; 4] = [
    [
        ("bread", "Bread", "M5 20V11C0 10 1 4 7 4H17C23 4 24 10 19 11V20Z M8 4L10 9M13 4L15 9"),
        ("vegetables", "Vegetables", "M3 21Q4 14 9 8C12 5 19 11 16 15Q11 20 3 21Z M14 8Q12 2 16 2L17 7Q20 2 22 5L18 9Q24 9 21 12L17 11 M7 12L10 14M12 17L11 16"),
        ("fruit", "Fruit", "M12 8C6 4 1 9 5 17Q8 23 12 20Q16 23 19 17C23 9 18 4 12 8Z M12 8Q11 3 8 3 M13 6Q13 2 18 2Q18 6 13 6Z"),
        ("fish", "Fish", "M8 12Q14 3 22 12Q14 21 8 12L3 17V7L8 12 M16 8Q13 12 16 16 M18 12H18.2 M10 10L9 6L15 7"),
        ("groceries", "Groceries", "M3 10H21L19 20H5Z M7 10L10 4 M17 10L14 4 M9 13V17 M15 13V17"),
        ("coffee", "Coffee", "M3 9H17V15Q17 20 12 20H8Q3 20 3 15Z M17 10Q25 9 21 15Q20 16 17 16 M7 3L8 6 M12 3L13 6"),
        ("dining", "Dining", "M4 3V8Q4 11 7 11Q10 11 10 8V3M7 3V21M19 3Q14 6 14 13H19M19 3V21"),
        ("pizza", "Pizza", "M3 5Q12 0 21 5L12 22Z M5 9Q12 5 19 9M10 11H10.1M13 15H13.1M15 10H15.1"),
        ("milk", "Milk", "M8 3H16V6L19 10V21H5V10L8 6ZM8 6H16M5 10H19M14 10V21M8 15H11"),
        ("cake", "Cake", "M3 20H21V11Q21 9 19 9H5Q3 9 3 11ZM3 14Q6 17 9 14Q12 17 15 14Q18 17 21 14M12 9V6M11 4L12 2L13 4"),
        ("drinks", "Drinks", "M4 7H20L18 21H6ZM12 13L15 3H21M5 12H19"),
        ("egg", "Eggs", "M5 14C5 9 9 2 12 2C15 2 19 9 19 14C19 23 5 23 5 14ZM9 15Q9 17 11 18"),
    ],
    [
        ("home", "Home", "M2 11L12 3L22 11M5 9V21H10V14H14V21H19V9"),
        ("phone", "Phone", "M8 2H16Q18 2 18 4V20Q18 22 16 22H8Q6 22 6 20V4Q6 2 8 2Z M10 5H14M11 19H13"),
        ("health", "Health", "M8 3H16V8H21V16H16V21H8V16H3V8H8Z"),
        ("clothes", "Clothes", "M8 3Q12 9 16 3L22 6L20 12L17 10V21H7V10L4 12L2 6Z"),
        ("water", "Water", "M12 2C10 6 5 10 5 15A7 7 0 0 0 19 15C19 10 14 6 12 2ZM9 15Q9 17 11 18"),
        ("power", "Power", "M14 2L4 14H11L10 22L20 10H13Z"),
        ("wifi", "Wi-Fi", "M2 7Q12 -1 22 7M5 11Q12 5 19 11M8 15Q12 11 16 15M12 19H12.1"),
        ("sofa", "Furniture", "M5 11V7Q5 4 8 4H16Q19 4 19 7V11M6 15V12C6 9 2 9 2 12V18H22V12C22 9 18 9 18 12V15ZM5 18V20M19 18V20"),
        ("tools", "Repairs", "M20 3L16 7L17 10L20 11L22 9Q22 15 15 14L8 21Q6 23 3 20Q1 18 4 16L11 10Q10 3 16 2L14 5"),
        ("pets", "Pets", "M6 17C6 15 10 11 12 11C14 11 18 15 18 17C18 22 14 19 12 19C10 19 6 22 6 17ZM4 9Q1 8 3 12Q6 14 4 9ZM8 4Q5 4 8 8Q11 9 8 4ZM16 4Q19 4 16 8Q13 9 16 4ZM20 9Q23 8 21 12Q18 14 20 9Z"),
        ("books", "Books", "M12 6Q7 3 2 5V19Q7 17 12 20Q17 17 22 19V5Q17 3 12 6V20"),
        ("baby", "Baby", "M4 9C1 9 1 15 4 15Q6 21 12 21Q18 21 20 15C23 15 23 9 20 9Q18 3 12 3Q6 3 4 9ZM9 11H9.1M15 11H15.1M10 15Q12 17 14 15M12 3Q9 7 14 7"),
    ],
    [
        ("bus", "Bus", "M4 16V6Q4 3 8 3H16Q20 3 20 6V16Q20 19 17 19H7Q4 19 4 16Z M4 11H20 M8 15H8.2 M16 15H16.2 M7 19L6 21 M17 19L18 21 M8 6H16"),
        ("car", "Car", "M3 10L5 5Q5 4 7 4H17Q19 4 19 5L21 10V18H3ZM3 10H21M6 14H8M16 14H18M5 18V20M19 18V20"),
        ("fuel", "Fuel", "M3 21H15M5 21V5Q5 3 7 3H12Q14 3 14 5V21M5 10H14M14 13H16Q18 13 18 16V17Q18 20 21 18V8L18 5M21 10H19V7"),
        ("bike", "Bike", "M9 16A3.5 3.5 0 1 1 2 16A3.5 3.5 0 1 1 9 16M22 16A3.5 3.5 0 1 1 15 16A3.5 3.5 0 1 1 22 16M5.5 16L10 9H16L12 16H5.5M12 16L8 6H6M18.5 16L15 5H18"),
        ("train", "Train", "M5 15V6Q5 3 12 3Q19 3 19 6V15Q19 18 16 18H8Q5 18 5 15ZM5 11H19M12 5V11M9 14H9.1M15 14H15.1M8 18L5 21M16 18L19 21"),
        ("plane", "Flight", "M10 9V4Q12 0 14 4V9L22 14V16L14 14V18L17 21H7L10 18V14L2 16V14Z"),
        ("suitcase", "Luggage", "M6 6H18Q20 6 20 8V18Q20 20 18 20H6Q4 20 4 18V8Q4 6 6 6ZM9 6V3H15V6M9 9V17M15 9V17M7 20V22M17 20V22"),
        ("bed", "Hotel", "M2 4V20M22 20V12Q22 8 18 8H11V15M2 15H22M8.5 10A2 2 0 1 1 4.5 10A2 2 0 1 1 8.5 10"),
        ("pin", "Places", "M12 22Q4 14 4 10A8 8 0 1 1 20 10Q20 14 12 22ZM15 10A3 3 0 1 1 9 10A3 3 0 1 1 15 10"),
        ("parking", "Parking", "M22 12A10 10 0 1 1 2 12A10 10 0 1 1 22 12M10 17V7H13Q19 10 13 13H10"),
        ("boat", "Boat", "M6 17L3 11L12 8L21 11L18 17M6 10V5H18V10M12 5V2M12 8V15M2 20Q5 22 8 19Q12 22 16 19Q19 22 22 20"),
        ("sun", "Holiday", "M17 12A5 5 0 1 1 7 12A5 5 0 1 1 17 12M12 2V4M12 20V22M2 12H4M20 12H22M5 5L6.5 6.5M17.5 17.5L19 19M19 5L17.5 6.5M6.5 17.5L5 19"),
    ],
    [
        ("tag", "Other", "M3 4H12L21 13L13 21L3 11Z M7 7L8 8"),
        ("gift", "Gifts", "M3 8H21V12H3ZM5 12V21H19V12M12 8V21M12 8Q1 7 7 3Q10 2 12 8Q14 2 17 3Q23 7 12 8"),
        ("card", "Card", "M4 5H20Q22 5 22 7V17Q22 19 20 19H4Q2 19 2 17V7Q2 5 4 5ZM2 10H22M6 15H10"),
        ("wallet", "Wallet", "M20 8H5Q2 8 3 5Q3 4 5 4H17V8M3 6V18Q3 20 6 20H20V16M20 8V11M21 11H16Q12 13 16 16H21Z"),
        ("work", "Work", "M4 7H20Q22 7 22 9V18Q22 20 20 20H4Q2 20 2 18V9Q2 7 4 7ZM8 7V4H16V7M2 11Q12 16 22 11M12 12V15"),
        ("sports", "Sports", "M22 12A10 10 0 1 1 2 12A10 10 0 1 1 22 12M2 12H22M12 2V22M5 5Q11 12 5 19M19 5Q13 12 19 19"),
        ("music", "Music", "M9 17V5L20 3V15M9 8L20 6M9 17C9 13 2 15 3 19C4 22 9 21 9 17M20 15C20 11 13 13 14 17C15 20 20 19 20 15"),
        ("games", "Games", "M6 6H18Q21 6 22 16Q22 21 18 18L15 15H9L6 18Q2 21 2 16Q3 6 6 6ZM6 11H10M8 9V13M16 12H16.1M18 10H18.1"),
        ("cinema", "Cinema", "M3 5H21V19H3ZM7 5V19M17 5V19M3 10H7M3 14H7M17 10H21M17 14H21M11 10L14 12L11 14Z"),
        ("heart", "Care", "M12 21L4 13C-2 6 7 0 12 7C17 0 26 6 20 13Z"),
        ("bag", "Shopping", "M5 7H19L21 21H3ZM9 10V6Q9 2 12 2Q15 2 15 6V10"),
        ("star", "Star", "M12 2L15 8L22 9L17 14L18 21L12 18L6 21L7 14L2 9L9 8Z"),
    ],
];
pub fn lookup(key: &str) -> Option<&'static Icon> {
    LIBRARY.iter().flatten().find(|v| v.0 == key)
}
pub fn valid(keys: &[String]) -> bool {
    keys.len() <= MAX
        && keys
            .iter()
            .enumerate()
            .all(|(i, k)| lookup(k).is_some() && !keys[..i].contains(k))
}
pub fn automatic(title: &str) -> &'static str {
    let name = title.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|s| name.contains(s));
    if has(&["bread", "pain", "bakery", "خبز"]) {
        "bread"
    } else if has(&["veget", "légume", "legume", "خضر"]) {
        "vegetables"
    } else if has(&["fruit", "apple", "فواكه"]) {
        "fruit"
    } else if has(&[
        "meat", "fish", "viande", "poisson", "poulet", "لحم", "حوت", "سمك",
    ]) {
        "fish"
    } else if has(&[
        "grocer",
        "épicer",
        "shop",
        "market",
        "supermarch",
        "تقضية",
        "بقال",
    ]) {
        "groceries"
    } else if has(&["rent", "loyer", "home", "maison", "كراء", "الكرا", "إيجار"]) {
        "home"
    } else if has(&["trans", "taxi", "bus", "travel", "voyage", "نقل", "طوبيس"]) {
        "bus"
    } else if has(&[
        "phone",
        "internet",
        "télé",
        "tel",
        "mobile",
        "هاتف",
        "تليفون",
        "إنترنت",
    ]) {
        "phone"
    } else if has(&["coffee", "café", "cafe", "tea", "قهوة"]) {
        "coffee"
    } else if has(&["health", "santé", "pharma", "médec", "صحة", "طبيب"]) {
        "health"
    } else {
        "tag"
    }
}

pub fn group(cat: &Category) -> usize {
    let key = cat
        .symbols
        .first()
        .map(|s| s.as_str())
        .unwrap_or_else(|| automatic(&cat.name));
    LIBRARY
        .iter()
        .position(|row| row.iter().any(|v| v.0 == key))
        .unwrap_or_default()
}

const PREVIEW: i32 = 160;
const SUMMARY: i32 = 161;

fn visible(cat: &Category) -> Vec<&'static Icon> {
    if cat.symbols.is_empty() {
        return vec![lookup(automatic(&cat.name)).expect("automatic symbol")];
    }
    cat.symbols.iter().filter_map(|key| lookup(key)).collect()
}

// Keep the original swatch and chart colour. Adjust line icons just enough
// to stay visible when users pick a very dark or very light shade.
pub(crate) fn ink(c: u32, dark: bool) -> u32 {
    let light = ((c >> 16) * 3 + ((c >> 8) & 255) * 6 + (c & 255)) / 10;
    if dark && light < 148 {
        ((c & 0xfefefe) >> 1) + 0x7f7f7f
    } else if !dark && light > 168 {
        ((c & 0xfefefe) >> 1) + ((c & 0xfcfcfc) >> 2)
    } else {
        c
    }
}
impl Ui<'_, '_> {
    pub(crate) fn category_icon(&self, v: &Obj, cat: &Category, size: i32, above: bool) -> Result {
        let paths = visible(cat).iter().map(|g| g.2).collect::<Vec<_>>();
        let tint = ink(color(&cat.color).unwrap(), self.dark);
        self.icon_row(v, &paths, tint, size, above)
    }
    /// Compact column for inline symbols in category lists and history.
    pub(crate) fn category_badge(&self, row: &Obj, cat: &Category) -> Result {
        let (width, size) = match cat.symbols.len() {
            3 => (59, 16),
            2 => (47, 19),
            _ => (38, 22),
        };
        let glyph = self.label(row, "", 0, self.dim, false, width)?;
        self.category_icon(&glyph, cat, size, true)
    }
    fn preview_symbols(&self, image: &Obj, description: &Obj, cat: &Category) -> Result {
        self.category_icon(image, cat, if self.width < 350 { 19 } else { 23 }, true)?;
        let labels = visible(cat)
            .iter()
            .map(|g| crate::i18n::tr(g.1))
            .collect::<Vec<_>>()
            .join(" · ");
        let note = if cat.symbols.is_empty() {
            crate::i18n::phrase("Automatic · {}", &[&labels])
        } else {
            labels
        };
        set_text(self.e, description, &note)
    }
    pub(crate) fn update_symbols(&self, cat: &Category, actions: &[Action]) -> Result {
        let root = find(self.e, self.a, crate::modal::OVERLAY)?;
        let image = find(self.e, &root, PREVIEW)?;
        self.preview_symbols(&image, &find(self.e, &root, SUMMARY)?, cat)?;
        self.pop(&image)?;
        // Only update tiles whose selection changed. Keep scroll and focus.
        for (i, action) in actions.iter().enumerate() {
            let Action::ToggleSymbol(key) = action else {
                continue;
            };
            let v = find(self.e, &root, self.action_base + i as i32)?;
            let selected = cat.symbols.iter().any(|s| s == key);
            if self.e.call(&v, "isSelected", "()Z", &[])?.z()? != selected {
                self.chip_state(&v, selected)?;
                self.pop(&v)?;
            }
        }
        Ok(())
    }
    pub(crate) fn symbol_picker(&self, p: &Obj, s: &App) -> Result {
        let cat = &s.editing;
        self.space(p, 6)?;
        let preview = self.row(p)?;
        self.shape(&preview, self.bg, 16, Some(self.line))?;
        self.pad(&preview, 6, 10)?;
        let image = self.widget("android/widget/TextView")?;
        self.style(&image, 0, self.ink, false)?;
        self.int(&image, "setId", PREVIEW)?;
        self.int(&image, "setGravity", 17)?;
        self.place(
            &preview,
            &image,
            if self.width < 350 { 68 } else { 86 },
            WRAP,
            0,
        )?;
        let text = self.col(&preview, FLEX)?;
        self.label(
            &text,
            if cat.display().trim().is_empty() {
                crate::i18n::tr("New category")
            } else {
                cat.display().trim()
            },
            16,
            self.ink,
            true,
            FILL,
        )?;
        let description = self.label(&text, "", 12, self.dim, false, FILL)?;
        self.int(&description, "setId", SUMMARY)?;
        self.int(&description, "setAccessibilityLiveRegion", 1)?;
        self.preview_symbols(&image, &description, cat)?;
        let tip = self.row(p)?;
        self.label(
            &tip,
            crate::i18n::tr("Choose up to 3 symbols"),
            14,
            self.dim,
            false,
            FLEX,
        )?;
        self.button(
            &tip,
            crate::i18n::tr("Reset"),
            Action::AutoSymbol,
            WRAP,
            self.card,
            self.accent,
            14,
        )?;
        let tabs = self.row(p)?;
        for (i, name) in GROUPS.iter().enumerate() {
            let active = s.symbol_group == i;
            let tab = self.button(
                &tabs,
                crate::i18n::tr(name),
                Action::SymbolGroup(i),
                FLEX,
                if active { PURPLE } else { self.soft },
                if active { WHITE } else { self.accent },
                if self.width < 350 { 11 } else { 13 },
            )?;
            self.desc(
                &tab,
                &crate::i18n::phrase("{} symbols", &[&crate::i18n::tr(name)]),
            )?;
            self.e.v(&tab, "setSelected", "(Z)V", &[active.into()])?;
        }
        self.space(p, 8)?;
        let grid = self.col(p, FILL)?;
        let cols = if self.width < 350 { 3 } else { 4 };
        for row in LIBRARY[s.symbol_group].chunks(cols) {
            self.e.frame(|| {
                let line = self.row(&grid)?;
                for &(key, label, path) in row {
                    let selected = cat.symbols.iter().any(|s| s == key);
                    let v = self.button(
                        &line,
                        crate::i18n::tr(label),
                        Action::ToggleSymbol(key),
                        FLEX,
                        self.bg,
                        self.ink,
                        11,
                    )?;
                    self.int(&v, "setMinHeight", self.px(65))?;
                    self.desc(
                        &v,
                        &crate::i18n::phrase("Symbol: {}", &[&crate::i18n::tr(label)]),
                    )?;
                    self.chip_state(&v, selected)?;
                    self.icon(
                        &v,
                        path,
                        ink(color(&cat.color).unwrap(), self.dark),
                        24,
                        true,
                    )?;
                }
                Ok(())
            })?;
        }
        if self.motion == crate::motion::Motion::Chart {
            self.tween(&grid, "alpha", &[0.5, 1.], 0, 165)?;
            self.rise(&grid, 5, 0, 180)?;
        }
        self.space(p, 10)?;
        self.btn(
            p,
            crate::i18n::tr("Apply symbols"),
            Action::ApplySymbols,
            FILL,
            true,
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Book;
    #[test]
    fn library_and_automatic_symbols() {
        let mut keys = std::collections::HashSet::new();
        for &(key, label, path) in LIBRARY.iter().flatten() {
            assert!(keys.insert(key) && !label.is_empty() && path.starts_with('M'));
        }
        assert_eq!(keys.len(), 48);
        for (title, expected) in [
            ("Pain", "bread"),
            ("Légumes", "vegetables"),
            ("Fruits", "fruit"),
            ("Coffee", "coffee"),
            ("Autre", "tag"),
        ] {
            assert_eq!(automatic(title), expected);
            assert!(lookup(expected).is_some());
        }
    }
    #[test]
    fn category_symbols_roundtrip() {
        let mut b = Book::default();
        let legacy = serde_json::to_string(&b).unwrap();
        assert!(!legacy.contains("symbols"));
        assert_eq!(
            visible(&Book::parse(&legacy).unwrap().cats[0])[0].0,
            "bread"
        );
        let c = &mut b.cats[0];
        for k in ["bread", "vegetables", "fruit"] {
            c.toggle(k).unwrap();
        }
        assert!(c.toggle("home").is_err());
        c.toggle("vegetables").unwrap();
        c.toggle("home").unwrap();
        c.color = "#55CC99".into();
        let saved = serde_json::to_string(&b).unwrap();
        let mut copy = Book::parse(&saved).unwrap();
        assert_eq!(copy.cats[0].symbols, ["bread", "fruit", "home"]);
        assert_eq!(copy.cats[0].color, "#55CC99");
        copy.cats[0].symbols.clear();
        assert_eq!(visible(&copy.cats[0])[0].0, "bread");
        for bad in [r#""fruit""#, r#""home","phone""#, r#""unknown""#] {
            assert!(Book::parse(&saved.replace(r#""home""#, bad)).is_err());
        }
    }
}
