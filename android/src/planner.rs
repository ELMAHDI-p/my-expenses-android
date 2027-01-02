//! Native Plan tab and transaction options.
use crate::{
    app::{Action, App, Page},
    art,
    finance::*,
    i18n::{date, tr},
    model::*,
    platform::{Env, Obj},
    view::*,
    Result,
};
use chrono::Datelike;
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Panel {
    #[default]
    Home,
    Wallets,
    Income,
    Transfer,
    Limits,
    Savings,
    Bills,
    Debts,
    Insights,
    Calendar,
    Trash,
    Details,
    Reports,
    Settings,
    Smart,
    Import,
    Versions,
}
use Panel::*;
#[derive(Debug, Clone)]
pub enum Op {
    Go(Panel),
    PickWallet(usize),
    Switch(usize, usize),
    Save,
    Pay(usize),
    Stop(usize),
    Revive(usize),
    Erase(usize),
    RemoveFlow(usize),
    Rollover,
    Goal(usize, bool),
    DeleteGoal(usize),
    Chart(u32),
    Shift(i32),
    More,
    Ask,
    Dynamic,
    Encrypted(bool),
    Scan,
    Voice,
    Attach,
    Receipt(String),
    Share,
    Csv(bool),
    Read,
    Exclude(usize),
    ConfirmImport,
    Lock,
    Private,
    Backup(usize),
    ConfirmBackup,
    Notify,
}
#[derive(Default)]
pub struct State {
    pub panel: Panel,
    // Keep the original screen mounted until an edit changes what it shows.
    pub refresh: bool,
    pub wallet: usize,
    pub meta: crate::finance::Details,
    pub fields: [String; 8],
    pub choice: [usize; 5],
    pub confirm: Option<usize>,
    pub limit: usize,
    pub pending: Vec<Entry>,
    pub attached: String,
    pub dynamic: bool,
    pub pin: bool,
    pub private: bool,
    pub reminders: bool,
}
const ID: i32 = 301;
const GOALS: [&str; 5] = ["Savings goal", "Emergency fund", "Ramadan", "Eid", "Daret"];
const RULES: [Repeat; 6] = [
    Repeat::Expense,
    Repeat::Salary,
    Repeat::Subscription,
    Repeat::Bill,
    Repeat::Trial,
    Repeat::Instalment,
];
const DEBTS: [Kind; 4] = [Kind::Borrow, Kind::Lend, Kind::Repay, Kind::Collect];
pub(crate) fn title(p: Panel) -> &'static str {
    tr(match p {
        Home => "Plan",
        Wallets => "Wallets",
        Income => "Income",
        Transfer => "Transfer",
        Limits => "Envelopes",
        Savings => "Goals",
        Debts => "Debts",
        Bills => "Bills & repeats",
        Insights => "Insights",
        Calendar => "Cash calendar",
        Trash => "Recycle bin",
        Details => "Expense details",
        Reports => "Reports",
        Settings => "Privacy & tools",
        Smart => "Smart entry",
        Import => "Review import",
        Versions => "Backup history",
    })
}
fn flow(k: Kind) -> &'static str {
    tr(match k {
        Kind::Borrow => "Borrowed",
        Kind::Lend => "Lent",
        Kind::Repay => "Repaid",
        Kind::Collect => "Collected",
        Kind::Income => "Income",
        Kind::Transfer => "Transfer",
    })
}
fn rule(k: Repeat) -> &'static str {
    tr(match k {
        Repeat::Expense => "Expense",
        Repeat::Salary => "Salary",
        Repeat::Subscription => "Subscription",
        Repeat::Bill => "Bill",
        Repeat::Trial => "Free trial",
        Repeat::Instalment => "Instalments",
    })
}
fn name(s: &str) -> Result<String> {
    let t = s.trim();
    if t.is_empty() || t.chars().count() > 100 {
        return Err("Enter a name.".into());
    }
    Ok(t.to_string())
}
pub fn parse_day(s: &str, default: Day) -> Result<Day> {
    if s.trim().is_empty() {
        return Ok(default);
    }
    normalize_number(s)
        .parse::<Day>()
        .ok()
        .filter(|d| (100..=9999).contains(&d.year()))
        .ok_or_else(|| "Use YYYY-MM-DD.".into())
}
impl State {
    pub fn capture(&mut self, e: &Env, a: &Obj) -> Result {
        for (idx, v) in self.fields.iter_mut().enumerate() {
            if !find(e, a, ID + idx as i32)?.is_null() {
                *v = input(e, a, ID + idx as i32)?
            }
        }
        Ok(())
    }
}
impl App {
    pub fn go(&mut self, p: Panel) {
        if p == Home || self.page != Page::Planner {
            self.plan.refresh = false;
        }
        self.page = if p == Home { Page::Main } else { Page::Planner };
        self.plan.panel = p;
        if p != Import {
            self.plan.pending.clear()
        }
        self.plan.fields = Default::default();
        self.plan.choice = [0; 5];
        self.plan.confirm = None;
        self.plan.limit = 25;
        self.plan.choice[2] = self.plan.wallet;
        self.plan.choice[3] = if self.plan.wallet == 0 && !self.book.ledger.wallets.is_empty() {
            1
        } else {
            0
        };
        self.plan.choice[1] = self
            .book
            .cats
            .iter()
            .position(|c| c.id == self.selected)
            .unwrap_or_default();
        match p {
            Details => {
                self.plan.fields[0] = self.plan.meta.sub.clone();
                self.plan.fields[1] = self.plan.meta.tags.clone();
            }
            Bills | Debts | Income | Transfer => self.plan.fields[2] = self.today.to_string(),
            Smart => self.plan.fields[0] = self.note.clone(),
            Reports => {
                self.plan.fields[0] = month(self.period).to_string();
                self.plan.fields[1] = self.period.with_day(days(self.period)).unwrap().to_string();
            }
            _ => (),
        }
    }
    pub fn plan_action(&mut self, e: &Env, a: &Obj, op: Op) -> Result {
        let st = &mut self.plan;
        let vals = &st.fields;
        let [mode, cat, w, dst, cycle] = st.choice;
        let id = |n: usize| {
            self.book
                .cats
                .get(n)
                .map(|c| c.id.clone())
                .ok_or("Choose a category.")
        };
        let screen = st.panel;
        match op {
            Op::Go(p) => {
                self.go(p);
                return Ok(());
            }
            Op::PickWallet(i) => {
                st.wallet = i;
                self.tab = 0;
                self.go(Home);
                return Ok(());
            }
            Op::Switch(i, j) => {
                st.choice[i] = j;
                st.confirm = None;
                return Ok(());
            }
            Op::Shift(n) => {
                self.period = shift(self.period, n);
                return Ok(());
            }
            Op::More => {
                st.limit += 25;
                return Ok(());
            }
            Op::Save if screen == Details => {
                if !vals[2].trim().is_empty()
                    || !vals[3].trim().is_empty()
                    || !vals[4].trim().is_empty()
                {
                    let unit = vals[2].trim().to_uppercase();
                    if crate::currency::name(&unit).is_none() {
                        return Err("Choose a currency.".into());
                    }
                    let value = amount(&vals[3])?;
                    let rate = normalize_number(&vals[4]).parse::<f64>().unwrap_or(0.);
                    if !rate.is_finite()
                        || rate <= 0.
                        || value <= 0.
                        || value * rate > 90_071_992_547_409.9
                        || cents(value * rate) < 1
                    {
                        return Err("Check the exchange rate.".into());
                    }
                    self.amount = format_amount(cents(value * rate));
                    st.meta.source = format!("{} {unit} × {rate}", format_amount(cents(value)));
                }
                st.meta.sub = vals[0].trim().into();
                st.meta.tags = vals[1].trim().into();
                st.wallet = w;
                self.tab = 0;
                self.go(Home);
                return Ok(());
            }
            Op::Save if screen == Smart => {
                let raw = name(&vals[0])?;
                let (val, note, when) = crate::tools::spoken(&raw, self.today)?;
                self.amount = format_amount(val);
                self.selected = self.book.guess(&raw);
                self.note = note;
                self.day = when;
                self.tab = 0;
                self.go(Home);
                return Ok(());
            }
            Op::Exclude(index) => {
                st.pending.remove(index);
                return Ok(());
            }
            Op::Ask => {
                st.choice[0] = 0;
                let (from, to, term) = crate::tools::question(&self.book, &vals[5], self.today)?;
                st.fields[0] = from.to_string();
                st.fields[1] = to.to_string();
                st.fields[2] = term;
                st.fields[3].clear();
                st.fields[4].clear();
                st.confirm = Some(0);
                return Ok(());
            }
            Op::Dynamic
            | Op::Scan
            | Op::Encrypted(_)
            | Op::Voice
            | Op::Attach
            | Op::Receipt(_)
            | Op::Share
            | Op::Csv(_)
            | Op::Read
            | Op::Lock
            | Op::Private
            | Op::Backup(_)
            | Op::Notify => return self.external(e, a, op),
            _ => (),
        }
        let mut b = self.book.clone();
        let l = &mut b.ledger;
        let day = || parse_day(&vals[2], self.today);
        let val = || minor(&vals[1]);
        match op {
            Op::Save => match screen {
                Wallets => {
                    let opening = if vals[1].trim().is_empty() {
                        0
                    } else {
                        cents(amount(&vals[1])?) as i64
                    };
                    if mode == 1 {
                        l.cash_opening = opening
                    } else {
                        let label = name(&vals[0])?;
                        if (0..=l.wallets.len())
                            .any(|i| l.name(i).to_lowercase() == label.to_lowercase())
                        {
                            return Err("Name already in use.".into());
                        }
                        l.wallets.push(Wallet {
                            name: label,
                            opening,
                        });
                    }
                }
                Income | Transfer | Debts => {
                    let kind = match screen {
                        Income => Kind::Income,
                        Transfer => Kind::Transfer,
                        _ => DEBTS[mode],
                    };
                    let name = if screen == Transfer {
                        vals[0].trim().into()
                    } else {
                        name(&vals[0])?
                    };
                    let v = val()?;
                    if kind == Kind::Transfer && dst == w {
                        return Err("Select two different wallets.".into());
                    }
                    if matches!(kind, Kind::Collect | Kind::Repay)
                        && l.debt(&name, kind == Kind::Repay) < v as Money
                    {
                        return Err("Payment exceeds the outstanding debt.".into());
                    }
                    l.flows.push(Flow {
                        kind,
                        name,
                        date: day()?,
                        wallet: w,
                        dest: if kind == Kind::Transfer { dst } else { 0 },
                        amount: v,
                    });
                }
                Savings => {
                    let target = val()?;
                    let saved = if vals[3].trim().is_empty() {
                        0
                    } else {
                        minor(&vals[3])?
                    };
                    let due = if !vals[2].trim().is_empty() {
                        Some(day()?)
                    } else {
                        None
                    };
                    let label = if mode != 0 && vals[0].trim().is_empty() {
                        tr(GOALS[mode]).to_string()
                    } else {
                        name(&vals[0])?
                    };
                    l.goals.push(Goal {
                        name: label,
                        target,
                        saved,
                        kind: mode,
                        people: vals[4].trim().into(),
                        due,
                    });
                }
                Limits => {
                    let key = id(cat)?;
                    let v = cents(amount(&vals[1])?) as i64;
                    if v == 0 {
                        l.caps.remove(&key);
                    } else {
                        l.caps.insert(key, v);
                    }
                }
                Bills => {
                    let next = day()?;
                    let kind = RULES[mode];
                    let left = match kind {
                        Repeat::Trial => Some(1),
                        Repeat::Instalment => Some(
                            vals[3]
                                .trim()
                                .parse::<u32>()
                                .ok()
                                .filter(|i| (1..=1200).contains(i))
                                .ok_or("Enter the number of payments.")?,
                        ),
                        _ => None,
                    };
                    l.rules.push(Rule {
                        name: name(&vals[0])?,
                        amount: val()?,
                        kind,
                        weekly: cycle == 1,
                        anchor: next.day(),
                        next,
                        wallet: w,
                        cat: id(cat)?,
                        left,
                    });
                    b.catch_up(crate::app::instant(e)?);
                }
                _ => return Ok(()),
            },
            Op::Chart(i) => l.hidden ^= i,
            Op::Rollover => l.rollover = !l.rollover,
            Op::Pay(i) => b.record_rule(i, crate::app::instant(e)?, Some(self.today)),
            Op::Goal(i, add) => {
                let amount = minor(&vals[5])?;
                if !add && amount > l.goals[i].saved {
                    return Err("Amount exceeds savings.".into());
                }
                l.goals[i].saved += if add { amount } else { -amount };
            }
            Op::Revive(i) => {
                let item = l.bin.remove(i);
                b.entries.push(item);
                self.undo = None;
            }
            Op::Stop(i) | Op::DeleteGoal(i) | Op::Erase(i) | Op::RemoveFlow(i) => {
                if st.confirm != Some(i) {
                    st.confirm = Some(i);
                    return Ok(());
                }
                match op {
                    Op::Stop(_) => {
                        l.rules.remove(i);
                    }
                    Op::DeleteGoal(_) => {
                        l.goals.remove(i);
                    }
                    Op::Erase(_) => {
                        l.bin.remove(i);
                        self.undo = None;
                    }
                    _ => {
                        let f = l.flows.remove(i);
                        if l.debt(&f.name, true) < 0 || l.debt(&f.name, false) < 0 {
                            return Err("Remove repayments first.".into());
                        }
                    }
                }
            }
            Op::ConfirmImport => {
                if st
                    .pending
                    .iter()
                    .any(|x| !b.cats.iter().any(|c| c.id == x.cat))
                {
                    return Err("Choose a category.".into());
                }
                b.entries.extend(st.pending.clone());
            }
            Op::ConfirmBackup => return self.external(e, a, op),
            _ => return Ok(()),
        }
        self.change(e, a, b)?;
        if matches!(op, Op::ConfirmImport) {
            self.plan.pending.clear();
            self.go(Reports)
        } else if matches!(op, Op::Save | Op::Goal(..)) {
            self.go(screen)
        } else {
            self.plan.confirm = None;
        }
        e.toast(a, "Saved")
    }
}

impl Ui<'_, '_> {
    fn plan_btn(&self, p: &Obj, t: &str, op: Op, width: i32, primary: bool) -> Result {
        self.btn(p, tr(t), Action::Plan(op), width, primary)?;
        Ok(())
    }
    fn line(&self, p: &Obj, n: &str, v: &str, color: u32) -> Result {
        let r = self.row(p)?;
        self.label(&r, n, 14, self.dim, false, FLEX)?;
        self.label(&r, v, 15, color, true, WRAP)?;
        Ok(())
    }
    fn form(&self, p: &Obj, s: &State, k: usize, t: &str, numeric: bool) -> Result {
        self.label(p, tr(t), 13, self.dim, false, FILL)?;
        self.field(
            p,
            ID + k as i32,
            if numeric { "0.00" } else { tr(t) },
            &s.fields[k],
            numeric,
            FILL,
        )
    }
    fn opts(&self, p: &Obj, s: &State, n: usize, choices: &[&str]) -> Result {
        for (i, pair) in choices.chunks(2).enumerate() {
            let r = self.row(p)?;
            for (j, t) in pair.iter().enumerate() {
                let idx = i * 2 + j;
                self.btn(
                    &r,
                    t,
                    Action::Plan(Op::Switch(n, idx)),
                    FLEX,
                    s.choice[n] == idx,
                )?;
            }
        }
        Ok(())
    }
    fn wallets(&self, p: &Obj, s: &App, n: usize) -> Result {
        self.info(p, tr(if n == 3 { "To wallet" } else { "Wallet" }))?;
        let l = &s.book.ledger;
        self.opts(
            p,
            &s.plan,
            n,
            &(0..=l.wallets.len()).map(|i| l.name(i)).collect::<Vec<_>>(),
        )
    }
    fn del(&self, p: &Obj, s: &State, i: usize, op: Op) -> Result {
        let t = if s.confirm == Some(i) {
            "Confirm removal"
        } else if matches!(op, Op::Stop(_)) {
            "Stop repeating"
        } else {
            "Remove"
        };
        self.button(p, tr(t), Action::Plan(op), FILL, self.soft, self.red, 13)?;
        Ok(())
    }
    pub fn plan_preview(&self, p: &Obj, s: &App) -> Result {
        let b = &s.book;
        let st = &s.plan;
        let r = self.row(p)?;
        let wallet = b.ledger.name(st.wallet);
        let details = if st.meta.tags.is_empty() && st.meta.sub.is_empty() && st.attached.is_empty()
        {
            tr("Details")
        } else {
            tr("Details ✓")
        };
        self.plan_btn(
            &r,
            &format!("{wallet}  ·  {details}  ›"),
            Op::Go(Details),
            FLEX,
            false,
        )?;
        self.plan_btn(&r, "Smart entry", Op::Go(Smart), FLEX, false)?;
        if let Some(&max) = b.ledger.caps.get(&s.selected) {
            let spent = b.cap_used(s.day, &s.selected);
            self.line(
                p,
                tr("Envelope left"),
                &b.money(max as Money - spent),
                if spent * 5 >= max as Money * 4 {
                    self.red
                } else {
                    self.accent
                },
            )?;
        }
        Ok(())
    }
    pub fn dashboard_summary(&self, p: &Obj, s: &App) -> Result {
        let b = &s.book;
        let m = s.period;
        let l = &b.ledger;
        let spent = total(b.in_month(m));
        let income = l.income(m);
        if l.hidden & 1 == 0 {
            self.line(p, tr("Income"), &b.money(income), self.accent)?;
            self.line(
                p,
                tr("Net cash flow"),
                &b.money(income - spent),
                if income < spent { self.red } else { self.ink },
            )?;
        }
        if l.hidden & 2 == 0 {
            self.line(
                p,
                tr("Last month"),
                &b.money(total(b.in_month(shift(m, -1)))),
                self.dim,
            )?;
        }
        if l.hidden & 4 == 0 && m == month(s.today) {
            self.line(
                p,
                tr("Projected spending"),
                &b.money(spent * days(m) as Money / s.today.day() as Money),
                self.accent,
            )?;
        }
        if spent > 0 && spent * 5 >= b.budget_for(m) * 4 {
            self.label(
                p,
                tr("Budget alert · 80% or more used"),
                13,
                self.red,
                true,
                FILL,
            )?;
        }
        Ok(())
    }
    pub fn planner(&self, p: &Obj, s: &App) -> Result {
        let b = &s.book;
        let l = &b.ledger;
        let st = &s.plan;
        let m = month(s.today);
        let spent = total(b.in_month(m));
        let income = l.income(m);
        // Configuration changes render the home tab underneath an open panel.
        let section = if s.page == Page::Planner {
            st.panel
        } else {
            Home
        };
        let mode = st.choice[0];
        let balances = b.balances();
        let balance: Money = balances.iter().sum();
        let blue = self.accent;
        let green = if self.dark { 0x65dfc4 } else { 0x027668 };
        let c = if section == Home {
            self.card(p, HERO)?
        } else {
            self.col(p, FILL)?
        };
        let field = |k, t, n| self.form(&c, st, k, t, n);
        let ok = |t| self.plan_btn(&c, t, Op::Save, FILL, true);
        let menu = |p: &Obj, label: &str, op: Op| self.plan_btn(p, label, op, FILL, false);
        match section {
            Home => {
                let entering = self.motion.entry();
                if entering {
                    self.reveal(&c, 0)?;
                }
                let heading = self.row(&c)?;
                self.label(&heading, tr("Wallet balance"), 14, 0xe3dfff, false, FLEX)?;
                self.help_button(&heading, &crate::guide_topics::PLAN, true)?;
                self.label(&c, &b.money(balance), 29, WHITE, true, FILL)?;
                let r = self.row(&c)?;
                for (label, v) in [("Income", income), ("Expenses", spent)] {
                    let col = self.col(&r, FLEX)?;
                    self.label(&col, tr(label), 13, 0xe3dfff, false, FILL)?;
                    self.label(&col, &b.money(v), 17, WHITE, true, FILL)?;
                }
                let bar = self.row(&c)?;
                for screen in [Income, Transfer] {
                    let action = self.button(
                        &bar,
                        if screen == Income {
                            tr("Add income")
                        } else {
                            title(screen)
                        },
                        Action::Plan(Op::Go(screen)),
                        FLEX,
                        0x39278d,
                        WHITE,
                        14,
                    )?;
                    self.icon(
                        &action,
                        if screen == Income {
                            art::INCOME
                        } else {
                            art::TRANSFER
                        },
                        WHITE,
                        18,
                        self.width < 365,
                    )?;
                    self.pad(&action, 12, 8)?;
                    if entering {
                        self.rise(&action, 8, if screen == Income { 60 } else { 100 }, 250)?;
                    }
                }
                let card = self.card(p, self.card)?;
                if entering {
                    self.reveal(&card, 35)?;
                }
                let headroom = b.budget_for(m) - spent;
                let due = b.due_total(m);
                self.line(
                    &card,
                    tr("Safe to spend"),
                    &b.money((headroom.min(balance - l.reserved()) - due).max(0)),
                    green,
                )?;
                self.info(&card, tr("Estimate after reserves and bills this month."))?;
                self.meter(
                    &card,
                    spent,
                    b.budget_for(m),
                    if spent * 5 >= b.budget_for(m) * 4 {
                        self.red
                    } else {
                        blue
                    },
                    self.soft,
                )?;
                self.line(&card, tr("Net worth"), &b.money(b.net()), self.ink)?;
                for r in l
                    .rules
                    .iter()
                    .filter(|r| r.next <= s.today + chrono::Duration::days(3))
                    .take(4)
                {
                    self.line(&card, &r.name, &date(r.next, "%d %b"), self.red)?;
                }
                let mut delay = 65;
                for (group, links) in [
                    (
                        "Money",
                        [
                            (Wallets, art::WALLET),
                            (Limits, art::GAUGE),
                            (Savings, art::TARGET),
                            (Debts, art::DEBTS),
                        ],
                    ),
                    (
                        "Planning",
                        [
                            (Bills, art::BILLS),
                            (Calendar, art::CAL),
                            (Insights, art::INSIGHTS),
                            (Reports, art::REPORTS),
                        ],
                    ),
                    (
                        "Manage",
                        [
                            (Smart, art::SMART),
                            (Trash, art::BIN),
                            (Versions, art::CLOCK),
                            (Settings, art::SETTINGS),
                        ],
                    ),
                ] {
                    let card = self.card(p, self.card)?;
                    self.title(&card, tr(group))?;
                    for pair in links.chunks(2) {
                        let r = self.row(&card)?;
                        if entering {
                            self.tween(&r, "alpha", &[0., 1.], delay, 220)?;
                            self.rise(&r, 10, delay, 270)?;
                            delay += 25;
                        }
                        for &(page, path) in pair {
                            let btn = self.button(
                                &r,
                                title(page),
                                Action::Plan(Op::Go(page)),
                                FLEX,
                                self.soft,
                                blue,
                                14,
                            )?;
                            self.icon(&btn, path, blue, 20, true)?;
                        }
                    }
                }
            }
            Wallets => {
                self.info(&c, tr("Choose a wallet for quick entry."))?;
                for (i, v) in balances.iter().enumerate() {
                    self.btn(
                        &c,
                        &format!("{}   ·   {}", l.name(i), b.money(*v)),
                        Action::Plan(Op::PickWallet(i)),
                        FILL,
                        i == st.wallet,
                    )?;
                }
                self.opts(&c, st, 0, &[tr("New wallet"), tr("Cash")])?;
                if mode == 0 {
                    field(0, "Name", false)?
                } else {
                    self.line(
                        &c,
                        tr("Opening balance"),
                        &b.money(l.cash_opening as Money),
                        blue,
                    )?
                }
                field(1, "Opening balance", true)?;
                ok("Save")?;
            }
            Income | Transfer | Debts => {
                if section == Debts {
                    self.opts(&c, st, 0, &DEBTS.map(flow))?;
                }
                field(
                    0,
                    match section {
                        Transfer => "Note (optional)",
                        Debts => "Person",
                        _ => "Source",
                    },
                    false,
                )?;
                field(1, "Amount", true)?;
                field(2, "Date · YYYY-MM-DD", false)?;
                self.wallets(&c, s, 2)?;
                if section == Transfer {
                    self.wallets(&c, s, 3)?;
                }
                ok("Save")?;
                if section == Debts {
                    let mut seen = std::collections::HashSet::new();
                    for f in l
                        .flows
                        .iter()
                        .filter(|f| !matches!(f.kind, Kind::Income | Kind::Transfer))
                    {
                        if seen.insert(f.name.to_lowercase()) {
                            for (label, v) in [
                                ("I owe", l.debt(&f.name, true)),
                                ("Owed to me", l.debt(&f.name, false)),
                            ] {
                                if v != 0 {
                                    self.line(
                                        &c,
                                        &format!("{} · {}", f.name, tr(label)),
                                        &b.money(v),
                                        blue,
                                    )?
                                }
                            }
                        }
                    }
                }
                let filter = |f: &Flow| match section {
                    Transfer => f.kind == Kind::Transfer,
                    Income => f.kind == Kind::Income,
                    _ => !matches!(f.kind, Kind::Transfer | Kind::Income),
                };
                for (i, f) in l
                    .flows
                    .iter()
                    .enumerate()
                    .rev()
                    .filter(|(_, f)| filter(f))
                    .take(st.limit)
                {
                    self.e.frame(|| {
                        let r = self.card(p, self.card)?;
                        self.line(
                            &r,
                            &format!("{}  {}", flow(f.kind), f.name),
                            &b.money(f.amount as Money),
                            blue,
                        )?;
                        let path = if f.kind == Kind::Transfer {
                            format!("{} → {}", l.name(f.wallet), l.name(f.dest))
                        } else {
                            l.name(f.wallet).to_string()
                        };
                        self.info(&r, &format!("{}  ·  {path}", date(f.date, "%d %b %Y")))?;
                        self.del(&r, st, i, Op::RemoveFlow(i))
                    })?;
                }
                if l.flows.iter().filter(|f| filter(f)).count() > st.limit {
                    menu(p, "Show more", Op::More)?
                }
            }
            Limits => {
                let limit = b.budget_for(m);
                self.line(
                    &c,
                    tr("Unallocated"),
                    &b.money(limit - l.caps.values().map(|v| *v as Money).sum::<Money>()),
                    blue,
                )?;
                menu(
                    &c,
                    if l.rollover {
                        "Rollover ✓"
                    } else {
                        "Rollover"
                    },
                    Op::Rollover,
                )?;
                self.info(
                    &c,
                    tr("Carry unused base budget from the previous active month only."),
                )?;
                for (id, v) in &l.caps {
                    let used = b.cap_used(m, id);
                    let max = *v as Money;
                    let color = if used * 5 >= max * 4 { self.red } else { blue };
                    self.line(
                        &c,
                        b.category(id).display(),
                        &format!("{} / {}", b.money(used), b.money(max)),
                        color,
                    )?;
                    self.meter(&c, used, max, color, self.soft)?;
                }
                field(1, "Monthly limit · 0 removes it", true)?;
                self.opts(
                    &c,
                    st,
                    1,
                    &b.cats.iter().map(Category::display).collect::<Vec<_>>(),
                )?;
                ok("Save")?;
            }
            Savings => {
                self.line(&c, tr("Reserved"), &b.money(l.reserved()), green)?;
                self.info(
                    &c,
                    tr("Reserves reduce safe spending without moving money."),
                )?;
                if !l.goals.is_empty() {
                    field(5, "Contribution or withdrawal", true)?;
                }
                for (i, g) in l.goals.iter().enumerate() {
                    self.e.frame(|| {
                        let card = self.card(&c, self.bg)?;
                        self.title(&card, &g.name)?;
                        self.line(
                            &card,
                            tr(GOALS[g.kind]),
                            &format!(
                                "{} / {}",
                                b.money(g.saved as Money),
                                b.money(g.target as Money)
                            ),
                            blue,
                        )?;
                        self.meter(&card, g.saved as Money, g.target as Money, green, self.soft)?;
                        if let Some(d) = g.due {
                            self.info(&card, &date(d, "%d %b %Y"))?;
                        }
                        if !g.people.is_empty() {
                            self.info(&card, &g.people)?
                        }
                        let row = self.row(&card)?;
                        self.plan_btn(&row, "Deposit", Op::Goal(i, true), FLEX, true)?;
                        self.plan_btn(&row, "Withdraw", Op::Goal(i, false), FLEX, false)?;
                        self.del(&card, st, i, Op::DeleteGoal(i))
                    })?;
                }
                self.title(&c, tr("New goal"))?;
                self.opts(&c, st, 0, &GOALS.map(tr))?;
                field(0, "Name", false)?;
                field(1, "Target", true)?;
                field(3, "Already saved", true)?;
                field(
                    2,
                    if mode == 4 {
                        "Payout · YYYY-MM-DD"
                    } else {
                        "Target date · YYYY-MM-DD"
                    },
                    false,
                )?;
                if mode == 4 {
                    field(4, "Participants", false)?
                }
                ok("Save")?;
            }
            Bills => {
                self.info(&c,tr("Recurring expenses, salaries, subscriptions and instalments post automatically on opening. Confirm bills and trials manually."))?;
                self.opts(&c, st, 0, &RULES.map(rule))?;
                field(0, "Name", false)?;
                field(1, "Amount", true)?;
                field(2, "First date · YYYY-MM-DD", false)?;
                if mode == 5 {
                    field(3, "Number of payments", true)?;
                }
                if mode != 4 {
                    self.opts(&c, st, 4, &[tr("Monthly"), tr("Weekly")])?;
                }
                self.wallets(&c, s, 2)?;
                if mode != 1 {
                    self.opts(
                        &c,
                        st,
                        1,
                        &b.cats.iter().map(Category::display).collect::<Vec<_>>(),
                    )?;
                }
                ok("Save")?;
                let annual: Money = l
                    .rules
                    .iter()
                    .filter(|r| r.kind == Repeat::Subscription)
                    .map(|r| r.amount as Money * if r.weekly { 52 } else { 12 })
                    .sum();
                let card = self.card(p, self.card)?;
                self.line(&card, tr("Annual subscriptions"), &b.money(annual), blue)?;
                for (i, r) in l.rules.iter().enumerate() {
                    self.e.frame(|| {
                        let item = self.card(p, self.card)?;
                        self.line(&item, &r.name, &b.money(r.amount as Money), blue)?;
                        self.info(
                            &item,
                            &format!(
                                "{} · {} · {}",
                                rule(r.kind),
                                l.name(r.wallet),
                                date(r.next, "%d %b %Y")
                            ),
                        )?;
                        if let Some(n) = r.left {
                            self.line(&item, tr("Payments left"), &n.to_string(), self.ink)?
                        }
                        if !r.automatic() {
                            menu(&item, "Mark paid", Op::Pay(i))?;
                        }
                        self.del(&item, st, i, Op::Stop(i))
                    })?;
                }
            }
            Trash => {
                if l.bin.is_empty() {
                    self.info(&c, tr("No deleted expenses."))?;
                }
                for (i, x) in l.bin.iter().enumerate().rev().take(st.limit) {
                    self.e.frame(|| {
                        let item = self.card(p, self.card)?;
                        self.line(
                            &item,
                            b.category(&x.cat).display(),
                            &b.money(x.value()),
                            blue,
                        )?;
                        self.info(&item, &format!("{}  {}", x.date, x.note()))?;
                        menu(&item, "Restore expense", Op::Revive(i))?;
                        self.del(&item, st, i, Op::Erase(i))
                    })?;
                }
                if l.bin.len() > st.limit {
                    menu(p, "Show more", Op::More)?
                }
            }

            Insights | Calendar => {
                let d = month(s.period);
                let r = self.row(&c)?;
                self.plan_btn(&r, "‹", Op::Shift(-1), 44, false)?;
                self.label(&r, &date(d, "%B %Y"), 17, self.ink, true, FLEX)?;
                self.plan_btn(&r, "›", Op::Shift(1), 44, false)?;
                let used = total(b.in_month(d));
                self.line(&c, tr("Income"), &b.money(l.income(d)), green)?;
                self.line(&c, tr("Expenses"), &b.money(used), blue)?;
                if section == Calendar {
                    let daily = b.trend(d, 1);
                    let peak = daily.iter().max().copied().unwrap_or(1).max(1);
                    let start = d.weekday().num_days_from_monday();
                    let n = days(d);
                    let r = self.row(&c)?;
                    for letter in crate::i18n::initials() {
                        let v = self.label(&r, letter, 12, self.dim, true, FLEX)?;
                        self.int(&v, "setGravity", 17)?;
                    }
                    for wk in 0..(start + n).div_ceil(7) {
                        let r = self.row(&c)?;
                        for i in 0..7 {
                            let num = wk * 7 + i + 1;
                            if num <= start || num > start + n {
                                self.label(&r, "", 12, self.dim, false, FLEX)?;
                                continue;
                            }
                            let day = d.with_day(num - start).unwrap();
                            let v = daily[day.day0() as usize];
                            let intense = v * 2 >= peak;
                            self.button(
                                &r,
                                &day.day().to_string(),
                                Action::Plan(Op::Switch(0, day.day() as usize)),
                                FLEX,
                                if mode == day.day() as usize {
                                    0x087e70
                                } else if intense {
                                    PURPLE
                                } else if v > 0 {
                                    self.soft
                                } else {
                                    self.bg
                                },
                                if intense || mode == day.day() as usize {
                                    WHITE
                                } else {
                                    self.ink
                                },
                                12,
                            )?;
                        }
                    }
                    let key = mode.clamp(1, n as usize);
                    self.info(&c, tr("Darker days have higher spending. Tap a day."))?;
                    if mode > 0 {
                        self.line(
                            &c,
                            &date(d.with_day(key as u32).unwrap(), "%d %b"),
                            &b.money(daily[key - 1]),
                            blue,
                        )?;
                        for x in b
                            .in_month(d)
                            .filter(|x| x.date.day() as usize == key)
                            .take(25)
                        {
                            self.line(
                                &c,
                                b.category(&x.cat).display(),
                                &b.money(x.value()),
                                self.ink,
                            )?;
                        }
                    }
                    self.title(&c, tr("Upcoming"))?;
                    let mut dates = vec![];
                    for mut r in l.rules.iter().cloned() {
                        for _ in 0..600 {
                            if month(r.next) > d {
                                break;
                            }
                            if month(r.next) == d {
                                dates.push((r.next, r.name.clone(), r.amount, r.kind))
                            }
                            if !r.advance() {
                                break;
                            }
                        }
                    }
                    dates.sort_by_key(|r| r.0);
                    for (t, label, v, k) in dates {
                        self.line(
                            &c,
                            &format!("{} · {label}", date(t, "%d %b")),
                            &b.money(v as Money),
                            if k == Repeat::Salary { green } else { blue },
                        )?;
                    }
                    for f in l
                        .flows
                        .iter()
                        .filter(|f| month(f.date) == d && f.kind == Kind::Income)
                    {
                        self.line(
                            &c,
                            &format!("{} · {}", date(f.date, "%d %b"), f.name),
                            &b.money(f.amount as Money),
                            green,
                        )?;
                    }
                } else {
                    let prev = total(b.in_month(shift(d, -1)));
                    self.line(
                        &c,
                        tr("Change vs last month"),
                        &b.money(used - prev),
                        if used > prev { self.red } else { green },
                    )?;
                    let history: Vec<_> = (1..=3)
                        .map(|i| total(b.in_month(shift(d, -i))))
                        .filter(|&t| t > 0)
                        .collect();
                    if !history.is_empty() {
                        let typical = history.iter().sum::<Money>() / history.len() as Money;
                        self.line(&c, tr("Suggested budget"), &b.money(typical), blue)?;
                        self.info(&c, tr("Average of the last three active months."))?;
                    }
                    let year = total(b.entries.iter().filter(|x| x.date.year() == d.year()));
                    self.line(
                        &c,
                        &format!("{} · {}", tr("Annual spending"), d.year()),
                        &b.money(year),
                        blue,
                    )?;
                    let cap = b.budget_for(d);
                    let pace = used * days(d) as Money / elapsed_days(d, s.today) as Money;
                    self.line(&c, tr("Projected spending"), &b.money(pace), blue)?;
                    if cap > 0 && used > 0 {
                        let score = (100 - (pace - cap).max(0) * 100 / cap).max(0);
                        self.line(
                            &c,
                            tr("Budget score"),
                            &format!("{score}/100"),
                            if score < 70 { self.red } else { green },
                        )?;
                        self.info(
                            &c,
                            tr("100 within budget, minus projected overspend percent."),
                        )?;
                    }
                    if let Some((cat, _, sum)) = b.ranks(d).first() {
                        self.title(&c, cat.display())?;
                        self.line(&c, tr("A 10% cut would save"), &b.money(*sum / 10), green)?;
                    }
                    let mut vs: Vec<_> = b.in_month(d).map(Entry::value).collect();
                    vs.sort_unstable();
                    if vs.len() >= 4 {
                        let threshold = 3 * vs[vs.len() / 2];
                        for x in b.in_month(d).filter(|x| x.value() > threshold).take(5) {
                            self.line(
                                &c,
                                &format!("{} · {}", tr("Unusual"), b.category(&x.cat).display()),
                                &b.money(x.value()),
                                self.red,
                            )?;
                        }
                    }
                    let mut seen = std::collections::HashSet::new();
                    let prior: std::collections::HashSet<_> = b
                        .in_month(shift(d, -1))
                        .map(|e| (&e.cat, e.value(), e.note()))
                        .collect();
                    for x in b
                        .in_month(d)
                        .filter(|x| {
                            !x.note().is_empty()
                                && prior.contains(&(&x.cat, x.value(), x.note()))
                                && seen.insert(x.note())
                        })
                        .take(8)
                    {
                        self.line(
                            &c,
                            &format!("{} · {}", tr("Possible repeat"), x.note()),
                            &b.money(x.value()),
                            blue,
                        )?;
                    }
                }
            }
            Details => {
                self.wallets(&c, s, 2)?;
                field(0, "Subcategory", false)?;
                field(1, "Tags · trip, family, project", false)?;
                menu(
                    &c,
                    if st.attached.is_empty() {
                        "Attach receipt"
                    } else {
                        "Receipt attached ✓"
                    },
                    Op::Attach,
                )?;
                self.info(&c, tr("Receipts stay on this device."))?;
                self.space(&c, 10)?;
                self.title(&c, tr("Foreign purchase"))?;
                self.info(
                    &c,
                    &format!("{}  ·  {}", tr("Optional manual conversion"), b.unit()),
                )?;
                field(2, "Currency code", false)?;
                field(3, "Foreign amount", true)?;
                field(4, "Rate per unit", true)?;
                ok("Apply")?;
            }
            Smart => {
                self.info(&c,tr("Paste a purchase or bank message. Check the amount and category before saving."))?;
                field(0, "Text", false)?;
                ok("Review expense")?;
                menu(&c, "Scan receipt", Op::Scan)?;
                menu(&c, "Speak", Op::Voice)?;
                self.info(
                    &c,
                    tr("Uses the phone’s speech service. Offline support varies."),
                )?;
            }
            Reports => {
                field(5, "How much on transport last month?", false)?;
                menu(&c, "Find spending", Op::Ask)?;
                field(0, "From · YYYY-MM-DD", false)?;
                field(1, "To · YYYY-MM-DD", false)?;
                field(2, "Keyword or tag", false)?;
                field(3, "Minimum", true)?;
                field(4, "Maximum", true)?;
                if !l.wallets.is_empty() {
                    let mut wallets = vec![tr("All wallets")];
                    wallets.extend((0..=l.wallets.len()).map(|i| l.name(i)));
                    self.opts(&c, st, 0, &wallets)?;
                }
                menu(&c, "Search", Op::Read)?;
                if st.confirm.is_some() {
                    let matches = s.filtered()?;
                    self.line(
                        &c,
                        &crate::i18n::expenses(matches.len()),
                        &b.money(total(matches.iter().copied())),
                        blue,
                    )?;
                    for row in matches.iter().take(st.limit) {
                        self.line(
                            &c,
                            &format!("{} · {}", row.date, b.category(&row.cat).display()),
                            &b.money(row.value()),
                            self.ink,
                        )?;
                        if !row.note().is_empty() {
                            self.info(&c, row.note())?
                        }
                    }
                    if matches.len() > st.limit {
                        menu(&c, "Show more", Op::More)?
                    }
                }
                menu(&c, "Share summary", Op::Share)?;
                menu(&c, "Export CSV", Op::Csv(false))?;
                self.space(&c, 10)?;
                self.title(&c, tr("Import CSV"))?;
                self.info(
                    &c,
                    tr("UTF-8 · Date, Category, Description, Amount. Use YYYY-MM-DD."),
                )?;
                menu(&c, "Import CSV", Op::Csv(true))?;
            }
            Import => {
                self.line(
                    &c,
                    &crate::i18n::expenses(st.pending.len()),
                    &b.money(total(&st.pending)),
                    blue,
                )?;
                self.info(&c, tr("New expenses only. Check before importing."))?;
                self.info(&c, tr("All rows count as expenses. Exclude any deposits."))?;
                for (i, x) in st.pending.iter().take(st.limit).enumerate() {
                    self.e.frame(|| {
                        let item = self.card(&c, self.bg)?;
                        self.line(
                            &item,
                            &format!("{} · {}", x.date, b.category(&x.cat).display()),
                            &b.money(x.value()),
                            blue,
                        )?;
                        self.info(
                            &item,
                            &format!("{} · {}", l.name(x.details.wallet), x.note()),
                        )?;
                        self.plan_btn(&item, "Exclude", Op::Exclude(i), FILL, false)
                    })?;
                }
                if st.pending.len() > st.limit {
                    menu(&c, "Show more", Op::More)?
                }
                if !st.pending.is_empty() {
                    menu(&c, "Confirm import", Op::ConfirmImport)?
                }
            }
            Settings => {
                menu(
                    &c,
                    if st.pin {
                        "Disable app lock"
                    } else {
                        "Enable app lock"
                    },
                    Op::Lock,
                )?;
                menu(
                    &c,
                    if st.private {
                        "Show amounts"
                    } else {
                        "Hide amounts"
                    },
                    Op::Private,
                )?;
                menu(
                    &c,
                    if st.reminders {
                        "Turn off reminders"
                    } else {
                        "Daily bill reminders"
                    },
                    Op::Notify,
                )?;
                self.info(&c,tr("Add the balance widget or quick tile from Android. App lock hides the widget."))?;
                self.title(&c, tr("Encrypted backup"))?;
                self.info(&c, tr("Use at least 10 characters."))?;
                field(6, "Password", false)?;
                let pw = find(self.e, &c, ID + 6)?;
                self.int(&pw, "setInputType", 129)?;
                self.e.v(&pw, "setSaveEnabled", "(Z)V", &[false.into()])?;
                menu(&c, "Save encrypted file", Op::Encrypted(false))?;
                menu(&c, "Open encrypted file", Op::Encrypted(true))?;
                self.title(&c, tr("Dashboard"))?;
                if self
                    .e
                    .constant("android/os/Build$VERSION", "SDK_INT", "I")?
                    .i()?
                    >= 31
                {
                    menu(
                        &c,
                        if st.dynamic {
                            "Device colours ✓"
                        } else {
                            "Device colours"
                        },
                        Op::Dynamic,
                    )?;
                }
                for (bit, label) in [
                    (1, "Net cash flow"),
                    (2, "Last month"),
                    (4, "Projected spending"),
                ] {
                    self.plan_btn(
                        &c,
                        &format!(
                            "{} {}",
                            if l.hidden & bit == 0 { "✓" } else { "○" },
                            tr(label)
                        ),
                        Op::Chart(bit),
                        FILL,
                        false,
                    )?;
                }
            }
            Versions => {
                self.info(&c,tr("Three previous local saves. Restoring replaces this profile and syncs on the next backup."))?;
                for (i, label) in s.versions(self.e).into_iter().enumerate() {
                    if let Some(label) = label {
                        menu(&c, &label, Op::Backup(i))?;
                    }
                }
                if st.confirm.is_some() {
                    menu(&c, "Confirm restore", Op::ConfirmBackup)?
                }
            }
        }
        Ok(())
    }
}
