use crate::{
    app::{
        Action::{
            self, Add, Back, Calendar, Clear, Connect, Create, Custom, Delete, Edit, Export, Fold,
            Import, More, Move, Next, Open, Order, Palette, Pick, Plus, Privacy, Rank, Remove,
            Resolve, Search, Select, Skip, Sort, Sync, Tab, Today, Trend, Undo,
        },
        App,
        Page::*,
    },
    model::*,
    platform::Obj,
    view::*,
    Result,
};
use crate::{art, modal, motion::Motion};
use chrono::{Datelike, Duration};
use std::collections::{BTreeMap, HashSet};
const MONTH: i32 = 130;
const CAL_GRID: i32 = 131;
const HISTORY_TOTAL: i32 = 132;
const RESULTS: i32 = 133;
const RANKS: i32 = 134;
const METER: i32 = 135;
const METRIC: i32 = 136; // Four consecutive values
const BALANCE_TITLE: i32 = 140;
impl<'e, 'l> Ui<'e, 'l> {
    pub fn header(&self, p: &Obj, s: &App) -> Result {
        if s.page == Welcome {
            return Ok(());
        }
        let head = self.col(p, FILL)?;
        self.int(&head, "setBackgroundColor", argb(self.card))?;
        let compact = self.width < 350;
        self.pad(&head, if compact { 6 } else { 10 }, 4)?;
        let r = self.row(&head)?;
        self.e
            .v(&r, "setBaselineAligned", "(Z)V", &[false.into()])?;
        if s.page != Main {
            self.button(
                &r,
                crate::i18n::tr("‹  Back"),
                Back,
                WRAP,
                self.card,
                self.accent,
                16,
            )?;
            let title = crate::i18n::tr(s.page.title());
            self.label(&r, title, 19, self.ink, true, FLEX)?;
            if s.page == Categories {
                self.help_button(&r, &crate::guide_topics::CATEGORIES, false)?;
            }
            return Ok(());
        }
        if self.width >= 380 {
            let icon = self.widget("android/widget/ImageView")?;
            let app = self.e.obj(
                self.a,
                "getApplicationInfo",
                "()Landroid/content/pm/ApplicationInfo;",
                &[],
            )?;
            self.int(
                &icon,
                "setImageResource",
                self.e.field(&app, "icon", "I")?.i()?,
            )?;
            let side = if self.width < 410 { 28 } else { 32 };
            self.place(&r, &icon, side, side, 2)?;
        }
        // Reserve room for the widest translated sync status in each layout.
        let (brand_size, status_size, status_pad, status_width) = match self.width {
            ..=349 => (14, 11, 4, 90),
            350..=379 => (17, 12, 6, 100),
            380..=389 => (15, 12, 6, 110),
            390..=409 => (17, 12, 6, 110),
            410..=415 => (17, 13, 8, 122),
            _ => (19, 13, 8, 122),
        };
        self.label(&r, "My Expenses", brand_size, self.ink, true, FLEX)?;

        // Keep language selection visible even when the current language is unfamiliar.
        let language = self.button(
            &r,
            ["EN", "FR", "ع", "MA"][crate::i18n::index()],
            Open(Language),
            WRAP,
            self.soft,
            self.accent,
            13,
        )?;
        self.pad(&language, if compact { 5 } else { 8 }, 8)?;
        self.int(&language, "setMinHeight", self.px(44))?;
        self.icon(&language, art::GLOBE, self.accent, 19, false)?;
        self.int(&language, "setCompoundDrawablePadding", self.px(4))?;
        self.desc(&language, crate::i18n::tr("Language"))?;

        let settings = self.button(&r, "", Open(Appearance), 44, self.soft, self.accent, 14)?;
        self.pad(&settings, 0, 10)?;
        self.int(&settings, "setHeight", self.px(44))?;
        self.icon(&settings, art::SETTINGS, self.accent, 24, true)?;
        self.int(&settings, "setCompoundDrawablePadding", 0)?;
        self.desc(&settings, crate::i18n::tr("Settings"))?;
        let badge = self.button(
            &r,
            crate::i18n::tr(&s.label),
            Open(Backup),
            WRAP,
            self.soft,
            self.accent,
            status_size,
        )?;
        self.int(&badge, "setMinHeight", self.px(44))?;
        self.pad(&badge, status_pad, 7)?;
        self.int(&badge, "setMaxWidth", self.px(status_width))?;
        if self.width >= 380 {
            self.icon(&badge, art::CLOUD, self.accent, 18, false)?;
            self.int(&badge, "setCompoundDrawablePadding", self.px(5))?;
        }
        self.int(&badge, "setId", STATUS)?;
        if s.undo.is_some() {
            self.btn(
                &head,
                crate::i18n::tr("Undo last deletion"),
                Undo,
                FILL,
                false,
            )?;
        }
        Ok(())
    }
    pub fn nav(&self, p: &Obj, s: &App) -> Result {
        if s.page != Main {
            return Ok(());
        }
        let bar = self.row(p)?;
        self.int(&bar, "setBackgroundColor", argb(self.card))?;
        self.pad(&bar, if self.width < 350 { 3 } else { 7 }, 4)?;
        self.e
            .v(&bar, "setElevation", "(F)V", &[(self.px(5) as f32).into()])?;
        for (i, (name, path)) in [
            (crate::i18n::tr("Add expense"), art::ADD),
            (crate::i18n::tr("Dashboard"), art::STATS),
            (crate::i18n::tr("History"), art::CLOCK),
            (crate::i18n::tr("Plan"), art::CAL),
        ]
        .iter()
        .enumerate()
        {
            let on = s.tab == i;
            let fg = if on { self.accent } else { self.dim };
            let tab = self.button(
                &bar,
                name,
                Tab(i),
                FLEX,
                if on { self.soft } else { self.card },
                fg,
                if self.width < 350 { 11 } else { 12 },
            )?;
            if self.width < 350 {
                self.pad(&tab, 1, 7)?;
            }
            self.icon(&tab, path, fg, 22, true)?;
            self.e.v(&tab, "setSelected", "(Z)V", &[on.into()])?;
            if on && matches!(self.motion, Motion::Tab(_)) {
                self.pop(&tab)?
            }
        }
        Ok(())
    }
    pub(crate) fn desc(&self, v: &Obj, s: &str) -> Result {
        self.e.v(
            v,
            "setContentDescription",
            "(Ljava/lang/CharSequence;)V",
            &[(&self.e.js(s)?).into()],
        )
    }
    fn status_line(&self, p: &Obj, s: &App) -> Result {
        let row = self.row(p)?;
        if self.motion_enabled {
            let spinner = self.widget("android/widget/ProgressBar")?;
            let tint = self.e.static_obj(
                "android/content/res/ColorStateList",
                "valueOf",
                "(I)Landroid/content/res/ColorStateList;",
                &[argb(self.accent).into()],
            )?;
            self.e.v(
                &spinner,
                "setIndeterminateTintList",
                "(Landroid/content/res/ColorStateList;)V",
                &[(&tint).into()],
            )?;
            self.int(&spinner, "setId", modal::WAIT)?;
            self.place(&row, &spinner, 20, 20, 3)?;
        }
        let v = self.label(&row, crate::i18n::tr(&s.detail), 13, self.dim, false, FLEX)?;
        self.int(&v, "setAccessibilityLiveRegion", 1)?;
        self.int(&v, "setId", DETAIL)
    }
    fn drive_button(&self, p: &Obj, s: &App) -> Result {
        let a = if s.email.is_empty() { Connect } else { Sync };
        let b = self.btn(p, "Google Drive", a, FILL, true)?;
        self.pad(&b, 12, 11)?;
        self.e.v(
            &b,
            "setTag",
            "(Ljava/lang/Object;)V",
            &[(&self.e.js(modal::PRIMARY)?).into()],
        )
    }
    pub(crate) fn file_action(&self, p: &Obj, name: &str, path: &str, action: Action) -> Result {
        let item = self.row(p)?;
        self.shape(&item, self.bg, 15, Some(self.line))?;
        self.pad(&item, 11, 10)?;
        self.int(&item, "setMinimumHeight", self.px(52))?;
        self.action(&item, action)?;
        self.desc(&item, name)?;
        let text = self.label(&item, name, 15, self.ink, true, FLEX)?;
        self.int(&text, "setImportantForAccessibility", 2)?;
        self.icon(&text, path, self.accent, 20, false)?;
        self.int(&text, "setCompoundDrawablePadding", self.px(12))?;
        let arrow = self.label(&item, "›", 21, self.dim, true, WRAP)?;
        self.int(&arrow, "setImportantForAccessibility", 2)
    }
    pub fn body(&self, p: &Obj, s: &App) -> Result {
        match s.page {
            Guide => self.help_guide(p, s)?,
            Planner => self.planner(p, s)?,
            Language => self.language_picker(p)?,
            Appearance => {
                self.language_button(p)?;
                self.space(p, 12)?;
                self.label(p, crate::i18n::tr("Colour theme"), 14, self.dim, true, FILL)?;
                self.appearance(p, &s.theme)?;
                self.space(p, 8)?;
                self.guide_link(p)?;
                self.space(p, 10)?;
                self.file_action(
                    p,
                    crate::i18n::tr("App updates"),
                    crate::updates::DOWNLOAD,
                    Open(Updates),
                )?;
            }
            Owner => self.audience(p, &s.audience)?,
            Sharing => self.privacy_choice(p, &s.audience)?,
            Updates => self.updates(p, &s.updates)?,
            Welcome => {
                self.language_button(p)?;
                self.space(p, 8)?;
                let hero = self.stack(
                    p,
                    ((self.width.min(416) - if self.width < 350 { 56 } else { 80 }) * 780 / 900)
                        .clamp(163, 292),
                )?;
                self.scene(&hero, true)?;
                self.space(p, 14)?;
                let title = self.label(p, "My Expenses", 27, self.ink, true, FILL)?;
                self.int(&title, "setGravity", 17)?;
                let sub = self.label(
                    p,
                    crate::i18n::tr("Keep your expenses on this phone or use Google Drive to sync across devices."),
                    15,
                    self.dim,
                    false,
                    FILL,
                )?;
                self.int(&sub, "setGravity", 17)?;
                self.space(p, 12)?;
                self.status_line(p, s)?;
                self.drive_button(p, s)?;
                self.space(p, 4)?;
                self.btn(p, crate::i18n::tr("Skip for now"), Skip, FILL, false)?;
                self.space(p, 6)?;
                self.guide_link(p)?;
                self.button(
                    p,
                    crate::i18n::tr("Privacy policy"),
                    Privacy,
                    FILL,
                    self.card,
                    self.accent,
                    14,
                )?;
            }
            Main => match s.tab {
                0 => self.entry(p, s)?,
                1 => self.dashboard(p, s)?,
                3 => self.planner(p, s)?,
                _ => self.history(p, s)?,
            },
            Expense | ExpenseCategory | ExpenseWallet => self.expense_editor(p, s)?,
            Dates => {
                let c = self.col(p, FILL)?;
                self.month_control(&c, s.picker)?;
                self.calendar_shell(&c)?;
                let r = self.row(&c)?;
                self.btn(&r, crate::i18n::tr("Yesterday"), Today(-1), FLEX, false)?;
                self.btn(&r, crate::i18n::tr("Today"), Today(0), FLEX, true)?;
            }
            Budget => {
                let c = self.col(p, FILL)?;
                self.title(&c, crate::i18n::tr("Monthly limit"))?;
                let r = self.row(&c)?;
                self.field(&r, EDIT, "0.00", &s.edit, true, FLEX)?;
                self.button(
                    &r,
                    crate::i18n::tr("Clear"),
                    Action::ClearAmount,
                    WRAP,
                    self.soft,
                    self.red,
                    14,
                )?;
                self.space(&c, 12)?;
                self.title(&c, crate::i18n::tr("Currency"))?;
                let unit = crate::currency::name(&s.currency).unwrap_or_default();
                let button = self.btn(
                    &c,
                    &format!("{}   ·   {unit}    ▾", s.currency),
                    Open(Currency),
                    FILL,
                    false,
                )?;
                self.desc(&button, crate::i18n::tr("Change currency"))?;
                self.space(&c, 6)?;
                self.info(
                    &c,
                    crate::i18n::tr(
                        "Applies to all months. Changing the currency keeps the same amounts.",
                    ),
                )?;
                self.space(&c, 12)?;
                self.btn(
                    &c,
                    crate::i18n::tr("Save budget"),
                    Action::Budget,
                    FILL,
                    true,
                )?;
            }
            Currency => {
                let c = self.col(p, FILL)?;
                let r = self.row(&c)?;
                self.field(
                    &r,
                    QUERY,
                    if self.width < 350 {
                        crate::i18n::tr("Currency")
                    } else {
                        crate::i18n::tr("Code or name")
                    },
                    &s.unit_query,
                    false,
                    FLEX,
                )?;
                self.btn(&r, crate::i18n::tr("Search"), Action::FindUnit, WRAP, true)?;
                let choices = crate::currency::choices(&s.unit_query);
                if choices.is_empty() {
                    self.info(
                        &c,
                        crate::i18n::tr("No matches. Try a currency code like EUR."),
                    )?;
                }
                for (i, &(code, name)) in choices.iter().take(s.unit_count).enumerate() {
                    self.e.frame(|| {
                        if i == 2 && s.unit_query.trim().is_empty() {
                            self.space(&c, 8)?;
                            self.info(&c, crate::i18n::tr("All other currencies"))?;
                        }
                        let selected = code == s.currency;
                        let row = self.row(&c)?;
                        self.shape(&row, if selected { self.soft } else { self.card }, 12, None)?;
                        self.pad(&row, 8, 9)?;
                        self.label(&row, code, 15, self.accent, true, 54)?;
                        self.label(&row, name, 15, self.ink, false, FLEX)?;
                        if selected {
                            self.label(&row, "✓", 18, self.accent, true, WRAP)?;
                        }
                        self.action(&row, Action::ChooseUnit(code))?;
                        self.desc(&row, &format!("{code} · {name}"))?;
                        self.e.v(&row, "setSelected", "(Z)V", &[selected.into()])
                    })?;
                }
                if choices.len() > s.unit_count {
                    self.btn(
                        &c,
                        crate::i18n::tr("Show more currencies"),
                        Action::MoreUnits,
                        FILL,
                        false,
                    )?;
                }
            }
            Categories | Filter => {
                let c = if s.page == Categories {
                    self.card(p, self.card)?
                } else {
                    self.col(p, FILL)?
                };
                if s.page == Categories {
                    self.field(
                        &c,
                        NEW_NAME,
                        crate::i18n::tr("New category"),
                        &s.draft.name,
                        false,
                        FILL,
                    )?;
                    let row = self.row(&c)?;
                    let icons = self.btn(
                        &row,
                        crate::i18n::tr("Symbols"),
                        Action::SymbolsFor(String::new()),
                        FLEX,
                        false,
                    )?;
                    self.category_icon(&icons, &s.draft, 21, true)?;
                    let paint = self.btn(
                        &row,
                        crate::i18n::tr("Colour"),
                        Edit(String::new()),
                        FLEX,
                        false,
                    )?;
                    self.icon(
                        &paint,
                        art::PEN,
                        crate::symbols::ink(color(&s.draft.color).unwrap(), self.dark),
                        21,
                        true,
                    )?;
                    self.btn(&c, crate::i18n::tr("Create category"), Create, FILL, true)?;
                    self.space(&c, 12)?;
                    self.info(
                        &c,
                        crate::i18n::tr(
                            "Tap a category to change its symbols or the dot to change its colour.",
                        ),
                    )?;
                    self.space(&c, 5)?;
                } else {
                    self.btn(
                        &c,
                        crate::i18n::tr("All categories"),
                        Action::Filter(String::new()),
                        FILL,
                        s.filter.is_empty(),
                    )?;
                }
                for cat in &s.book.cats {
                    self.e.frame(|| {
                        if s.page == Categories {
                            let r = self.row(&c)?;
                            let style = self.linear(false)?;
                            self.shape(&style, self.bg, 14, Some(self.line))?;
                            self.pad(&style, 5, 6)?;
                            self.int(&style, "setMinimumHeight", self.px(52))?;
                            self.action(&style, Action::SymbolsFor(cat.id.clone()))?;
                            self.desc(
                                &style,
                                &crate::i18n::phrase("Symbols for {}", &[&cat.display()]),
                            )?;
                            self.place(&r, &style, FLEX, WRAP, 3)?;
                            self.category_badge(&style, cat)?;
                            self.label(&style, cat.display(), 15, self.ink, true, FLEX)?;
                            let dot = self.button(
                                &r,
                                "●",
                                Edit(cat.id.clone()),
                                42,
                                self.bg,
                                color(&cat.color).unwrap(),
                                24,
                            )?;
                            self.shape(&dot, self.bg, 13, Some(self.line))?;
                            self.desc(
                                &dot,
                                &crate::i18n::phrase("Colour for {}", &[&cat.display()]),
                            )?;
                            let remove = self.button(
                                &r,
                                "×",
                                Remove(cat.id.clone()),
                                43,
                                self.card,
                                self.red,
                                21,
                            )?;
                            self.desc(
                                &remove,
                                &crate::i18n::phrase("Delete {}", &[&cat.display()]),
                            )?;
                        } else {
                            let v = self.btn(
                                &c,
                                cat.display(),
                                Action::Filter(cat.id.clone()),
                                FILL,
                                s.filter == cat.id,
                            )?;
                            self.chip_state(&v, s.filter == cat.id)?;
                            self.int(&v, "setGravity", 0x00800013)?;
                            self.pad(&v, 12, 8)?;
                            self.category_icon(
                                &v,
                                cat,
                                if cat.symbols.len() > 1 { 17 } else { 20 },
                                false,
                            )?;
                        }
                        Ok(())
                    })?
                }
            }
            Symbols => self.symbol_picker(p, s)?,
            Color => {
                let c = self.col(p, FILL)?;
                let title = self.label(
                    &c,
                    if s.editing.display().trim().is_empty() {
                        crate::i18n::tr("New category")
                    } else {
                        s.editing.display().trim()
                    },
                    16,
                    self.ink,
                    true,
                    FILL,
                )?;
                self.int(&title, "setId", COLOR_TITLE)?;
                self.category_icon(&title, &s.editing, 20, false)?;
                self.info(&c, crate::i18n::tr("Drag to choose a shade and hue."))?;
                self.color_picker(&c, s.picker_color)?;
                let r = self.row(&c)?;
                let preview = self.widget("android/view/View")?;
                self.int(&preview, "setId", SAMPLE_COLOR)?;
                self.shape(&preview, s.picker_color.rgb(), 14, Some(self.line))?;
                self.place(&r, &preview, 54, 44, 2)?;
                self.field(&r, EDIT, "#7659EE", &s.edit, false, FLEX)?;
                self.btn(&c, crate::i18n::tr("Apply colour"), Custom, FILL, true)?;
                self.space(&c, 10)?;
                self.info(&c, crate::i18n::tr("Quick colours"))?;
                for chunk in COLORS.chunks(4) {
                    let r = self.row(&c)?;
                    for hex in chunk {
                        let v = self.button(
                            &r,
                            "",
                            Action::Color(hex.to_string()),
                            FLEX,
                            color(hex).unwrap(),
                            WHITE,
                            16,
                        )?;
                        self.desc(&v, hex)?;
                    }
                }
            }
            Backup => {
                self.space(p, 6)?;
                let drive = self.col(p, FILL)?;
                self.shape(&drive, self.bg, 18, Some(self.line))?;
                self.pad(&drive, 12, 12)?;
                let h = self.label(&drive, "Google Drive", 18, self.ink, true, FILL)?;
                self.icon(&h, art::CLOUD, self.accent, 23, false)?;
                self.space(&drive, 3)?;
                if !s.email.is_empty() {
                    self.label(&drive, &s.email, 14, self.accent, true, FILL)?;
                } else {
                    self.info(
                        &drive,
                        crate::i18n::tr("Use the same Google account to restore your expenses on another phone."),
                    )?;
                }
                self.status_line(&drive, s)?;
                self.space(&drive, 8)?;
                self.drive_button(&drive, s)?;
                if !s.email.is_empty() {
                    self.button(
                        &drive,
                        crate::i18n::tr("Sign out"),
                        Open(SignOut),
                        FILL,
                        self.bg,
                        self.accent,
                        14,
                    )?;
                }
                self.space(p, 14)?;
                if s.audience.owner {
                    self.file_action(
                        p,
                        crate::i18n::tr("Owner dashboard"),
                        "M3 20H21M6 16V10M12 16V4M18 16V7",
                        Open(Owner),
                    )?;
                    self.space(p, 7)?;
                }
                if s.audience.available() {
                    self.file_action(
                        p,
                        if s.audience.sharing {
                            crate::i18n::tr("Activity sharing · On")
                        } else {
                            crate::i18n::tr("Activity sharing · Off")
                        },
                        "M12 2L21 6V11Q21 18 12 22Q3 18 3 11V6ZM8 12L11 15L16 9",
                        Open(Sharing),
                    )?;
                    self.space(p, 14)?;
                }
                self.title(p, crate::i18n::tr("Local backup"))?;
                self.info(
                    p,
                    crate::i18n::tr("Keep your file private. It includes amounts and notes."),
                )?;
                self.space(p, 8)?;
                self.file_action(
                    p,
                    crate::i18n::tr("Save JSON backup"),
                    "M12 3V15M7 10L12 15L17 10M4 15V19Q4 21 6 21H18Q20 21 20 19V15",
                    Export("json"),
                )?;
                self.space(p, 7)?;
                self.file_action(
                    p,
                    crate::i18n::tr("Restore backup"),
                    "M12 15V3M7 8L12 3L17 8M4 15V19Q4 21 6 21H18Q20 21 20 19V15",
                    Import,
                )?;
                self.space(p, 7)?;
                self.file_action(
                    p,
                    crate::i18n::tr("App updates"),
                    crate::updates::DOWNLOAD,
                    Open(Updates),
                )?;
                self.button(
                    p,
                    crate::i18n::tr("Privacy policy"),
                    Privacy,
                    FILL,
                    self.card,
                    self.accent,
                    14,
                )?;
            }
            Restore | SignOut | Copy | Conflict => {
                let c = self.col(p, FILL)?;
                self.space(&c, 6)?;
                match s.page {
                    Restore => {
                        self.title(&c, crate::i18n::tr("Replace your records?"))?;
                        self.info(&c,&crate::i18n::phrase("This backup contains {} expenses. It replaces this profile’s expenses, budget and categories. If connected, it will sync to Drive.",&[&s.restore.as_ref().map_or(0,|r|r.entries.len())]))?;
                        self.space(&c, 15)?;
                        self.button(
                            &c,
                            crate::i18n::tr("Replace and restore"),
                            Action::Restore,
                            FILL,
                            0xb32b4e,
                            WHITE,
                            16,
                        )?;
                    }
                    SignOut => {
                        self.label(&c, &s.email, 16, self.accent, true, FILL)?;
                        self.info(&c,crate::i18n::tr("This stops sync. Unsynced changes may only be on this phone. Your account’s local copy stays separate from your offline records."))?;
                        self.space(&c, 15)?;
                        self.button(
                            &c,
                            crate::i18n::tr("Sign out"),
                            Action::SignOut,
                            FILL,
                            0xb32b4e,
                            WHITE,
                            16,
                        )?;
                    }
                    Copy => {
                        self.title(&c, crate::i18n::tr("Back up your offline records?"))?;
                        self.info(&c, &s.comparison)?;
                        self.space(&c, 15)?;
                        self.btn(
                            &c,
                            crate::i18n::tr("Copy and sync"),
                            Action::Copy(true),
                            FILL,
                            true,
                        )?;
                        self.btn(
                            &c,
                            crate::i18n::tr("Start empty"),
                            Action::Copy(false),
                            FILL,
                            false,
                        )?;
                    }
                    _ => {
                        self.title(&c, crate::i18n::tr("Choose the copy to keep"))?;
                        self.info(&c, &s.comparison)?;
                        self.space(&c, 15)?;
                        self.btn(
                            &c,
                            crate::i18n::tr("Use this phone"),
                            Resolve(true),
                            FILL,
                            true,
                        )?;
                        if s.has_cloud() {
                            self.btn(
                                &c,
                                crate::i18n::tr("Use Drive"),
                                Resolve(false),
                                FILL,
                                false,
                            )?;
                        }
                    }
                }
                self.space(&c, 4)?;
                self.btn(&c, crate::i18n::tr("Cancel"), Back, FILL, false)?;
            }
        }
        Ok(())
    }
    fn month_control(&self, p: &Obj, m: Day) -> Result {
        let r = self.row(p)?;
        let prev = self.button(&r, "‹", Move(-1), 46, self.bg, self.accent, 24)?;
        self.desc(&prev, crate::i18n::tr("Previous month"))?;
        let text = self.label(&r, &crate::i18n::date(m, "%B %Y"), 18, self.ink, true, FLEX)?;
        self.int(&text, "setGravity", 17)?;
        self.int(&text, "setId", MONTH)?;
        let next = self.button(&r, "›", Move(1), 46, self.bg, self.accent, 24)?;
        self.desc(&next, crate::i18n::tr("Next month"))?;
        Ok(())
    }
    fn region(&self, parent: &Obj, id: i32) -> Result {
        let col = self.col(parent, FILL)?;
        self.int(&col, "setId", id)
    }
    fn replace_region(&self, root: &Obj, id: i32) -> Result<Obj<'l>> {
        let region = find(self.e, root, id)?;
        self.e.v(&region, "removeAllViews", "()V", &[])?;
        Ok(region)
    }
    // Leave the illustrated side of the card clear even with long units,
    // larger accessibility fonts or a narrow phone.
    fn fit_amount(&self, view: &Obj, text: &str, base: f32) -> Result {
        self.e.v(view, "setTextSize", "(F)V", &[base.into()])?;
        let paint = self
            .e
            .obj(view, "getPaint", "()Landroid/text/TextPaint;", &[])?;
        let width = self
            .e
            .call(
                &paint,
                "measureText",
                "(Ljava/lang/String;)F",
                &[(&self.e.js(text)?).into()],
            )?
            .f()?;
        let space = self.px((self.width.min(600) - 28) * 56 / 100 - 20) as f32;
        if width > space {
            let size = (base * space / width).max(14.);
            self.e.v(view, "setTextSize", "(F)V", &[size.into()])?;
        }
        Ok(())
    }
    fn monthly_text(&self, root: &Obj, id: i32, text: &str) -> Result {
        let v = find(self.e, root, id)?;
        let old = self
            .e
            .obj(&v, "getText", "()Ljava/lang/CharSequence;", &[])?;
        if self.e.text(&old)? != text {
            if id == HISTORY_TOTAL {
                self.fit_amount(&v, text, 30.)?;
            }
            set_text(self.e, &v, text)?;
            self.month_change(&v)?;
        }
        Ok(())
    }
    pub fn month_values(&self, root: &Obj, s: &App) -> Result {
        let picker = s.page == Dates;
        if !picker && (s.page != Main || s.tab == 0 || s.tab == 3) {
            return Ok(());
        }
        let m = if picker { s.picker } else { s.period };
        self.monthly_text(root, MONTH, &crate::i18n::date(m, "%B %Y"))?;
        if picker || s.tab == 2 && s.calendar {
            let grid = self.replace_region(root, CAL_GRID)?;
            self.calendar_grid(&grid, s, m, !picker)?;
            self.month_change(&grid)?;
        }
        if !picker {
            if s.tab == 1 {
                self.dashboard_values(root, s)?;
            } else {
                self.history_values(root, s)?;
            }
        }
        Ok(())
    }
    fn calendar_shell(&self, p: &Obj) -> Result {
        let row = self.row(p)?;
        for name in crate::i18n::initials() {
            let v = self.label(&row, name, 12, self.dim, true, FLEX)?;
            self.int(&v, "setGravity", 17)?
        }
        self.region(p, CAL_GRID)?;
        self.info(
            p,
            crate::i18n::tr("Darker violet marks higher daily spending."),
        )?;
        Ok(())
    }
    fn calendar_grid(&self, p: &Obj, s: &App, m: Day, hist: bool) -> Result {
        let days_spent = s.book.trend(m, 1);
        let peak = days_spent.iter().max().copied().unwrap_or(0).max(1);
        let offset = m.weekday().num_days_from_monday();
        for wk in 0..(offset + days(m)).div_ceil(7) {
            self.e.frame(|| {
                let r = self.row(p)?;
                for i in 0..7 {
                    let n = wk * 7 + i + 1;
                    if n <= offset || n > offset + days(m) {
                        self.col(&r, FLEX)?;
                        continue;
                    }
                    let d = m.with_day(n - offset).unwrap();
                    let t = days_spent[d.day0() as usize];
                    let on = if hist {
                        s.date == Some(d)
                    } else {
                        s.picked_day() == d
                    };
                    let v = self.button(
                        &r,
                        &d.day().to_string(),
                        Pick(d),
                        FLEX,
                        if on {
                            PURPLE
                        } else if t > 0 {
                            if t * 3 >= peak * 2 {
                                0x7862cf
                            } else if t * 3 >= peak {
                                0xb2a0fa
                            } else {
                                self.soft
                            }
                        } else {
                            self.card
                        },
                        if on {
                            WHITE
                        } else if t > 0 {
                            if t * 3 >= peak * 2 {
                                WHITE
                            } else if t * 3 >= peak {
                                0x281854
                            } else {
                                self.accent
                            }
                        } else {
                            self.ink
                        },
                        13,
                    )?;
                    self.desc(&v, &format!("{d} · {}", s.book.money(t)))?;
                }
                Ok(())
            })?
        }
        Ok(())
    }
    pub fn chip_state(&self, v: &Obj, on: bool) -> Result {
        self.shape(
            v,
            if on { self.soft } else { self.bg },
            12,
            on.then_some(self.accent),
        )?;
        self.int(
            v,
            "setTextColor",
            argb(if on { self.accent } else { self.ink }),
        )?;
        self.e.v(v, "setSelected", "(Z)V", &[on.into()])
    }
    fn entry(&self, p: &Obj, s: &App) -> Result {
        self.space(p, 10)?;
        self.e.frame(|| {
            let frame = self.stack(p, WRAP)?;
            self.scene(&frame, false)?;
            let c = self.linear(true)?;
            self.layer(&frame, &c, WRAP)?;
            self.pad(&c, 16, 11)?;
            let spent = total(s.book.in_month(month(s.day)));
            let limit = s.book.budget_for(s.day);
            let left = limit - spent;
            let r = self.row(&c)?;
            let balance = self.label(
                &r,
                if left < 0 {
                    crate::i18n::tr("Over budget")
                } else {
                    crate::i18n::tr("Remaining budget")
                },
                14,
                0xf2edff,
                true,
                WRAP,
            )?;
            self.action(&balance, Open(Budget))?;
            let edit = self.button(&r, "", Open(Budget), 36, HERO, WHITE, 14)?;
            self.int(&edit, "setBackgroundColor", 0)?;
            self.icon(&edit, art::PEN, WHITE, 16, true)?;
            self.desc(&edit, crate::i18n::tr("Edit budget"))?;
            self.int(&edit, "setMinHeight", self.px(32))?;
            self.col(&r, FLEX)?;
            self.help_button(&r, &crate::guide_topics::EXPENSE, true)?;
            let amount = self.label(
                &c,
                &s.book.money(left.abs()),
                if left.abs() > 9999999 { 26 } else { 34 },
                WHITE,
                true,
                FILL,
            )?;
            self.fit_amount(&amount, &s.book.money(left.abs()), 34.)?;
            if self.motion == Motion::Saved {
                self.confirmed(&amount)?
            }
            self.space(&c, 8)?;
            let track = self.row(&c)?;
            let lane = self.col(&track, ((self.width.min(680) - 50) * 54 / 100).max(132))?;
            self.meter(
                &lane,
                spent,
                limit,
                if left < 0 { 0xffad9c } else { 0x85f4d7 },
                0x9385da,
            )?;
            let info = self.label(
                &c,
                &crate::i18n::phrase(
                    "{} spent of {}",
                    &[&s.book.money(spent), &s.book.money(limit)],
                ),
                13,
                WHITE,
                true,
                FILL,
            )?;
            self.desc(&info, crate::i18n::tr("Monthly budget used"))?;
            Ok(())
        })?;
        let c = self.card(p, self.card)?;
        let r = self.row(&c)?;
        self.label(&r, crate::i18n::tr("New expense"), 18, self.ink, true, FLEX)?;
        let name = if s.today == s.day {
            crate::i18n::tr("Today").into()
        } else {
            crate::i18n::date(s.day, "%d %b %Y")
        };
        let date = self.btn(&r, &format!("{name}  ▾"), Open(Dates), WRAP, false)?;
        self.icon(&date, art::CAL, self.accent, 16, false)?;
        let r = self.row(&c)?;
        self.field(&r, AMOUNT, "0.00", &s.amount, true, FLEX)?;
        let units = self.button(
            &r,
            &format!("{} ▾", s.book.unit()),
            Open(Budget),
            WRAP,
            self.card,
            self.accent,
            16,
        )?;
        self.desc(&units, crate::i18n::tr("Budget and currency"))?;
        let r = self.row(&c)?;
        for (i, v) in [5, 10, 20, 50].into_iter().enumerate() {
            let key = self.button(
                &r,
                &format!("+{v}"),
                Plus(v),
                FLEX,
                self.soft,
                self.accent,
                15,
            )?;
            self.int(&key, "setTextDirection", 3)?;
            if matches!(self.motion, Motion::Tab(_)) {
                self.reveal(&key, 45 + i as i64 * 35)?;
            }
        }
        self.button(
            &r,
            crate::i18n::tr("Clear"),
            Action::ClearAmount,
            if crate::i18n::code() == "fr" {
                WRAP
            } else {
                FLEX
            },
            self.soft,
            self.red,
            if self.width < 350 { 12 } else { 13 },
        )?;
        let r = self.row(&c)?;
        self.label(&r, crate::i18n::tr("Category"), 15, self.ink, true, FLEX)?;
        self.button(
            &r,
            crate::i18n::tr("Manage"),
            Open(Categories),
            WRAP,
            self.card,
            self.accent,
            14,
        )?;
        let mut cats: Vec<_> = s.book.cats.iter().collect();
        if !s.more && cats.len() > 9 {
            cats.truncate(9);
            if !cats.iter().any(|c| c.id == s.selected) {
                cats[8] = s.book.category(&s.selected)
            }
        }
        let cols = if self.width < 345 { 2 } else { 3 };
        for chunk in cats.chunks(cols) {
            self.e.frame(|| {
                let r = self.row(&c)?;
                for cat in chunk {
                    let v = self.button(
                        &r,
                        cat.display(),
                        Select(cat.id.clone()),
                        FLEX,
                        self.bg,
                        self.ink,
                        if cat.display().chars().count() > 13 {
                            11
                        } else {
                            13
                        },
                    )?;
                    self.chip_state(&v, s.selected == cat.id)?;
                    self.category_icon(
                        &v,
                        cat,
                        if cat.symbols.len() == 3 { 20 } else { 23 },
                        true,
                    )?;
                    if self.motion == Motion::Reveal && s.more {
                        self.reveal(&v, 0)?;
                    }
                }
                for _ in chunk.len()..cols {
                    self.col(&r, FLEX)?;
                }
                Ok(())
            })?
        }
        if s.book.cats.len() > 9 {
            self.btn(
                &c,
                if s.more {
                    crate::i18n::tr("Show less")
                } else {
                    crate::i18n::tr("All categories")
                },
                More,
                FILL,
                false,
            )?;
        }
        self.space(&c, 7)?;
        self.field(
            &c,
            NOTE,
            crate::i18n::tr("Note (optional)"),
            &s.note,
            false,
            FILL,
        )?;
        self.space(&c, 4)?;
        let save = self.btn(
            &c,
            crate::i18n::tr(if crate::i18n::code() == "en" {
                "Add expense"
            } else {
                "Save expense"
            }),
            Add,
            FILL,
            true,
        )?;
        self.desc(&save, crate::i18n::tr("Save expense"))?;
        self.plan_preview(&c, s)?;
        if self.motion == Motion::Saved {
            self.pop(&save)?;
        }
        self.e.frame(|| {
            let c = self.card(p, self.card)?;
            let entries: Vec<_> = s
                .book
                .entries
                .iter()
                .rev()
                .filter(|x| x.date == s.day)
                .collect();
            self.title(
                &c,
                &format!(
                    "{}  ·  {}",
                    crate::i18n::date(s.day, "%a, %d %b"),
                    s.book.money(total(entries.iter().copied()))
                ),
            )?;
            let r = self.row(&c)?;
            let monday = s.day - Duration::days(s.day.weekday().num_days_from_monday() as i64);
            for n in 0..7 {
                let d = monday + Duration::days(n);
                if (100..=9999).contains(&d.year()) {
                    self.button(
                        &r,
                        &format!("{}\n{}", crate::i18n::initials()[n as usize], d.day()),
                        Pick(d),
                        FLEX,
                        if d == s.day { PURPLE } else { self.bg },
                        if d == s.day { WHITE } else { self.ink },
                        12,
                    )?;
                }
            }
            if entries.is_empty() {
                self.info(&c, crate::i18n::tr("No expenses on this day."))?
            }
            for x in entries.iter().take(60) {
                self.item(&c, s, x)?
            }
            if entries.len() > 60 {
                self.btn(
                    &c,
                    crate::i18n::tr("View full history"),
                    Tab(2),
                    FILL,
                    false,
                )?;
            }
            Ok(())
        })
    }
    fn item(&self, p: &Obj, s: &App, x: &Entry) -> Result {
        self.e.frame(|| {
            let cat = s.book.category(&x.cat);
            let r = self.row(p)?;
            self.pad(&r, 0, 5)?;
            self.shape(&r, self.card, 14, None)?;
            self.action(&r, Action::EditExpense(x.id.clone()))?;
            self.category_badge(&r, cat)?;
            let col = self.col(&r, FLEX)?;
            let price = s.book.money(x.value());
            let compact = self.width < 370 || price.chars().count() > 10 || cat.symbols.len() > 1;
            let heading = if compact {
                self.col(&col, FILL)?
            } else {
                self.row(&col)?
            };
            self.label(
                &heading,
                cat.display(),
                15,
                self.ink,
                true,
                if compact { FILL } else { FLEX },
            )?;
            let value = self.label(
                &heading,
                &price,
                15,
                self.ink,
                true,
                if compact { FILL } else { WRAP },
            )?;
            if let Some(added) = x.added() {
                let text = crate::i18n::entry_stamp(x.date, added);
                let stamp = self.label(&col, &text, 12, self.dim, false, FILL)?;
                self.pad(&stamp, 3, 1)?;
                self.icon(&stamp, art::TIME, self.dim, 13, false)?;
                self.int(&stamp, "setCompoundDrawablePadding", self.px(4))?;
                if added.date_naive() == x.date {
                    self.desc(&stamp, &crate::i18n::phrase("Added at {}", &[&text]))?;
                }
            }
            if !crate::device::masked() && (!x.details.empty() || !s.book.ledger.wallets.is_empty())
            {
                let raw = [
                    s.book.ledger.name(x.details.wallet),
                    &x.details.sub,
                    &x.details.tags,
                    &x.details.source,
                ]
                .into_iter()
                .filter(|v| !v.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
                self.label(&col, &raw, 12, self.accent, false, FILL)?;
            }
            if s.has_receipt(self.e, self.a, x)? {
                self.button(
                    &col,
                    crate::i18n::tr("Receipt"),
                    Action::Plan(crate::planner::Op::Receipt(x.id.clone())),
                    FILL,
                    self.soft,
                    self.accent,
                    12,
                )?;
            }
            if !x.note().is_empty() {
                self.label(&col, x.note(), 13, self.dim, false, FILL)?;
            }
            let edit = self.edit_button(
                &r,
                &x.id,
                &crate::i18n::phrase("Edit {} expense", &[&cat.display()]),
            )?;
            if let Motion::Updated(i) = self.motion {
                if s.book.entries.get(i).is_some_and(|entry| entry.id == x.id) {
                    self.tween(&edit, "rotation", &[-18., 7., 0.], 120, 365)?;
                    for axis in ["scaleX", "scaleY"] {
                        self.tween(&value, axis, &[0.88, 1.06, 1.], 135, 320)?;
                    }
                    self.tween(&r, "alpha", &[0.45, 1.], 100, 280)?;
                }
            }
            let v = self.button(&r, "", Delete(x.id.clone()), 43, self.card, self.dim, 14)?;
            self.icon(&v, art::BIN, self.dim, 18, true)?;
            self.pad(&v, 0, 13)?;
            self.int(&v, "setCompoundDrawablePadding", 0)?;
            self.desc(
                &v,
                &crate::i18n::phrase("Delete {} expense", &[&cat.display()]),
            )?;
            Ok(())
        })
    }
    pub(crate) fn meter(&self, p: &Obj, value: Money, max: Money, fg: u32, bg: u32) -> Result {
        let r = self.row(p)?;
        self.pad(&r, 2, 6)?;
        let frac = (value as f32 / max.max(1) as f32).clamp(0., 1.);
        for (f, c) in [(frac, fg), (1. - frac, bg)] {
            if f > 0. {
                let v = self.widget("android/view/View")?;
                self.shape(&v, c, 5, None)?;
                if c == fg
                    && (self.motion.entry()
                        || self.motion == Motion::Saved
                        || self.motion == Motion::Chart)
                {
                    self.grow(&v, false)?;
                }
                let lp = self.e.make(
                    "android/widget/LinearLayout$LayoutParams",
                    "(IIF)V",
                    &[0.into(), self.px(7).into(), f.into()],
                )?;
                self.e.v(
                    &r,
                    "addView",
                    "(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V",
                    &[(&v).into(), (&lp).into()],
                )?;
            }
        }
        Ok(())
    }

    fn period_head(&self, p: &Obj, s: &App) -> Result {
        self.month_control(p, s.period)?;
        self.export_buttons(p)
    }
    fn history(&self, p: &Obj, s: &App) -> Result {
        self.period_head(p, s)?;
        self.space(p, 10)?;
        self.e.frame(|| {
            let frame = self.stack(p, WRAP)?;
            self.scene(&frame, false)?;
            let panel = self.linear(true)?;
            self.layer(&frame, &panel, WRAP)?;
            self.pad(&panel, 15, 16)?;
            let heading = self.row(&panel)?;
            self.label(
                &heading,
                crate::i18n::tr("Monthly total"),
                15,
                0xeeeaff,
                true,
                FLEX,
            )?;
            self.help_button(&heading, &crate::guide_topics::HISTORY, true)?;
            let value = self.label(&panel, "", 30, WHITE, true, FILL)?;
            self.int(&value, "setId", HISTORY_TOTAL)?;
            self.space(&panel, 8)?;
            let r = self.row(&panel)?;
            let cal = self.button(
                &r,
                crate::i18n::tr("Calendar"),
                Calendar,
                WRAP,
                if s.calendar { WHITE } else { 0x352575 },
                if s.calendar { PURPLE } else { WHITE },
                14,
            )?;
            self.icon(
                &cal,
                art::CAL,
                if s.calendar { PURPLE } else { WHITE },
                18,
                false,
            )?;
            Ok(())
        })?;
        if s.calendar {
            let calendar = self.card(p, self.card)?;
            self.e.frame(|| self.calendar_shell(&calendar))?;
            if self.motion == Motion::Reveal {
                self.reveal(&calendar, 0)?;
            }
        }
        let c = self.card(p, self.card)?;
        let r = self.row(&c)?;
        self.field(
            &r,
            QUERY,
            crate::i18n::tr("Search expenses"),
            &s.query,
            false,
            FLEX,
        )?;
        self.btn(&r, crate::i18n::tr("Search"), Search, WRAP, true)?;
        let r = self.row(&c)?;
        let filter = if s.filter.is_empty() {
            crate::i18n::tr("All categories")
        } else {
            s.book.category(&s.filter).display()
        };
        self.btn(&r, &format!("{filter}  ▾"), Open(Filter), FLEX, false)?;
        self.btn(
            &r,
            if s.ascending {
                crate::i18n::tr("Oldest ↑")
            } else {
                crate::i18n::tr("Newest ↓")
            },
            Order,
            WRAP,
            false,
        )?;
        self.region(&c, RESULTS)
    }
    fn history_values(&self, root: &Obj, s: &App) -> Result {
        let all: Vec<_> = s.book.in_month(s.period).collect();
        let dates = all.iter().map(|x| x.date).collect::<HashSet<_>>().len();
        self.monthly_text(
            root,
            HISTORY_TOTAL,
            &s.book.money(total(all.iter().copied())),
        )?;
        let c = self.replace_region(root, RESULTS)?;
        self.month_change(&c)?;
        let term = normalize_number(&s.query.to_lowercase());
        let mut groups = BTreeMap::<Day, Vec<&Entry>>::new();
        let mut sum = 0;
        let mut count = 0;
        for x in all {
            if (!s.filter.is_empty() && x.cat != s.filter) || s.date.is_some_and(|d| x.date != d) {
                continue;
            }
            if !term.is_empty()
                && !normalize_number(
                    &format!(
                        "{} {} {} {} {:.2} {}",
                        s.book.category(&x.cat).display(),
                        s.book.category(&x.cat).name,
                        format!(
                            "{} {} {} {} {}",
                            x.note(),
                            x.details.tags,
                            x.details.sub,
                            x.details.source,
                            s.book.ledger.name(x.details.wallet)
                        ),
                        s.book.money(x.value()),
                        x.amt,
                        x.added()
                            .map(|t| t.format("%H:%M:%S").to_string())
                            .unwrap_or_default()
                    )
                    .to_lowercase(),
                )
                .contains(&term)
            {
                continue;
            }
            groups.entry(x.date).or_default().push(x);
            sum += x.value();
            count += 1
        }
        let filtered = !s.filter.is_empty() || !term.is_empty() || s.date.is_some();
        let r = self.row(&c)?;
        if filtered {
            self.label(
                &r,
                &crate::i18n::phrase("{} results  ·  {}", &[&count, &s.book.money(sum)]),
                14,
                self.ink,
                true,
                FLEX,
            )?;
            self.btn(&r, crate::i18n::tr("Clear filters"), Clear, WRAP, false)?;
            self.info(&c, crate::i18n::tr("Exports include unfiltered records."))?
        } else {
            self.label(
                &r,
                &crate::i18n::phrase(
                    match (count, dates) {
                        (1, 1) => "{} expense in {} day",
                        (_, 1) => "{} expenses in {} day",
                        _ => "{} expenses in {} days",
                    },
                    &[&count, &dates],
                ),
                14,
                self.dim,
                true,
                FLEX,
            )?;
            if dates > 1 {
                self.button(
                    &r,
                    if s.folded.len() == dates {
                        crate::i18n::tr("Expand all")
                    } else {
                        crate::i18n::tr("Collapse all")
                    },
                    Fold(None),
                    WRAP,
                    self.card,
                    self.accent,
                    14,
                )?;
            }
        }
        if count == 0 {
            self.info(&c, crate::i18n::tr("No matching expenses."))?
        }
        let mut groups = groups.into_iter().collect::<Vec<_>>();
        if !s.ascending {
            groups.reverse()
        }
        let mut shown = 0;
        for (d, mut items) in groups {
            // Entries are appended in save order. Apply the day sort within each group too.
            if !s.ascending {
                items.reverse();
            }
            let closed = s.folded.contains(&d);
            self.e.frame(|| {
                let r = self.row(&c)?;
                self.shape(&r, self.bg, 11, None)?;
                self.pad(&r, 6, 10)?;
                self.label(
                    &r,
                    &crate::i18n::date(d, "%a, %d %B"),
                    14,
                    self.ink,
                    true,
                    FLEX,
                )?;
                self.label(
                    &r,
                    &format!(
                        "{}  {}",
                        s.book.money(total(items.iter().copied())),
                        if closed { "›" } else { "⌄" }
                    ),
                    14,
                    self.accent,
                    true,
                    WRAP,
                )?;
                self.action(&r, Fold(Some(d)))
            })?;
            if closed {
                continue;
            }
            for (i, x) in items.into_iter().enumerate() {
                if shown == s.limit {
                    self.btn(&c, crate::i18n::tr("Show more"), Next, FILL, false)?;
                    return Ok(());
                }
                if self.motion == Motion::Unfold(d) && i < 7 {
                    self.e.frame(|| {
                        let slot = self.col(&c, FILL)?;
                        self.item(&slot, s, x)?;
                        self.rise(&slot, 8, i as i64 * 20, 210)?;
                        self.tween(&slot, "alpha", &[0.15, 1.], i as i64 * 20, 180)
                    })?;
                } else {
                    self.item(&c, s, x)?;
                }
                shown += 1
            }
        }
        Ok(())
    }
    fn dashboard(&self, p: &Obj, s: &App) -> Result {
        self.period_head(p, s)?;
        let c = self.card(p, self.card)?;
        for (row, names) in [
            [
                crate::i18n::tr("Monthly total"),
                crate::i18n::tr("Daily average"),
            ],
            [
                crate::i18n::tr("Top category"),
                crate::i18n::tr("Remaining"),
            ],
        ]
        .iter()
        .enumerate()
        {
            let r = self.row(&c)?;
            for (col, name) in names.iter().enumerate() {
                let cell = self.col(&r, FLEX)?;
                let title = self.label(&cell, name, 14, self.dim, false, FILL)?;
                let i = (row * 2 + col) as i32;
                if i == 3 {
                    self.int(&title, "setId", BALANCE_TITLE)?;
                }
                let val = self.label(
                    &cell,
                    "",
                    19,
                    if i == 0 { self.accent } else { self.ink },
                    true,
                    FILL,
                )?;
                self.int(&val, "setId", METRIC + i)?;
            }
            self.space(&c, 6)?;
        }
        self.region(&c, METER)?;
        self.e.frame(|| {
            let c = self.card(p, self.card)?;
            let heading = self.row(&c)?;
            self.label(
                &heading,
                crate::i18n::tr("Spending trend"),
                18,
                self.ink,
                true,
                FLEX,
            )?;
            self.help_button(&heading, &crate::guide_topics::DASHBOARD, false)?;
            let r = self.row(&c)?;
            for (i, name) in [
                crate::i18n::tr("Cumulative"),
                crate::i18n::tr("Daily"),
                crate::i18n::tr("12 months"),
            ]
            .iter()
            .enumerate()
            {
                let active = s.trend == i;
                self.button(
                    &r,
                    name,
                    Trend(i),
                    FLEX,
                    if active { PURPLE } else { self.soft },
                    if active { WHITE } else { self.accent },
                    if self.width < 365 { 11 } else { 13 },
                )?;
            }
            self.space(&c, 5)?;
            self.chart_controls(&c, s)
        })?;
        let c = self.card(p, self.card)?;
        self.title(&c, crate::i18n::tr("Spending by category"))?;
        let r = self.row(&c)?;
        self.btn(
            &r,
            [
                crate::i18n::tr("By amount"),
                crate::i18n::tr("By frequency"),
                crate::i18n::tr("By name"),
            ][s.sort],
            Sort,
            FLEX,
            false,
        )?;
        self.btn(
            &r,
            if s.palette {
                crate::i18n::tr("My colours")
            } else {
                crate::i18n::tr("Default colours")
            },
            Palette,
            FLEX,
            false,
        )?;
        self.region(&c, RANKS)
    }
    fn dashboard_values(&self, root: &Obj, s: &App) -> Result {
        let m = s.period;
        let b = &s.book;
        let sum = total(b.in_month(m));
        let left = b.budget_for(s.period) - sum;
        let mut ranks = b.ranks(m);
        let elapsed = elapsed_days(m, s.today);
        let balance = if left < 0 {
            crate::i18n::tr("Over budget")
        } else {
            crate::i18n::tr("Remaining")
        };
        self.monthly_text(root, BALANCE_TITLE, balance)?;
        self.int(
            &find(self.e, root, METRIC + 3)?,
            "setTextColor",
            argb(if left < 0 {
                self.red
            } else if self.dark {
                0x85f4d7
            } else {
                0x08715e
            }),
        )?;
        for (i, amount) in [
            b.money(sum),
            b.money((sum + elapsed as Money / 2) / elapsed as Money),
            ranks
                .first()
                .map_or("—".into(), |r| r.0.display().to_owned()),
            b.money(left.abs()),
        ]
        .iter()
        .enumerate()
        {
            self.monthly_text(root, METRIC + i as i32, amount)?;
        }
        let meter = self.replace_region(root, METER)?;
        self.meter(&meter, sum, b.budget_for(s.period), self.accent, self.soft)?;
        self.dashboard_summary(&meter, s)?;
        self.e.frame(|| self.draw_plot(root, s))?;
        let c = self.replace_region(root, RANKS)?;
        self.month_change(&c)?;
        if ranks.is_empty() {
            self.info(
                &c,
                crate::i18n::tr("Your categories will appear here after you add an expense."),
            )?;
        }
        match s.sort {
            1 => ranks.sort_by_key(|r| std::cmp::Reverse(r.1)),
            2 => ranks.sort_by_key(|r| r.0.display().to_lowercase()),
            _ => {}
        }
        if sum > 0 {
            self.e.frame(|| {
                let image = self.widget("android/widget/ImageView")?;
                let bitmap = crate::paint::distribution(self, &ranks, s.palette, sum)?;
                self.e.v(
                    &image,
                    "setImageBitmap",
                    "(Landroid/graphics/Bitmap;)V",
                    &[(&bitmap).into()],
                )?;
                self.e
                    .v(&image, "setAdjustViewBounds", "(Z)V", &[true.into()])?;
                if self.motion == Motion::Chart {
                    self.pop(&image)?;
                }
                self.place(&c, &image, FILL, WRAP, 0)
            })?
        }
        for (i, (cat, n, value)) in ranks.iter().enumerate() {
            self.e.frame(|| {
                let panel = self.col(&c, FILL)?;
                self.pad(&panel, 0, 6)?;
                let r = self.row(&panel)?;
                let label = self.label(&r, cat.display(), 15, self.ink, true, FLEX)?;
                self.category_icon(
                    &label,
                    cat,
                    if cat.symbols.len() > 1 { 16 } else { 19 },
                    false,
                )?;
                self.label(
                    &r,
                    &format!("{}  ›", s.book.money(*value)),
                    15,
                    self.accent,
                    true,
                    WRAP,
                )?;
                let col = crate::paint::shade(cat, i, s.palette);
                self.meter(&panel, *value, sum, col, self.line)?;
                self.info(
                    &panel,
                    &format!(
                        "{}  ·  {:.1}%",
                        crate::i18n::expenses(*n),
                        100. * (*value as f64) / sum.max(1) as f64
                    ),
                )?;
                self.action(&panel, Rank(cat.id.clone()))
            })?
        }
        Ok(())
    }
}
