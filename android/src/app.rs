use crate::motion::Motion;
use crate::{
    drive::{self, Plan},
    modal,
    model::*,
    platform::*,
    reports,
    view::*,
    Result,
};
use chrono::{Datelike, Duration};
use jni::{objects::GlobalRef, JNIEnv};
use std::{
    cell::RefCell,
    collections::HashSet,
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    time::Instant,
};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Page {
    Welcome,
    Main,
    Appearance,
    Guide,
    Planner,
    Language,
    Updates,
    Owner,
    Sharing,
    Backup,
    Budget,
    Currency,
    Categories,
    Color,
    Symbols,
    Dates,
    Expense,
    ExpenseCategory,
    ExpenseWallet,
    Filter,
    Restore,
    SignOut,
    Copy,
    Conflict,
}
#[derive(Clone, Debug)]
pub enum Action {
    Plan(crate::planner::Op),
    Help(Option<&'static crate::guide::Article>),
    FindHelp,
    ClearHelp,
    Theme(&'static str),
    Language(&'static str),
    Tab(usize),
    Open(Page),
    Back,
    Skip,
    Budget,
    ClearAmount,
    ChooseUnit(&'static str),
    FindUnit,
    MoreUnits,
    Pick(Day),
    Today(i64),
    Move(i32),
    More,
    Select(String),
    Plus(i128),
    Add,
    EditExpense(String),
    EditCategory(String),
    EditWallet(usize),
    SaveExpense,
    Delete(String),
    Undo,
    Create,
    Remove(String),
    Edit(String),
    SymbolsFor(String),
    SymbolGroup(usize),
    ToggleSymbol(&'static str),
    AutoSymbol,
    ApplySymbols,
    Color(String),
    Custom,
    Calendar,
    Filter(String),
    Search,
    Clear,
    Order,
    Fold(Option<Day>),
    Next,
    Trend(usize),
    Point(i32),
    Sort,
    Palette,
    Rank(String),
    Connect,
    Sync,
    SignOut,
    Privacy,
    ShareActivity,
    UnlockOwner,
    RefreshOwner,
    ForgetOwner,
    DownloadApk,
    CancelApk,
    InstallApk,
    Releases,
    NotificationSettings,
    CheckUpdates,
    Copy(bool),
    Resolve(bool),
    Export(&'static str),
    Import,
    Restore,
}
struct Snapshot {
    owner: String,
    remote: String,
    local: String,
    token: String,
}
pub(crate) enum Done {
    Csv(Vec<Entry>),
    Scan(String),
    Fetched(String, String, String),
    Uploaded(String, String),
    Imported(Book),
    Saved,
}
pub struct App {
    pub plan: crate::planner::State,
    pub guide: crate::guide::Guide,
    locked: bool,
    prompting: bool,
    auth_cb: Option<GlobalRef>,
    activity: GlobalRef,
    handler: GlobalRef,
    pub(crate) dir: PathBuf,
    raw: String,
    pub book: Book,
    pub theme: String,
    pub(crate) language_from: Page,
    pub updates: crate::updates::State,
    pub audience: crate::audience::State,
    pub page: Page,
    pub tab: usize,
    pub today: Day,
    pub day: Day,
    pub period: Day,
    pub picker: Day,
    pub selected: String,
    pub editing: Category,
    pub draft: Category,
    pub expense_edit: Option<crate::editor::Draft>,
    pub symbol_group: usize,
    pub amount: String,
    pub note: String,
    pub edit: String,
    pub currency: String,
    pub unit_query: String,
    pub unit_count: usize,
    pub picker_color: crate::picker::Hsv,
    offsets: std::collections::HashMap<(Page, usize), i32>,
    pub more: bool,
    pub undo: Option<(usize, Entry)>,
    pub query: String,
    pub filter: String,
    pub date: Option<Day>,
    pub calendar: bool,
    pub ascending: bool,
    pub folded: HashSet<Day>,
    pub limit: usize,
    pub trend: usize,
    pub point: Option<usize>,
    pub sort: usize,
    pub palette: bool,
    pub restore: Option<Book>,
    pub email: String,
    pub label: String,
    pub detail: String,
    pub comparison: String,
    actions: Vec<Action>,
    fixed_actions: usize,
    dialog_actions: Vec<Action>,
    dialog_fixed: usize,
    pub plot: Option<crate::chart::Plot>,
    pub(crate) id: String,
    account: String,
    foreground: bool,
    leaving: bool,
    reopen: bool,
    manual: bool,
    busy: bool,
    pending: Option<Receiver<std::result::Result<Done, String>>>,
    due: Option<Instant>,
    snapshot: Option<Snapshot>,
    export: Option<(&'static str, Book, Day)>,
    report: Option<(&'static str, String, Receiver<bool>)>,
}
fn device_zone<'a>(e: &Env<'a>) -> Result<Obj<'a>> {
    e.static_obj(
        "java/util/TimeZone",
        "getDefault",
        "()Ljava/util/TimeZone;",
        &[],
    )
}
fn local_time(e: &Env, zone: &Obj, ms: i64) -> Result<AddedAt> {
    let offset = e.call(zone, "getOffset", "(J)I", &[ms.into()])?.i()?;
    local_instant(ms, offset).ok_or_else(|| "Invalid device time.".into())
}
pub(crate) fn load_book(e: &Env, raw: &str) -> Result<Book> {
    let mut book = Book::parse(raw)?;
    let zone = device_zone(e)?;
    for entry in &mut book.entries {
        if let Some(ms) = entry.legacy_millis() {
            entry.legacy_added_at = Some(local_time(e, &zone, ms)?);
        }
    }
    Ok(book)
}
pub(crate) fn instant(e: &Env) -> Result<AddedAt> {
    local_time(e, &device_zone(e)?, now() as i64)
}
fn today(e: &Env) -> Result<Day> {
    Ok(e.date(now(), "yyyy-MM-dd")?.parse()?)
}
pub(crate) fn profile(dir: &std::path::Path, id: &str) -> PathBuf {
    if id.is_empty() {
        dir.to_owned()
    } else {
        dir.join(format!("profile-{id}"))
    }
}
impl App {
    fn new(e: &Env, a: &Obj) -> Result<Self> {
        crate::i18n::load(e, a)?;
        let appearance = e.pref(a, "appearance")?;
        let pref = e.pref(a, "drive")?;
        let id = e.get(&pref, "active", "")?;
        let email = e.get(&pref, "account", "")?;
        if !id.is_empty() && (!drive::safe(&id) || email.is_empty()) {
            return Err("Invalid profile.".into());
        }
        let dir = PathBuf::from(e.text(&e.obj(a, "getFilesDir", "()Ljava/io/File;", &[])?)?);
        let raw = read(&profile(&dir, &id))?;
        let book = if raw.is_empty() {
            Book::default()
        } else {
            load_book(e, &raw)?
        };
        let day = today(e)?;
        let theme = e.get(&appearance, "theme", "system")?;
        let welcomed = !id.is_empty()
            || e.call(
                &appearance,
                "getBoolean",
                "(Ljava/lang/String;Z)Z",
                &[(&e.js("welcomed")?).into(), false.into()],
            )?
            .z()?;
        let main = e.static_obj(
            "android/os/Looper",
            "getMainLooper",
            "()Landroid/os/Looper;",
            &[],
        )?;
        let handler = e.global(&e.make(
            "android/os/Handler",
            "(Landroid/os/Looper;)V",
            &[(&main).into()],
        )?)?;
        Ok(Self {
            plan: crate::device::state(e, a)?,
            guide: crate::guide::Guide::new(Page::Main, 0),
            locked: false,
            prompting: false,
            auth_cb: None,
            activity: e.global(a)?,
            handler,
            dir,
            raw,
            selected: book.first(),
            draft: Category::draft(book.cats.len()),
            expense_edit: None,
            book,
            theme,
            language_from: Page::Appearance,
            updates: Default::default(),
            audience: crate::audience::State::new(e, a, &email, &id)?,
            page: if welcomed { Page::Main } else { Page::Welcome },
            tab: 0,
            today: day,
            day,
            period: month(day),
            picker: month(day),
            editing: Category::draft(0),
            symbol_group: 0,
            amount: String::new(),
            note: String::new(),
            edit: String::new(),
            currency: String::new(),
            unit_query: String::new(),
            unit_count: 30,
            picker_color: Default::default(),
            offsets: Default::default(),
            more: false,
            undo: None,
            query: String::new(),
            filter: String::new(),
            date: None,
            calendar: false,
            ascending: false,
            folded: HashSet::new(),
            limit: 60,
            trend: 0,
            point: None,
            sort: 0,
            palette: true,
            restore: None,
            label: if id.is_empty() { "Backup" } else { "Drive" }.into(),
            detail: "Saved on this phone".into(),
            comparison: String::new(),
            email,
            id,
            account: String::new(),
            foreground: false,
            leaving: false,
            reopen: false,
            manual: false,
            busy: false,
            pending: None,
            due: None,
            snapshot: None,
            export: None,
            report: None,
            actions: Vec::new(),
            fixed_actions: 0,
            dialog_actions: Vec::new(),
            dialog_fixed: 0,
            plot: None,
        })
    }
    fn style_for(&self, id: &str) -> Category {
        if id.is_empty() {
            self.draft.clone()
        } else {
            self.book.category(id).clone()
        }
    }
    fn apply_style(&mut self, e: &Env, a: &Obj) -> Result {
        if self.editing.id.is_empty() {
            self.draft = self.editing.clone();
        } else {
            let mut book = self.book.clone();
            let category = book
                .cats
                .iter_mut()
                .find(|c| c.id == self.editing.id)
                .ok_or("Category unavailable.")?;
            if category.color != self.editing.color || category.symbols != self.editing.symbols {
                category.color = self.editing.color.clone();
                category.symbols = self.editing.symbols.clone();
                self.change(e, a, book)?;
            }
        }
        self.edit.clear();
        self.page = Page::Categories;
        Ok(())
    }
    fn capture(&mut self, e: &Env, a: &Obj) -> Result {
        match self.page {
            Page::Main if self.tab == 0 => {
                self.amount = input(e, a, AMOUNT)?;
                self.note = input(e, a, NOTE)?
            }
            Page::Expense => self.expense_draft()?.capture(e, a)?,
            Page::Planner => self.plan.capture(e, a)?,
            Page::Guide if self.guide.article.is_none() => {
                self.guide.query = input(e, a, crate::guide::SEARCH_FIELD)?;
            }
            Page::Main if self.tab == 2 => self.query = input(e, a, QUERY)?,
            Page::Currency => self.unit_query = input(e, a, QUERY)?,
            Page::Categories => self.draft.name = input(e, a, NEW_NAME)?,
            Page::Budget | Page::Color => self.edit = input(e, a, EDIT)?,
            _ => {}
        }
        Ok(())
    }
    pub(crate) fn draw<'a>(
        &mut self,
        e: &Env<'a>,
        a: &Obj<'a>,
        retain: bool,
        animate: bool,
    ) -> Result {
        self.present(
            e,
            a,
            retain,
            if animate { Motion::Page } else { Motion::Still },
        )
    }
    fn present<'l>(&mut self, e: &Env<'l>, a: &Obj<'l>, retain: bool, motion: Motion) -> Result {
        if self.page.is_dialog() {
            crate::feedback::clear(e, a)?;
            let mut ui = Ui::new(e, a, &self.theme)?;
            ui.action_base = modal::ACTION_BASE;
            ui.motion = if ui.motion_enabled {
                motion
            } else {
                Motion::Still
            };
            self.dialog_fixed = ui.dialog(self, retain)?;
            self.dialog_actions = ui.actions.into_inner();
            return Ok(());
        }
        let scroll = if retain {
            let v = find(e, a, SCROLL)?;
            if v.is_null() {
                0
            } else {
                e.call(&v, "getScrollY", "()I", &[])?.i()?
            }
        } else {
            self.offsets
                .remove(&(self.page, self.tab))
                .unwrap_or_default()
        };
        let mut ui = Ui::new(e, a, &self.theme)?;
        ui.motion = if ui.motion_enabled {
            motion
        } else {
            Motion::Still
        };
        self.refresh_plot();
        self.fixed_actions = ui.render(self, scroll)?;
        let saved = match motion {
            Motion::Saved => self.book.entries.last(),
            Motion::Updated(index) => self.book.entries.get(index),
            _ => None,
        };
        if let Some(entry) = saved {
            let amount = self.book.money(cents(entry.amt));
            let name = self.book.category(&entry.cat).display();
            let limit = self.book.ledger.caps.get(&entry.cat);
            let warning = limit
                .is_some_and(|v| self.book.cap_used(entry.date, &entry.cat) * 5 >= *v as Money * 4)
                || total(self.book.in_month(entry.date)) * 5
                    >= self.book.budget_for(entry.date) * 4;
            let (title, detail) = if matches!(motion, Motion::Updated(_)) {
                let date = crate::i18n::date(
                    entry.date,
                    if entry.date.year() == self.today.year() {
                        "%d %b"
                    } else {
                        "%d %b %Y"
                    },
                );
                ("Expense updated", format!("{name}  ·  {date}"))
            } else {
                let detail = match entry.added() {
                    Some(at) => format!("{name}  ·  {}", at.format("%H:%M:%S")),
                    None => name.to_owned(),
                };
                (
                    if warning {
                        "Budget alert · 80% or more used"
                    } else {
                        "Expense added"
                    },
                    detail,
                )
            };
            let title = crate::i18n::tr(title);
            if ui
                .notice(title, &detail, Some(&amount), false, Some(&entry.id))
                .is_err()
            {
                e.clear();
                let _ = e.toast(a, &format!("{title} · {detail} · {amount}"));
            }
        }
        if motion == Motion::Launch && self.page == Page::Main {
            ui.intro()?;
        }
        self.actions = ui.actions.into_inner();
        Ok(())
    }
    fn filters(&mut self) {
        self.folded.clear();
        self.filter.clear();
        self.query.clear();
        self.date = None;
        self.limit = 60
    }
    pub(crate) fn change(&mut self, e: &Env, a: &Obj, mut b: Book) -> Result {
        b.ts = now();
        let text = serde_json::to_string(&b)?;
        replace(&profile(&self.dir, &self.id), &self.raw, &text)
            .map_err(|_| "Save failed. Previous records kept.")?;
        crate::tools::snapshot(&profile(&self.dir, &self.id), &self.raw);
        self.book = b;
        self.raw = text;
        if self.page == Page::Planner {
            self.plan.refresh = true;
        }
        crate::device::refresh(e, a, self);
        if !self.id.is_empty() {
            self.status(e, a, "Pending", "Saved on this phone. Waiting for Drive.")?;
            self.schedule(e, a, 750)?
        }
        Ok(())
    }
    pub fn trend_limit(&self) -> usize {
        if self.trend == 2 {
            return 12;
        }
        let end = match self.period.cmp(&month(self.today)) {
            std::cmp::Ordering::Less => days(self.period),
            std::cmp::Ordering::Equal => self.today.day(),
            std::cmp::Ordering::Greater => 0,
        };
        self.book
            .in_month(self.period)
            .map(|x| x.date.day())
            .max()
            .unwrap_or(0)
            .max(end) as usize
    }
    fn refresh_plot(&mut self) {
        self.plot =
            (self.page == Page::Main && self.tab == 1).then(|| crate::chart::Plot::new(self));
    }
    fn move_month<'l>(&mut self, e: &Env<'l>, a: &Obj<'l>, n: i32) -> Result {
        if self.page == Page::Dates {
            self.picker = shift(self.picker, n);
        } else {
            crate::feedback::clear(e, a)?;
            self.period = shift(self.period, n);
            self.point = None;
            // Keep the user's search, category filter and sort order.
            self.date = None;
            self.folded.clear();
            self.limit = 60;
        }
        self.refresh_plot();
        let mut ui = Ui::new(e, a, &self.theme)?;
        if ui.motion_enabled {
            ui.motion = Motion::Month(n.signum());
        }
        if self.page == Page::Dates {
            ui.action_base = modal::ACTION_BASE;
            ui.actions
                .borrow_mut()
                .extend_from_slice(&self.dialog_actions[..self.dialog_fixed]);
            ui.month_values(&find(e, a, modal::OVERLAY)?, self)?;
            self.dialog_actions = ui.actions.into_inner();
        } else {
            ui.actions
                .borrow_mut()
                .extend_from_slice(&self.actions[..self.fixed_actions]);
            ui.month_values(a, self)?;
            self.actions = ui.actions.into_inner();
        }
        Ok(())
    }
    fn act<'l>(&mut self, e: &Env<'l>, a: &Obj<'l>, act: Action) -> Result {
        use Action::*;
        self.capture(e, a)?;
        if matches!(
            act,
            Import | Export("json") | Connect | SignOut | Open(Page::SignOut) | Sync
        ) && (self.busy || self.pending.is_some() || self.export.is_some())
        {
            return e.toast(a, "Please wait for the current task.");
        }
        let motion = match &act {
            Tab(to) if *to != self.tab => Motion::Tab((*to as i32 - self.tab as i32).signum()),
            Trend(_) | Palette | Sort | SymbolGroup(_) => Motion::Chart,
            Add => Motion::Saved,
            Fold(Some(day)) if self.folded.contains(day) => Motion::Unfold(*day),
            More | Calendar | Fold(_) | Create | Delete(_) | Next => Motion::Reveal,
            _ => Motion::Still,
        };
        let old = (self.page, self.tab);
        let underlay = self.underlay();
        let mut restore_y = 0;
        let mut keep = true;
        let mut update = None;
        let mut apply = matches!(act, Pick(_) | Budget | Restore | Filter(_) | Skip);
        match act {
            Help(article) => {
                let panel = find(e, a, modal::PANEL)?;
                let y = if self.page.is_dialog() && !panel.is_null() {
                    e.call(&panel, "getScrollY", "()I", &[])?.i()?
                } else {
                    0
                };
                if self.page != Page::Guide {
                    self.guide = crate::guide::Guide::new(self.page, y);
                } else if article.is_some() {
                    self.guide.index_y = Some(y);
                } else {
                    restore_y = self.guide.index_y.take().unwrap_or_default();
                }
                self.guide.article = article;
                self.page = Page::Guide;
                keep = false;
            }
            FindHelp | ClearHelp => {
                if matches!(act, ClearHelp) {
                    self.guide.query.clear();
                }
                keep = false;
            }
            Plan(op) => {
                if self.pending.is_some()
                    && matches!(
                        op,
                        crate::planner::Op::ConfirmBackup
                            | crate::planner::Op::Csv(_)
                            | crate::planner::Op::Encrypted(_)
                            | crate::planner::Op::Scan
                    )
                {
                    return e.toast(a, "Please wait for the current task.");
                }
                use crate::planner::Op;
                keep = !matches!(op, Op::Go(_) | Op::ConfirmImport);
                let affects_background = matches!(op, Op::Dynamic | Op::Private | Op::Shift(_));
                self.plan_action(e, a, op)?;
                if old.0 == Page::Planner {
                    self.plan.refresh |= affects_background;
                    apply = self.page == Page::Main;
                }
            }
            Back => match self.page {
                Page::Guide => {
                    if let Some(y) = self.guide.index_y.take() {
                        self.guide.article = None;
                        restore_y = y;
                    } else {
                        self.page = self.guide.origin;
                        restore_y = self.guide.parent_y;
                        self.guide = crate::guide::Guide::new(Page::Main, 0);
                    }
                    keep = false;
                }
                Page::Planner => {
                    use crate::planner::Panel::*;
                    if self.plan.panel == Import {
                        self.go(Reports);
                        keep = false;
                    } else {
                        apply = self.plan.refresh;
                        self.go(Home);
                    }
                }
                Page::Main if self.tab == 0 => return e.v(a, "finish", "()V", &[]),
                Page::Main => self.tab = 0,
                Page::Welcome => return self.act(e, a, Skip),
                Page::Language => self.page = self.language_from,
                Page::Backup if self.busy && !self.id.is_empty() => {
                    // An existing account can continue syncing in the background.
                    // Defer conflicts to the next explicit review if the user leaves.
                    self.manual = false;
                    self.page = Page::Main;
                }
                Page::Backup if self.busy || self.pending.is_some() => {
                    return e.toast(a, "Please wait for the current task.");
                }
                Page::Owner | Page::Sharing => self.page = Page::Backup,
                Page::ExpenseCategory | Page::ExpenseWallet => self.page = Page::Expense,
                Page::Dates if self.expense_edit.is_some() => self.page = Page::Expense,
                Page::Expense => {
                    self.expense_edit = None;
                    self.page = Page::Main;
                }
                Page::Currency => self.page = Page::Budget,
                Page::Color | Page::Symbols => {
                    self.page = Page::Categories;
                    self.edit.clear()
                }
                Page::SignOut | Page::Restore => {
                    self.restore = None;
                    self.page = Page::Backup
                }
                Page::Copy | Page::Conflict => {
                    self.snapshot = None;
                    self.busy = false;
                    self.page = if find(e, a, SCROLL)?.is_null() {
                        Page::Welcome
                    } else {
                        Page::Backup
                    };
                    self.status(
                        e,
                        a,
                        if self.id.is_empty() {
                            "Backup"
                        } else {
                            "Drive"
                        },
                        "Sync cancelled. Copies unchanged.",
                    )?
                }
                _ => self.page = Page::Main,
            },
            Tab(i) => {
                if i == 2 && self.tab != 2 {
                    self.filters()
                }
                self.tab = i;
                if i == 3 {
                    self.go(crate::planner::Panel::Home)
                }
                self.page = Page::Main;
                keep = false
            }
            Open(Page::Language) => {
                self.language_from = self.page;
                self.page = Page::Language;
            }
            Language(code) => {
                e.set(&e.pref(a, "appearance")?, &[("language", code)], false)?;
                crate::i18n::select(code);
                self.page = if self.language_from == Page::Welcome {
                    Page::Welcome
                } else {
                    Page::Main
                };
                // Keep the welcome backdrop until the user actually chooses a profile.
                apply = true;
            }
            Open(Page::Owner) => {
                if !self.audience.owner {
                    return Ok(());
                }
                self.audience.load(e, a, false)?;
                self.page = Page::Owner;
            }
            ShareActivity => self.audience.toggle(e, a)?,
            UnlockOwner => self.audience.load(e, a, true)?,
            RefreshOwner => self.audience.load(e, a, false)?,
            ForgetOwner => self.audience.forget_key(e, a)?,
            Open(Page::Updates) => {
                self.updates.automatic = false;
                self.updates.start(e, a, false)?;
                self.page = Page::Updates;
            }
            CheckUpdates => self.updates.start(e, a, true)?,
            NotificationSettings => return crate::alerts::settings(e, a),
            Releases => {
                let link = self
                    .updates
                    .release
                    .as_ref()
                    .map_or_else(|| crate::updates::RELEASES.to_owned(), |r| r.notes());
                return e.open_link(a, &link);
            }
            DownloadApk => {
                if let Some(r) = &self.updates.release {
                    self.updates.download.begin(e, a, r)?;
                }
            }
            CancelApk => self.updates.download = Default::default(),
            InstallApk => {
                self.updates.download.install(e, a, false)?;
            }
            Open(Page::Currency) => {
                self.page = Page::Currency;
                self.unit_query.clear();
                self.unit_count = 30;
            }
            FindUnit => {
                self.unit_count = 30;
                keep = false;
            }
            MoreUnits => self.unit_count += 30,
            ChooseUnit(code) => {
                self.currency = code.into();
                self.page = Page::Budget;
            }
            Open(p) => {
                if self.busy && p == Page::SignOut {
                    return e.toast(a, "Wait for sync to finish.");
                }
                self.page = p;
                if p == Page::Dates {
                    self.picker = month(self.picked_day());
                }
                self.edit = if p == Page::Budget {
                    self.currency = self.book.currency.clone();
                    crate::i18n::decimal(format_amount(cents(self.book.budget)))
                } else {
                    String::new()
                }
            }
            Skip => {
                if self.busy {
                    return e.toast(a, "Finish or cancel Google sign-in first.");
                }
                e.set(&e.pref(a, "appearance")?, &[], true)?;
                self.page = Page::Main;
                self.start_updates(e, a);
            }
            Theme(mode) => {
                if mode != self.theme {
                    e.set(&e.pref(a, "appearance")?, &[("theme", mode)], false)?;
                    self.theme = mode.into();
                    apply = true;
                }
                self.page = Page::Main;
            }
            Budget => {
                let mut b = self.book.clone();
                b.budget = amount(&self.edit)?;
                b.currency = self.currency.clone();
                self.change(e, a, b)?;
                self.page = Page::Main
            }
            Today(n) => return self.act(e, a, Pick(today(e)? + Duration::days(n))),
            Pick(d) => {
                if self.page == Page::Dates && self.expense_edit.is_some() {
                    self.expense_draft()?.date = d;
                    self.page = Page::Expense;
                } else if self.page == Page::Main && self.tab == 2 {
                    self.date = if self.date == Some(d) { None } else { Some(d) };
                    self.folded.clear()
                } else {
                    self.day = d;
                    self.period = month(d);
                    self.point = None;
                    self.page = Page::Main;
                    self.filters()
                }
            }
            Move(n) => return self.move_month(e, a, n),
            ClearAmount => {
                let id = if self.page == Page::Expense {
                    self.expense_draft()?.amount.clear();
                    crate::editor::PRICE
                } else if self.page == Page::Budget {
                    self.edit.clear();
                    EDIT
                } else {
                    self.amount.clear();
                    AMOUNT
                };
                return set_text(e, &find(e, a, id)?, "");
            }
            Plus(n) => {
                let old = if self.amount.trim().is_empty() {
                    0
                } else {
                    cents(amount(&self.amount)?)
                };
                self.amount = crate::i18n::decimal(format_amount(old + n * 100));
                let v = find(e, a, AMOUNT)?;
                set_text(e, &v, &self.amount)?;
                return e.v(
                    &v,
                    "setSelection",
                    "(I)V",
                    &[(self.amount.len() as i32).into()],
                );
            }
            More => self.more = !self.more,
            Select(id) => {
                // Keep keyboard focus, the caret and the current scroll position.
                let ui = Ui::new(e, a, &self.theme)?;
                for (index, action) in self.actions.iter().enumerate() {
                    if let Select(cat) = action {
                        if cat == &id || cat == &self.selected {
                            let v = find(e, a, 1000 + index as i32)?;
                            ui.chip_state(&v, cat == &id)?;
                            if cat == &id {
                                ui.pop(&v)?;
                            }
                        }
                    }
                }
                self.selected = id;
                return Ok(());
            }
            Add => {
                if self.selected.is_empty() {
                    return e.toast(a, "Choose a category.");
                }
                let amt = amount(&self.amount)?;
                if amt < 0.01 {
                    return e.toast(
                        a,
                        &crate::i18n::phrase("Enter at least 0.01 {}.", &[&self.book.unit()]),
                    );
                }
                let added_at = local_time(e, &device_zone(e)?, now() as i64)?;
                let mut b = self.book.clone();
                b.entries.push(Entry {
                    details: crate::finance::Details {
                        wallet: self.plan.wallet,
                        ..self.plan.meta.clone()
                    },
                    added_at: Some(added_at),
                    legacy_added_at: None,
                    id: unique('e'),
                    cat: self.selected.clone(),
                    date: self.day,
                    amt,
                    note: Some(self.note.trim().into()),
                });
                self.change(e, a, b)?;
                self.attach_saved(e, a);
                self.plan.meta = Default::default();
                self.period = month(self.day);
                self.amount.clear();
                self.note.clear();
                self.more = false;
                self.undo = None;
                self.point = None;
                self.filters();
            }
            EditExpense(id) => {
                let entry = self
                    .book
                    .entries
                    .iter()
                    .find(|x| x.id == id)
                    .ok_or(crate::editor::STALE)?;
                self.expense_edit = Some(crate::editor::Draft::new(entry));
                self.page = Page::Expense;
            }
            EditCategory(id) => {
                self.expense_draft()?.cat = id;
                self.page = Page::Expense;
            }
            EditWallet(index) => {
                self.expense_draft()?.details.wallet = index;
                self.page = Page::Expense;
            }
            SaveExpense => {
                let mut book = self.book.clone();
                if let Some(index) = self.expense_draft()?.apply(&mut book)? {
                    self.change(e, a, book)?;
                    update = Some(index);
                    apply = true;
                }
                self.expense_edit = None;
                self.page = Page::Main;
            }
            Delete(id) => {
                let mut b = self.book.clone();
                if let Some(i) = b.entries.iter().position(|r| r.id == id) {
                    let r = b.entries.remove(i);
                    b.ledger.bin.push(r.clone());
                    self.change(e, a, b)?;
                    self.undo = Some((i, r));
                    e.toast(a, "Expense deleted")?
                }
            }
            Undo => {
                if let Some((i, r)) = self.undo.clone() {
                    let mut b = self.book.clone();
                    b.ledger.bin.retain(|x| x.id != r.id);
                    b.entries.insert(i.min(b.entries.len()), r);
                    self.change(e, a, b)?;
                    self.undo = None
                }
            }
            Create => {
                let n = self.draft.name.trim();
                if n.is_empty() || n.chars().count() > 30 {
                    return e.toast(a, "Use a category name of 1–30 characters.");
                }
                if self.book.cats.iter().any(|c| {
                    c.name.to_lowercase() == n.to_lowercase()
                        || c.display().to_lowercase() == n.to_lowercase()
                }) {
                    return e.toast(a, "This category already exists.");
                }
                let mut b = self.book.clone();
                let id = unique('c');
                b.cats.push(Category {
                    id: id.clone(),
                    name: n.into(),
                    ..self.draft.clone()
                });
                self.change(e, a, b)?;
                self.selected = id;
                self.draft = Category::draft(self.book.cats.len());
                e.toast(a, "Category created")?
            }
            Remove(id) => {
                if self
                    .book
                    .entries
                    .iter()
                    .chain(&self.book.ledger.bin)
                    .any(|x| x.cat == id)
                    || self.book.ledger.rules.iter().any(|r| r.cat == id)
                    || self.book.ledger.caps.contains_key(&id)
                {
                    return e.toast(a, "This category still has expenses.");
                }
                let mut b = self.book.clone();
                b.cats.retain(|c| c.id != id);
                self.change(e, a, b)?;
                if self.selected == id {
                    self.selected = self.book.first()
                }
                self.undo = None;
                self.filters();
            }
            Edit(id) => {
                self.editing = self.style_for(&id);
                self.edit = self.editing.color.clone();
                self.picker_color =
                    crate::picker::Hsv::from_rgb(color(&self.edit).unwrap_or_default());
                self.page = Page::Color;
            }
            SymbolsFor(id) => {
                self.editing = self.style_for(&id);
                self.symbol_group = if self.editing.symbols.is_empty() {
                    0
                } else {
                    crate::symbols::group(&self.editing)
                };
                self.page = Page::Symbols;
            }
            SymbolGroup(i) => {
                if self.symbol_group == i {
                    return Ok(());
                }
                self.symbol_group = i;
            }
            ToggleSymbol(_) | AutoSymbol => {
                if let ToggleSymbol(key) = act {
                    self.editing.toggle(key)?;
                } else {
                    self.editing.symbols.clear();
                }
                let mut ui = Ui::new(e, a, &self.theme)?;
                ui.action_base = modal::ACTION_BASE;
                return ui.update_symbols(&self.editing, &self.dialog_actions);
            }
            Custom => return self.act(e, a, Color(self.edit.trim().to_owned())),
            Color(hex) => {
                if color(&hex).is_none() {
                    return e.toast(a, "Use a colour like #7659EE.");
                }
                self.editing.color = hex;
                self.apply_style(e, a)?;
                apply = true;
            }
            ApplySymbols => {
                self.apply_style(e, a)?;
                apply = true;
            }
            Calendar => self.calendar = !self.calendar,
            Filter(cat) => {
                self.filter = cat;
                self.page = Page::Main;
                self.folded.clear();
                self.limit = 60
            }
            Clear => self.filters(),
            Search => {
                self.folded.clear();
                self.limit = 60
            }
            Order => {
                self.ascending = !self.ascending;
                self.limit = 60
            }
            Fold(Some(d)) => {
                if !self.folded.remove(&d) {
                    self.folded.insert(d);
                }
            }
            Fold(None) => {
                let dates: HashSet<_> = self.book.in_month(self.period).map(|r| r.date).collect();
                if self.folded == dates {
                    self.folded.clear()
                } else {
                    self.folded = dates
                }
            }
            Next => self.limit += 60,
            Trend(i) => {
                self.trend = i;
                self.point = None
            }
            Point(delta) => {
                if let Some(plot) = &self.plot {
                    plot.step_by(e, a, &mut self.point, delta)?;
                }
                return Ok(());
            }
            Sort => self.sort = (self.sort + 1) % 3,
            Palette => self.palette = !self.palette,
            Rank(id) => {
                self.filters();
                self.filter = id;
                self.offsets.remove(&(Page::Main, 2));
                self.tab = 2
            }
            Privacy => return e.privacy(a),
            Connect => {
                if !self.busy && self.id.is_empty() {
                    self.busy = true;
                    self.manual = true;
                    self.status(e, a, "Connecting", "Choose your Google account.")?;
                    e.google_picker(a)?
                }
                return Ok(());
            }
            Sync => return self.sync(e, a, true),
            SignOut => {
                if !self.busy {
                    e.set(
                        &e.pref(a, "drive")?,
                        &[("active", ""), ("account", "")],
                        false,
                    )?;
                    return self.restart(e, a);
                }
            }
            Copy(copy) => {
                let snap = self.snapshot.take().ok_or("Sign in again.")?;
                if copy {
                    replace(&profile(&self.dir, &snap.owner), "", &self.raw)?
                }
                return self.activate(e, a, &snap.owner);
            }
            Resolve(phone) => {
                let snap = self.snapshot.take().ok_or("Sync again.")?;
                self.page = Page::Backup;
                if phone {
                    self.send(e, a, snap)?
                } else {
                    self.download(e, a, &snap)?;
                    return Ok(());
                }
            }
            Export(kind) => {
                if self.report.is_some() || self.export.is_some() {
                    return e.toast(a, "An export is already in progress.");
                }
                let mime = match kind {
                    "pdf" => "application/pdf",
                    "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                    _ => "application/json",
                };
                let name = if kind == "json" {
                    "expenses-backup.json".into()
                } else {
                    format!("expenses-{}.{kind}", self.period.format("%Y-%m"))
                };
                e.document(a, Some((&name, mime)))?;
                self.export = Some((kind, self.book.clone(), self.period));
                return Ok(());
            }
            Import => return e.document(a, None),
            Restore => {
                if let Some(b) = self.restore.clone() {
                    self.change(e, a, b)?;
                    self.selected = self.book.first();
                    self.reset_plan();
                    self.filters();
                    self.undo = None;
                    self.restore = None;
                    self.page = Page::Main;
                    self.point = None;
                    e.toast(a, "Backup restored")?
                }
            }
        }
        // Closing a picker leaves the old view tree, its actions and live
        // inputs intact. Rebuild under the outgoing layer only after an edit.
        if old.0.is_dialog() && self.page == underlay {
            let cover = find(e, a, modal::OVERLAY)?;
            self.dialog_actions.clear();
            self.dialog_fixed = 0;
            if apply {
                self.present(
                    e,
                    a,
                    old.1 == self.tab,
                    update.map_or(Motion::Still, Motion::Updated),
                )?;
            }
            if !cover.is_null() {
                let ui = Ui::new(e, a, &self.theme)?;
                if apply {
                    dismiss(e, &cover)?;
                    ui.layer(&find(e, a, 0x01020002)?, &cover, FILL)?;
                }
                return ui.dismiss_dialog(&cover);
            }
            return Ok(());
        }
        let changed = old != (self.page, self.tab)
            || (matches!(self.page, Page::Planner | Page::Guide) && !keep);
        if changed && !self.page.is_dialog() && matches!(old.0, Page::Main | Page::Categories) {
            let scroll = find(e, a, SCROLL)?;
            if !scroll.is_null() {
                self.offsets
                    .insert(old, e.call(&scroll, "getScrollY", "()I", &[])?.i()?);
            }
        }
        let effect = if changed && motion == Motion::Still {
            Motion::Page
        } else {
            motion
        };
        self.present(e, a, keep && !changed, effect)?;
        if restore_y > 0 && self.page.is_dialog() {
            Ui::new(e, a, &self.theme)?.restore_scroll(&find(e, a, modal::PANEL)?, restore_y)?;
        }
        Ok(())
    }

    fn report_finished<'l>(&mut self, e: &Env<'l>, a: &Obj<'l>) -> Result {
        let Some((kind, name, rx)) = &self.report else {
            return Ok(());
        };
        let ok = match rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return Ok(()),
            Err(_) => false,
            Ok(ok) => ok,
        };
        let title = if ok {
            crate::i18n::phrase("{} saved", &[&kind])
        } else {
            crate::i18n::phrase("Could not save {}. Try another folder.", &[&kind])
        };
        let name = name.clone();
        self.report = None;
        crate::feedback::clear(e, a)?;
        if !ok || self.page.is_dialog() {
            return e.toast(a, &title);
        }
        Ui::new(e, a, &self.theme)?.notice(&title, &name, None, false, None)
    }
    fn start_updates(&mut self, e: &Env, a: &Obj) {
        if self.page != Page::Welcome
            && !(self.page == Page::Guide && self.guide.origin == Page::Welcome)
            && !crate::updates::store_build()
        {
            if e.frame(|| crate::alerts::schedule(e, a)).is_err() {
                e.clear();
            }
            if self.updates.start_on_open(e, a).is_err() {
                e.clear();
            }
        }
    }
    fn notification<'l>(&mut self, e: &Env<'l>, a: &Obj<'l>, i: &Obj) -> Result {
        if !i.is_null() && matches!(self.page, Page::Main | Page::Planner) {
            let action = e.obj(i, "getAction", "()Ljava/lang/String;", &[])?;
            let name = if action.is_null() {
                String::new()
            } else {
                e.string(action)?
            };
            if matches!(
                name.as_str(),
                "app.myexpenses.ADD" | "app.myexpenses.INCOME" | "app.myexpenses.BILLS"
            ) {
                self.capture(e, a)?;
                match name.as_str() {
                    "app.myexpenses.ADD" => {
                        self.go(crate::planner::Panel::Home);
                        self.tab = 0;
                        self.day = today(e)?;
                    }
                    "app.myexpenses.INCOME" => self.go(crate::planner::Panel::Income),
                    _ => self.go(crate::planner::Panel::Bills),
                }
                return self.draw(e, a, false, true);
            }
            if name == "android.intent.action.SEND" {
                self.capture(e, a)?;
                let text = e.obj(
                    i,
                    "getStringExtra",
                    "(Ljava/lang/String;)Ljava/lang/String;",
                    &[(&e.js("android.intent.extra.TEXT")?).into()],
                )?;
                if !text.is_null() {
                    self.go(crate::planner::Panel::Smart);
                    self.plan.fields[0] = e.string(text)?.chars().take(2048).collect();
                    return self.draw(e, a, false, true);
                }
                let u = e.obj(
                    i,
                    "getParcelableExtra",
                    "(Ljava/lang/String;)Landroid/os/Parcelable;",
                    &[(&e.js("android.intent.extra.STREAM")?).into()],
                )?;
                if !u.is_null() && e.text(&u)?.starts_with("content://") {
                    return self.scan(e, a, &u);
                }
            }
            if name == "app.myexpenses.UPDATES" && self.page == Page::Main {
                self.updates.automatic = false;
                self.updates.start(e, a, true)?;
                self.capture(e, a)?;
                self.page = Page::Updates;
                self.draw(e, a, false, true)?;
            }
        }
        Ok(())
    }
    fn poll_updates<'l>(&mut self, e: &Env<'l>, a: &Obj<'l>) -> Result {
        let finished =
            self.updates
                .download
                .poll(e, a, self.page == Page::Updates && self.foreground)?;
        if finished && self.foreground && self.page != Page::Updates {
            e.toast(
                a,
                if self.updates.download.ready() {
                    "Update ready. Open App updates to install."
                } else {
                    "Download failed. Try again in App updates."
                },
            )?;
        }
        let fresh = self.updates.receive() || finished;
        if !fresh && !self.updates.deferred {
            return Ok(());
        }
        self.updates.deferred = false;
        if !self.foreground {
            return Ok(());
        }
        if self.page == Page::Updates {
            self.draw(e, a, true, false)?;
            self.updates.mark_offered(e, a)?;
            return Ok(());
        }
        let Some(release) = &self.updates.release else {
            return Ok(());
        };
        // Offer once on a quiet main screen. Never interrupt a form, a
        // consent screen, transfer or another window to draw an alert.
        if self.page != Page::Main
            || self.export.is_some()
            || self.report.is_some()
            || !self.updates.should_offer(release)
        {
            return Ok(());
        }
        // On a Google profile the initial sync can outlast the splash.
        // Give it time to finish, without stacking timers or blocking edits.
        // A delayed retry after a network error should not hide an update.
        let imminent = self
            .due
            .is_some_and(|time| time.saturating_duration_since(Instant::now()).as_secs() < 2);
        let syncing = !self.id.is_empty() && (imminent || self.busy || self.pending.is_some());
        if !find(e, a, crate::launch::INTRO)?.is_null() || syncing {
            if self.updates.retries >= 45 {
                return Ok(());
            }
            self.updates.retries += 1;
            self.updates.deferred = true;
            let root = find(e, a, ROOT)?;
            e.v(
                &root,
                "removeCallbacks",
                "(Ljava/lang/Runnable;)Z",
                &[a.into()],
            )?;
            return e.v(
                &root,
                "postDelayed",
                "(Ljava/lang/Runnable;J)Z",
                &[a.into(), 300i64.into()],
            );
        }
        if self.busy || self.pending.is_some() {
            return Ok(());
        }
        self.capture(e, a)?;
        if self.tab == 3
            || !self.amount.is_empty()
            || !self.note.is_empty()
            || !self.query.is_empty()
        {
            return Ok(());
        }
        let focus = e.obj(a, "getCurrentFocus", "()Landroid/view/View;", &[])?;
        if !focus.is_null()
            && matches!(
                e.call(&focus, "getId", "()I", &[])?.i()?,
                AMOUNT | NOTE | QUERY
            )
        {
            return Ok(());
        }
        self.updates.automatic = true;
        self.page = Page::Updates;
        if let Err(error) = self.draw(e, a, false, true) {
            self.page = Page::Main;
            return Err(error);
        }
        self.updates.mark_offered(e, a)
    }

    fn post(&self, e: &Env, a: &Obj, ms: i64) -> Result {
        e.v(
            self.handler.as_obj(),
            "removeCallbacks",
            "(Ljava/lang/Runnable;)V",
            &[a.into()],
        )?;
        e.v(
            self.handler.as_obj(),
            "postDelayed",
            "(Ljava/lang/Runnable;J)Z",
            &[a.into(), ms.into()],
        )
    }
    fn restart(&mut self, e: &Env, a: &Obj) -> Result {
        self.foreground = false;
        self.due = None;
        self.busy = true;
        e.v(a, "recreate", "()V", &[])
    }
    fn schedule(&mut self, e: &Env, a: &Obj, ms: u64) -> Result {
        self.due = Some(Instant::now() + std::time::Duration::from_millis(ms));
        self.post(
            e,
            a,
            if self.pending.is_some() {
                150
            } else {
                ms as i64
            },
        )
    }
    fn status(&mut self, e: &Env, a: &Obj, label: &str, detail: &str) -> Result {
        self.label = label.into();
        self.detail = detail.into();
        let badge = find(e, a, STATUS)?;
        if !badge.is_null() {
            set_text(e, &badge, crate::i18n::tr(label))?;
        }
        let cover = find(e, a, modal::OVERLAY)?;
        if !cover.is_null() {
            modal::refresh_status(e, &cover, self)?;
        }
        Ok(())
    }
    fn sync(&mut self, e: &Env, a: &Obj, manual: bool) -> Result {
        if self.busy
            || self.pending.is_some()
            || self.id.is_empty()
            || !self.foreground
            || self.export.is_some()
        {
            return Ok(());
        }
        self.due = None;
        self.account = self.email.clone();
        self.busy = true;
        self.manual = manual;
        self.status(e, a, "Syncing…", "Checking Google Drive…")?;
        e.authorize(a, &self.account)
    }
    pub(crate) fn job(
        &mut self,
        e: &Env,
        a: &Obj,
        f: impl FnOnce(&Env) -> Result<Done> + Send + 'static,
    ) -> Result {
        if self.pending.is_some() {
            return Err("Please wait for the current operation.".into());
        }
        let (tx, rx) = mpsc::channel();
        let vm = e.vm()?;
        let language = crate::i18n::code();
        std::thread::Builder::new()
            .name("expenses-io".into())
            .spawn(move || {
                crate::i18n::select(language);
                let run = || -> Result<Done> {
                    let _attached = vm.attach_current_thread()?;
                    let j = Env::new(vm.get_env()?);
                    let r = f(&j);
                    if r.is_err() {
                        j.clear()
                    }
                    r
                };
                let _ = tx.send(run().map_err(|err| {
                    if err.downcast_ref::<jni::errors::Error>().is_some() {
                        "Service unavailable. Check your connection and try again.".into()
                    } else {
                        err.to_string()
                    }
                }));
            })?;
        self.pending = Some(rx);
        self.post(e, a, 140)
    }
    fn authorized(&mut self, e: &Env, a: &Obj, res: &Obj) -> Result {
        if self.account.is_empty() {
            return Err("Select your account again.".into());
        }
        if e.call(res, "hasResolution", "()Z", &[])?.z()? {
            if !self.manual || !self.foreground {
                return Err("Tap Sync now to reconnect Google Drive.".into());
            }
            let pi = e.obj(
                res,
                "getPendingIntent",
                "()Landroid/app/PendingIntent;",
                &[],
            )?;
            let sender = e.obj(
                &pi,
                "getIntentSender",
                "()Landroid/content/IntentSender;",
                &[],
            )?;
            return e.v(
                a,
                "startIntentSenderForResult",
                "(Landroid/content/IntentSender;ILandroid/content/Intent;III)V",
                &[
                    (&sender).into(),
                    42.into(),
                    (&Obj::null()).into(),
                    0.into(),
                    0.into(),
                    0.into(),
                ],
            );
        }
        let list = e.obj(res, "getGrantedScopes", "()Ljava/util/List;", &[])?;
        if !e
            .call(
                &list,
                "contains",
                "(Ljava/lang/Object;)Z",
                &[(&e.js(drive::SCOPE)?).into()],
            )?
            .z()?
        {
            return Err("Drive access was not granted.".into());
        }
        let token = e.string(e.obj(res, "getAccessToken", "()Ljava/lang/String;", &[])?)?;
        let expected = self.id.clone();
        self.job(e, a, move |j| {
            let (owner, remote) = drive::fetch(&drive::Connection(j, &token), &expected)?;
            Ok(Done::Fetched(owner, remote, token))
        })
    }
    fn result<'l>(&mut self, e: &Env<'l>, a: &Obj<'l>, req: i32, code: i32, i: &Obj) -> Result {
        if (81..=89).contains(&req) {
            return self.external_result(e, a, req, code, i);
        }
        if code != -1 || i.is_null() {
            if req == 2 {
                self.export = None
            }
            if req == 41 || req == 42 {
                return Err("Connection cancelled. Your records are unchanged.".into());
            }
            return Ok(());
        }
        match req {
            41 => {
                self.account = e.string(e.obj(
                    i,
                    "getStringExtra",
                    "(Ljava/lang/String;)Ljava/lang/String;",
                    &[(&e.js("authAccount")?).into()],
                )?)?;
                self.status(e, a, "Syncing…", "Checking Google Drive…")?;
                e.authorize(a, &self.account)
            }
            42 => {
                let result=e.obj(&e.google(a)?,"getAuthorizationResultFromIntent","(Landroid/content/Intent;)Lcom/google/android/gms/auth/api/identity/AuthorizationResult;",&[i.into()])?;
                self.authorized(e, a, &result)
            }
            1 | 2 => {
                let export = self.export.take();
                let uri = e.obj(i, "getData", "()Landroid/net/Uri;", &[])?;
                if e.string(e.obj(&uri, "getScheme", "()Ljava/lang/String;", &[])?)? != "content" {
                    return Err("Invalid file location.".into());
                }
                let uri = e.global(&uri)?;
                let r = e.global(&e.obj(
                    a,
                    "getContentResolver",
                    "()Landroid/content/ContentResolver;",
                    &[],
                )?)?;
                let made = today(e)?;
                let palette = self.palette;
                if let Some((kind @ ("pdf" | "xlsx"), book, m)) = export {
                    let label = if kind == "pdf" { "PDF" } else { "Excel" };
                    // The Android file picker lets the user change the suggested name.
                    let name = if kind == "pdf" {
                        format!(
                            "{} · {}",
                            crate::i18n::date(m, "%B %Y"),
                            crate::i18n::tr("Monthly report")
                        )
                    } else {
                        crate::i18n::tr("All expenses · Workbook").to_owned()
                    };
                    let (tx, rx) = mpsc::channel();
                    let vm = e.vm()?;
                    let activity = e.global(a)?;
                    let language = crate::i18n::code();
                    // A frozen snapshot lets a Drive sync and a report finish independently.
                    std::thread::Builder::new()
                        .name("expense-report".into())
                        .spawn(move || {
                            crate::i18n::select(language);
                            let Ok(_attached) = vm.attach_current_thread() else {
                                return;
                            };
                            let Ok(env) = vm.get_env() else { return };
                            let j = Env::new(env);
                            let write = || -> Result {
                                let bytes = if kind == "xlsx" {
                                    crate::excel::workbook(&book, m, made)?
                                } else {
                                    reports::pdf(&book, m, made, palette)?
                                };
                                let out = j.obj(
                                    r.as_obj(),
                                    "openOutputStream",
                                    "(Landroid/net/Uri;Ljava/lang/String;)Ljava/io/OutputStream;",
                                    &[uri.as_obj().into(), (&j.js("wt")?).into()],
                                )?;
                                j.stream_write(&out, &bytes)
                            };
                            let ok = write().is_ok();
                            if !ok {
                                j.clear();
                            }
                            if tx.send(ok).is_ok() {
                                let _ = j.v(
                                    activity.as_obj(),
                                    "runOnUiThread",
                                    "(Ljava/lang/Runnable;)V",
                                    &[activity.as_obj().into()],
                                );
                            }
                        })?;
                    if let Ok(ui) = Ui::new(e, a, &self.theme) {
                        if ui
                            .notice(
                                &crate::i18n::phrase("Saving {}…", &[&label]),
                                &name,
                                None,
                                true,
                                None,
                            )
                            .is_err()
                        {
                            e.clear();
                        }
                    } else {
                        e.clear();
                    }
                    self.report = Some((label, name, rx));
                    return Ok(());
                }
                self.job(e, a, move |j| {
                    if req == 1 {
                        let input = j.obj(
                            r.as_obj(),
                            "openInputStream",
                            "(Landroid/net/Uri;)Ljava/io/InputStream;",
                            &[uri.as_obj().into()],
                        )?;
                        let text = String::from_utf8(j.stream_read(&input)?)?;
                        return Ok(Done::Imported(
                            load_book(j, &text)
                                .map_err(|_| "Choose a valid JSON backup up to 16 MB.")?,
                        ));
                    }
                    let (_, book, _) = export.ok_or("Start export again.")?;
                    let bytes = serde_json::to_vec(&book)?;
                    let out = j.obj(
                        r.as_obj(),
                        "openOutputStream",
                        "(Landroid/net/Uri;Ljava/lang/String;)Ljava/io/OutputStream;",
                        &[uri.as_obj().into(), (&j.js("wt")?).into()],
                    )?;
                    j.stream_write(&out, &bytes)?;
                    Ok(Done::Saved)
                })
            }
            _ => Ok(()),
        }
    }
    fn activate(&mut self, e: &Env, a: &Obj, id: &str) -> Result {
        e.set(&e.pref(a, "appearance")?, &[], true)?;
        e.set(
            &e.pref(a, "drive")?,
            &[("active", id), ("account", &self.account)],
            false,
        )?;
        self.restart(e, a)
    }
    fn mark(&self, e: &Env, a: &Obj, id: &str, raw: &str, file: Option<&str>) -> Result {
        let p = e.pref(a, "drive")?;
        let base = format!("{id}.base");
        let hash = drive::digest(raw);
        let key = format!("{id}.file");
        let mut values = vec![(base.as_str(), hash.as_str())];
        if let Some(f) = file {
            values.push((key.as_str(), f))
        }
        e.set(&p, &values, false)
    }
    fn download(&mut self, e: &Env, a: &Obj, s: &Snapshot) -> Result {
        replace(&profile(&self.dir, &s.owner), &s.local, &s.remote)?;
        crate::tools::snapshot(&profile(&self.dir, &s.owner), &s.local);
        self.mark(e, a, &s.owner, &s.remote, None)?;
        self.restart(e, a)
    }
    fn send(&mut self, e: &Env, a: &Obj, s: Snapshot) -> Result {
        let own = e.get(&e.pref(a, "drive")?, &format!("{}.file", s.owner), "")?;
        self.status(e, a, "Syncing…", "Uploading a private backup…")?;
        self.job(e, a, move |j| {
            let file = drive::upload(
                &drive::Connection(j, &s.token),
                &s.owner,
                &own,
                &s.local,
                &s.remote,
            )?;
            Ok(Done::Uploaded(s.local, file))
        })
    }
    fn success(&mut self, e: &Env, a: &Obj, s: &str, file: Option<&str>) -> Result {
        self.mark(e, a, &self.id, s, file)?;
        self.busy = false;
        if s != self.raw {
            self.status(e, a, "Pending", "Saving newer changes…")?;
            self.schedule(e, a, 750)
        } else {
            self.due = None;
            self.status(
                e,
                a,
                "Synced",
                &crate::i18n::phrase(
                    "Up to date with Drive  ·  {}",
                    &[&crate::i18n::stamp(e, now(), false)?],
                ),
            )
        }
    }
    fn compare<'l>(
        &mut self,
        e: &Env<'l>,
        a: &Obj<'l>,
        owner: String,
        remote: String,
        token: String,
    ) -> Result {
        let dir = profile(&self.dir, &owner);
        let local = read(&dir)?;
        let s = Snapshot {
            owner,
            remote,
            local,
            token,
        };
        if self.id.is_empty() {
            if s.local.is_empty() && s.remote.is_empty() && !self.raw.is_empty() {
                self.comparison=crate::i18n::phrase("No backup was found for {}. Copy the offline expenses, categories and budget to this account? Your offline copy stays separate.",&[&self.account]);
                self.snapshot = Some(s);
                self.page = Page::Copy;
                return self.draw(e, a, false, true);
            }
            if s.local.is_empty() && !s.remote.is_empty() {
                replace(&dir, "", &s.remote)?;
                self.mark(e, a, &s.owner, &s.remote, None)?
            }
            return self.activate(e, a, &s.owner);
        }
        if self.raw != s.local {
            return Err("Local data changed. Reopen the app.".into());
        }
        let base = e.get(&e.pref(a, "drive")?, &format!("{}.base", self.id), "")?;
        match drive::decide(&s.local, &s.remote, &base) {
            Plan::Current => self.success(e, a, &s.local, None),
            Plan::Upload => self.send(e, a, s),
            Plan::Download => {
                // Do not discard unsubmitted fields or an open confirmation.
                self.capture(e, a)?;
                if !self.amount.is_empty()
                    || !self.note.is_empty()
                    || !self.plan.attached.is_empty()
                    || !matches!(self.page, Page::Main | Page::Backup)
                {
                    return Err(
                        "Finish editing, then tap Sync now to restore Drive changes.".into(),
                    );
                }
                self.download(e, a, &s)
            }
            Plan::Conflict => {
                if !self.manual {
                    return Err("Copies differ. Tap Sync now to review them.".into());
                }
                let desc = |raw: &str| -> Result<String> {
                    if raw.is_empty() {
                        return Ok(crate::i18n::tr("No backup").into());
                    }
                    let b = Book::parse(raw)?;
                    Ok(format!(
                        "{}  ·  {}",
                        crate::i18n::expenses(b.entries.len()),
                        if b.ts > 0 {
                            crate::i18n::stamp(e, b.ts, true)?
                        } else {
                            crate::i18n::tr("Undated").into()
                        }
                    ))
                };
                self.comparison=format!("{}\n{}\n\nGoogle Drive\n{}\n\n{}",crate::i18n::tr("This phone"),desc(&s.local)?,desc(&s.remote)?,crate::i18n::tr("The chosen copy replaces the other one. Cancel to save a JSON backup first."));
                self.snapshot = Some(s);
                self.page = Page::Conflict;
                self.draw(e, a, false, true)
            }
        }
    }
    pub fn connecting(&self) -> bool {
        self.busy && self.snapshot.is_none()
    }
    pub fn has_cloud(&self) -> bool {
        self.snapshot.as_ref().is_some_and(|s| !s.remote.is_empty())
    }
    fn tick<'l>(&mut self, e: &Env<'l>, a: &Obj<'l>) -> Result {
        if let Some(rx) = &self.pending {
            let msg = match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => return self.post(e, a, 160),
                Err(_) => Err("Operation interrupted.".to_owned()),
                Ok(m) => m,
            };
            self.pending = None;
            match msg? {
                Done::Fetched(owner, remote, token) => {
                    return self.compare(e, a, owner, remote, token)
                }
                Done::Uploaded(s, f) => return self.success(e, a, &s, Some(&f)),
                Done::Csv(rows) => {
                    self.capture(e, a)?;
                    self.go(crate::planner::Panel::Import);
                    self.plan.pending = rows;
                    self.draw(e, a, false, true)?;
                }
                Done::Scan(text) => {
                    self.capture(e, a)?;
                    self.go(crate::planner::Panel::Smart);
                    self.plan.fields[0] = crate::tools::receipt_text(&text);
                    self.draw(e, a, false, true)?;
                }
                Done::Saved => e.toast(a, "File saved")?,
                Done::Imported(b) => {
                    self.capture(e, a)?;
                    self.restore = Some(b);
                    self.page = Page::Restore;
                    self.draw(e, a, false, true)?
                }
            }
        }
        if let Some(time) = self.due {
            if time > Instant::now() {
                return self.post(
                    e,
                    a,
                    time.saturating_duration_since(Instant::now()).as_millis() as i64 + 1,
                );
            }
            if !self.busy && self.foreground && !matches!(self.page, Page::Restore | Page::SignOut)
            {
                self.sync(e, a, false)?
            }
        }
        Ok(())
    }
}

thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
enum Event<'l> {
    Create { restored: bool },
    Resume,
    Leave,
    Stop,
    Pause,
    Destroy,
    Config,
    Permission(i32),
    Intent(Obj<'l>),
    Click(Obj<'l>),
    Back,
    Run,
    Result(i32, i32, Obj<'l>),
    Complete(Obj<'l>),
}
fn dispatch<'l>(env: JNIEnv<'l>, a: Obj<'l>, event: Event<'l>) {
    let e = Env::new(env);
    let mut sync_event = matches!(
        event,
        Event::Complete(_) | Event::Result(41 | 42, _, _) | Event::Run
    );
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        APP.with(|cell| -> Result {
            let Ok(mut slot) = cell.try_borrow_mut() else {
                return Ok(());
            };
            if let Event::Create { restored } = event {
                let mut app = App::new(&e, &a)?;
                app.locked = app.plan.pin;
                if app.locked {
                    crate::device::secure(&e, &a, true)?;
                    crate::device::conceal(&e, &a, true)?;
                }
                app.present(
                    &e,
                    &a,
                    false,
                    if app.locked || restored {
                        Motion::Still
                    } else {
                        Motion::Launch
                    },
                )?;
                let intent = e.obj(&a, "getIntent", "()Landroid/content/Intent;", &[])?;
                app.notification(&e, &a, &intent)?;
                *slot = Some(app);
                return Ok(());
            }
            let Some(s) = slot.as_mut() else {
                return Ok(());
            };
            if !e.same(&a, s.activity.as_obj()) {
                return Ok(());
            }
            if s.locked && matches!(event, Event::Click(_) | Event::Back) {
                return Ok(());
            }
            match event {
                Event::Create { .. } => Ok(()),
                Event::Destroy => {
                    s.audience.pause(&e, &a)?;
                    e.v(
                        s.handler.as_obj(),
                        "removeCallbacksAndMessages",
                        "(Ljava/lang/Object;)V",
                        &[(&Obj::null()).into()],
                    )?;
                    *slot = None;
                    Ok(())
                }
                Event::Leave => {
                    s.leaving = s.page == Page::Main && s.export.is_none();
                    Ok(())
                }
                Event::Stop => {
                    if s.plan.pin {
                        s.locked = true;
                        crate::device::conceal(&e, &a, true)?;
                    }
                    s.reopen = s.leaving;
                    Ok(())
                }
                Event::Pause => {
                    crate::alerts::FOREGROUND.store(false, std::sync::atomic::Ordering::SeqCst);
                    s.foreground = false;
                    // Leaving mid-intro must not leave an input-blocking layer on return.
                    let intro = find(&e, &a, crate::launch::INTRO)?;
                    if !intro.is_null() {
                        dismiss(&e, &intro)?;
                    }
                    s.audience.pause(&e, &a)
                }
                Event::Resume => {
                    if s.locked && !s.prompting {
                        s.auth_cb = crate::device::prompt(&e, &a)?;
                        s.prompting = true;
                    }
                    s.leaving = false;
                    if std::mem::take(&mut s.reopen) && s.page == Page::Main {
                        s.updates.new_opening();
                    }
                    s.foreground = true;
                    crate::alerts::FOREGROUND.store(true, std::sync::atomic::Ordering::SeqCst);
                    if s.page == Page::Updates {
                        if s.updates.download.permission {
                            s.updates.download.install(&e, &a, true)?
                        }
                        s.draw(&e, &a, true, false)?;
                    }
                    if s.audience.pulse(&e, &a, true).is_err() {
                        e.clear()
                    }
                    s.start_updates(&e, &a);
                    s.today = today(&e)?;
                    if s.page == Page::Main
                        && !s.book.ledger.rules.is_empty()
                        && s.book
                            .ledger
                            .rules
                            .iter()
                            .any(|r| r.automatic() && r.next <= s.today)
                    {
                        s.capture(&e, &a)?;
                        let mut next = s.book.clone();
                        if next.catch_up(instant(&e)?) > 0 {
                            s.change(&e, &a, next)?;
                            s.draw(&e, &a, true, false)?;
                        }
                    }
                    crate::device::refresh(&e, &a, s);
                    if !s.id.is_empty() && !s.busy && s.page != Page::SignOut {
                        s.schedule(&e, &a, 850)?
                    }
                    Ok(())
                }
                Event::Intent(i) => s.notification(&e, &a, &i),
                Event::Permission(code) => {
                    if code == 73 {
                        crate::alerts::schedule(&e, &a)?;
                        if s.page == Page::Updates {
                            s.draw(&e, &a, true, false)?;
                        }
                    }
                    Ok(())
                }
                Event::Config => {
                    s.capture(&e, &a)?;
                    let page = s.page;
                    if page.is_dialog() && !find(&e, &a, SCROLL)?.is_null() {
                        s.page = s.underlay();
                        let result = s.draw(&e, &a, true, false);
                        s.page = page;
                        result?;
                    }
                    s.draw(&e, &a, true, false)
                }
                Event::Back => s.act(&e, &a, Action::Back),
                Event::Click(v) => {
                    let i = e.call(&v, "getId", "()I", &[])?.i()?;
                    if i == crate::launch::INTRO {
                        return dismiss(&e, &v);
                    }
                    let action = if s.page.is_dialog() {
                        if matches!(i, modal::OVERLAY | modal::CLOSE) {
                            // Empty space on the first launch never chooses a profile.
                            if i == modal::OVERLAY && s.page == Page::Welcome {
                                return Ok(());
                            }
                            return s.act(&e, &a, Action::Back);
                        }
                        s.dialog_actions.get((i - modal::ACTION_BASE) as usize)
                    } else {
                        if i == STATUS {
                            return s.act(&e, &a, Action::Open(Page::Backup));
                        }
                        s.actions.get((i - 1000) as usize)
                    };
                    if let Some(action) = action.cloned() {
                        sync_event = matches!(
                            action,
                            Action::Connect | Action::Sync | Action::Resolve(_) | Action::Copy(_)
                        );
                        match action {
                            Action::Plus(n) => {
                                s.act(&e, &a, action)?;
                                if e.frame(|| {
                                    Ui::new(&e, &a, &s.theme)?.quick_amount(
                                        &v,
                                        &find(&e, &a, AMOUNT)?,
                                        n,
                                    )
                                })
                                .is_err()
                                {
                                    e.clear();
                                }
                            }
                            Action::Export("pdf" | "xlsx") => {
                                if e.frame(|| Ui::new(&e, &a, &s.theme)?.export_tap(&v))
                                    .is_err()
                                {
                                    e.clear();
                                }
                                s.act(&e, &a, action)?;
                            }
                            Action::ClearAmount => {
                                s.act(&e, &a, action)?;
                                let ui = Ui::new(&e, &a, &s.theme)?;
                                ui.pop(&v)?;
                                let amount = find(
                                    &e,
                                    &a,
                                    match s.page {
                                        Page::Budget => EDIT,
                                        Page::Expense => crate::editor::PRICE,
                                        _ => AMOUNT,
                                    },
                                )?;
                                ui.tween(&amount, "alpha", &[0.38, 1.], 0, 210)?;
                            }
                            _ => s.act(&e, &a, action)?,
                        }
                    }
                    Ok(())
                }
                Event::Result(89, c, _) if s.prompting && s.auth_cb.is_none() => {
                    s.prompting = false;
                    if c == -1 {
                        s.locked = false;
                        crate::device::conceal(&e, &a, false)
                    } else {
                        e.v(&a, "finish", "()V", &[])
                    }
                }
                Event::Result(n, c, i) => s.result(&e, &a, n, c, &i),
                Event::Run => {
                    if s.audience.pulse(&e, &a, s.foreground).is_err() {
                        e.clear()
                    }
                    match s.audience.poll(&e, &a) {
                        Ok(true) if s.page == Page::Owner => s.draw(&e, &a, true, false)?,
                        Err(_) => e.clear(),
                        _ => (),
                    }
                    if s.report_finished(&e, &a).is_err() {
                        e.clear();
                    }
                    if s.poll_updates(&e, &a).is_err() {
                        e.clear();
                    }
                    s.tick(&e, &a)
                }
                Event::Complete(t) => {
                    if !e.call(&t, "isSuccessful", "()Z", &[])?.z()? {
                        return Err(
                            "Google authorization failed. Check your account and permissions."
                                .into(),
                        );
                    }
                    s.authorized(
                        &e,
                        &a,
                        &e.obj(&t, "getResult", "()Ljava/lang/Object;", &[])?,
                    )
                }
            }
        })
    }));
    let err = match r {
        Ok(Ok(())) => return,
        Ok(Err(err)) => err,
        Err(_) => "Android operation failed.".into(),
    };
    #[cfg(debug_assertions)]
    eprintln!("My Expenses: {err}");
    e.clear();
    let msg = if err.downcast_ref::<jni::errors::Error>().is_some() {
        "Android could not complete this action. Please try again.".to_owned()
    } else {
        err.to_string()
    };
    APP.with(|cell| {
        let mut slot = cell.borrow_mut();
        if let Some(s) = slot.as_mut() {
            if sync_event && s.busy && s.pending.is_none() && s.snapshot.is_none() {
                s.busy = false;
                let _ = s.status(
                    &e,
                    &a,
                    if s.id.is_empty() {
                        "Backup"
                    } else {
                        "Check sync"
                    },
                    &msg,
                );
                if s.foreground && !s.id.is_empty() && msg.starts_with("Service unavailable") {
                    let _ = s.schedule(&e, &a, 60_000);
                }
                if !s.manual {
                    return;
                }
            }
            let _ = e.toast(&a, &msg);
        } else {
            let _ = e.toast(
                &a,
                "Unable to open My Expenses. Stored records were left untouched.",
            );
            let _ = e.v(&a, "finish", "()V", &[]);
        }
    });
    e.clear()
}
macro_rules! entry {
    ($name:ident,$event:expr $(,$n:ident:$t:ty)*)=>{
        #[no_mangle]pub extern "system" fn $name<'l>(e:JNIEnv<'l>,a:Obj<'l>,$($n:$t),*){dispatch(e,a,$event)}
    }
}
entry!(Java_app_myexpenses_MainActivity_created, Event::Create { restored: !state.is_null() }, state:Obj<'l>);
entry!(Java_app_myexpenses_MainActivity_resumed, Event::Resume);
entry!(Java_app_myexpenses_MainActivity_paused, Event::Pause);
entry!(Java_app_myexpenses_MainActivity_leaving, Event::Leave);
entry!(Java_app_myexpenses_MainActivity_stopped, Event::Stop);
entry!(Java_app_myexpenses_MainActivity_destroyed, Event::Destroy);
entry!(Java_app_myexpenses_MainActivity_configured, Event::Config);
entry!(Java_app_myexpenses_MainActivity_onBackPressed, Event::Back);
entry!(Java_app_myexpenses_MainActivity_run, Event::Run);
entry!(Java_app_myexpenses_MainActivity_onNewIntent,Event::Intent(i),i:Obj<'l>);
entry!(Java_app_myexpenses_MainActivity_onClick,Event::Click(v),v:Obj<'l>);
entry!(Java_app_myexpenses_MainActivity_onComplete,Event::Complete(t),t:Obj<'l>);
entry!(Java_app_myexpenses_MainActivity_onRequestPermissionsResult,Event::Permission(n),n:i32,_permissions:Obj<'l>,_grants:Obj<'l>);
entry!(Java_app_myexpenses_MainActivity_onActivityResult,Event::Result(n,c,i),n:i32,c:i32,i:Obj<'l>);

#[no_mangle]
pub extern "system" fn Java_app_myexpenses_MainActivity_onTouch<'l>(
    env: JNIEnv<'l>,
    a: Obj<'l>,
    v: Obj<'l>,
    ev: Obj<'l>,
) -> jni::sys::jboolean {
    let e = Env::new(env);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        APP.with(|cell| -> Result {
            let mut slot = cell.try_borrow_mut()?;
            let app = slot.as_mut().ok_or("Activity closed")?;
            if !e.same(&a, app.activity.as_obj()) {
                return Err("Inactive activity".into());
            }
            if e.call(&v, "getId", "()I", &[])?.i()? == crate::chart::GRAPH {
                return app.plot.as_mut().ok_or("Chart closed")?.touch(
                    &e,
                    &a,
                    &v,
                    &ev,
                    &mut app.point,
                );
            }
            if app.page != Page::Color {
                return Err("Inactive picker".into());
            }
            app.picker_color.touch(&e, &a, &v, &ev, &mut app.edit)
        })
    }));
    if matches!(r, Ok(Ok(()))) {
        1
    } else {
        e.clear();
        0
    }
}

pub(crate) fn authenticated(e: &Env, cb: &Obj, ok: bool) {
    APP.with(|cell| {
        let Ok(mut slot) = cell.try_borrow_mut() else {
            return;
        };
        let Some(s) = slot.as_mut() else { return };
        if !s.auth_cb.as_ref().is_some_and(|c| e.same(c.as_obj(), cb)) {
            return;
        }
        s.auth_cb = None;
        s.prompting = false;
        let a = s.activity.as_obj();
        if ok && s.foreground {
            s.locked = false;
            let _ = crate::device::conceal(e, a, false);
        } else {
            let _ = e.v(a, "finish", "()V", &[]);
        }
    });
}
