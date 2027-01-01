//! Per-profile ledger. Amounts in this module are integer minor units.
//! Only purchases enter the original expense journal, so transfers and savings
//! never count as spending in its charts and reports.
use crate::{model::*, Result};
use chrono::{Datelike, Duration};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Details {
    pub wallet: usize,
    pub tags: String,
    pub sub: String,
    pub source: String,
}
impl Details {
    pub fn empty(&self) -> bool {
        self == &Self::default()
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Wallet {
    pub name: String,
    pub opening: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Copy)]
pub enum Kind {
    Income,
    Transfer,
    Borrow,
    Lend,
    Repay,
    Collect,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Flow {
    pub kind: Kind,
    pub name: String,
    pub date: Day,
    pub wallet: usize,
    pub dest: usize,
    pub amount: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Goal {
    pub name: String,
    pub target: i64,
    pub saved: i64,
    pub kind: usize,
    pub people: String,
    pub due: Option<Day>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Copy)]
pub enum Repeat {
    Expense,
    Salary,
    Subscription,
    Bill,
    Trial,
    Instalment,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Rule {
    pub name: String,
    pub amount: i64,
    pub next: Day,
    pub anchor: u32,
    pub weekly: bool,
    pub cat: String,
    pub wallet: usize,
    pub kind: Repeat,
    pub left: Option<u32>,
}
impl Rule {
    pub fn automatic(&self) -> bool {
        !matches!(self.kind, Repeat::Bill | Repeat::Trial)
    }
    pub fn advance(&mut self) -> bool {
        if let Some(n) = self.left.as_mut() {
            if *n <= 1 {
                return false;
            }
            *n -= 1;
        }
        let d = if self.weekly {
            self.next + Duration::days(7)
        } else {
            let m = shift(self.next, 1);
            m.with_day(days(m).min(self.anchor)).unwrap()
        };
        if d <= self.next || d.year() > 9999 {
            return false;
        }
        self.next = d;
        true
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Ledger {
    pub wallets: Vec<Wallet>,
    pub cash_opening: i64,
    pub flows: Vec<Flow>,
    pub caps: BTreeMap<String, i64>,
    pub goals: Vec<Goal>,
    pub rules: Vec<Rule>,
    pub bin: Vec<Entry>,
    pub hidden: u32,
    pub rollover: bool,
}
impl Ledger {
    pub fn empty(&self) -> bool {
        self.wallets.is_empty()
            && self.cash_opening == 0
            && self.flows.is_empty()
            && self.caps.is_empty()
            && self.goals.is_empty()
            && self.rules.is_empty()
            && self.bin.is_empty()
            && self.hidden == 0
            && !self.rollover
    }
    pub fn name(&self, id: usize) -> &str {
        id.checked_sub(1)
            .and_then(|i| self.wallets.get(i))
            .map(|w| w.name.as_str())
            .unwrap_or_else(|| crate::i18n::tr("Cash"))
    }
    pub fn income(&self, d: Day) -> Money {
        self.flows
            .iter()
            .filter(|f| f.kind == Kind::Income && month(f.date) == month(d))
            .map(|f| f.amount as Money)
            .sum()
    }
    pub fn reserved(&self) -> Money {
        self.goals.iter().map(|g| g.saved as Money).sum()
    }
    pub fn debt(&self, person: &str, borrowed: bool) -> Money {
        self.flows
            .iter()
            .filter(|f| f.name.eq_ignore_ascii_case(person))
            .map(|f| match (borrowed, f.kind) {
                (true, Kind::Borrow) | (false, Kind::Lend) => f.amount as Money,
                (true, Kind::Repay) | (false, Kind::Collect) => -(f.amount as Money),
                _ => 0,
            })
            .sum()
    }
}
pub fn minor(text: &str) -> Result<i64> {
    let n = cents(amount(text)?);
    if n < 1 {
        return Err("Enter a positive amount.".into());
    }
    Ok(n as i64)
}
impl Book {
    pub fn validate_ledger(&self) -> Result {
        let l = &self.ledger;
        let cat = |s: &str| self.cats.iter().any(|c| c.id == s);
        let valid = |x: usize| x <= l.wallets.len();
        let date = |d: Day| (100..=9999).contains(&d.year());
        let num = |n: i64| (0..=9_007_199_254_740_990).contains(&n);
        let mut ids: HashSet<_> = self.entries.iter().map(|x| &x.id).collect();
        if !num(l.cash_opening)
            || l.wallets
                .iter()
                .any(|w| w.name.trim().is_empty() || !num(w.opening))
            || l.flows.iter().any(|f| {
                !valid(f.wallet)
                    || !valid(f.dest)
                    || !date(f.date)
                    || !num(f.amount)
                    || f.amount == 0
                    || f.kind == Kind::Transfer && f.wallet == f.dest
            })
            || l.caps.iter().any(|(k, &v)| !cat(k) || v <= 0 || !num(v))
            || l.goals.iter().any(|g| {
                g.target <= 0
                    || !num(g.target)
                    || !num(g.saved)
                    || g.kind > 4
                    || g.name.trim().is_empty()
                    || g.due.is_some_and(|d| !date(d))
            })
            || l.rules.iter().any(|r| {
                !valid(r.wallet)
                    || !date(r.next)
                    || !cat(&r.cat)
                    || r.amount <= 0
                    || !num(r.amount)
                    || !(1..=31).contains(&r.anchor)
                    || r.left == Some(0)
                    || r.name.trim().is_empty()
            })
            || self.entries.iter().any(|x| !valid(x.details.wallet))
            || l.bin.iter().any(|x| {
                x.id.is_empty()
                    || !ids.insert(&x.id)
                    || !cat(&x.cat)
                    || !valid(x.details.wallet)
                    || !date(x.date)
                    || x.amt <= 0.
                    || x.amt > 90_071_992_547_409.9
            })
        {
            return Err("Invalid expense data.".into());
        }
        Ok(())
    }
    pub fn balances(&self) -> Vec<Money> {
        let l = &self.ledger;
        let mut result = vec![l.cash_opening as Money];
        result.extend(l.wallets.iter().map(|w| w.opening as Money));
        for x in &self.entries {
            result[x.details.wallet] -= x.value()
        }
        for f in &l.flows {
            let v = f.amount as Money;
            result[f.wallet] += match f.kind {
                Kind::Income | Kind::Collect | Kind::Borrow => v,
                _ => -v,
            };
            if f.kind == Kind::Transfer {
                result[f.dest] += v
            }
        }
        result
    }
    pub fn net(&self) -> Money {
        self.balances().into_iter().sum::<Money>()
            + self
                .ledger
                .flows
                .iter()
                .map(|f| match f.kind {
                    Kind::Borrow | Kind::Collect => -(f.amount as Money),
                    Kind::Lend | Kind::Repay => f.amount as Money,
                    _ => 0,
                })
                .sum::<Money>()
    }
    pub fn budget_for(&self, d: Day) -> Money {
        let limit = cents(self.budget);
        if !self.ledger.rollover {
            return limit;
        }
        let prev = shift(d, -1);
        let mut rows = self.in_month(prev).peekable();
        if rows.peek().is_none() {
            return limit;
        }
        limit + (limit - total(rows)).max(0)
    }
    pub fn due_total(&self, d: Day) -> Money {
        let mut due = 0;
        for mut r in self
            .ledger
            .rules
            .iter()
            .cloned()
            .filter(|r| r.kind != Repeat::Salary)
        {
            for _ in 0..6 {
                if month(r.next) > month(d) {
                    break;
                }
                due += r.amount as Money;
                if !r.automatic() || !r.advance() {
                    break;
                }
            }
        }
        due
    }
    pub fn cap_used(&self, day: Day, cat: &str) -> Money {
        total(self.in_month(day).filter(|x| x.cat == cat))
    }
    pub fn record_rule(&mut self, i: usize, at: AddedAt, paid: Option<Day>) {
        let rule = &mut self.ledger.rules[i];
        let day = paid.unwrap_or(rule.next);
        if rule.kind == Repeat::Salary {
            self.ledger.flows.push(Flow {
                kind: Kind::Income,
                name: rule.name.clone(),
                wallet: rule.wallet,
                dest: 0,
                date: day,
                amount: rule.amount,
            });
        } else {
            self.entries.push(Entry {
                id: unique('e'),
                date: day,
                cat: rule.cat.clone(),
                note: Some(rule.name.clone()),
                amt: rule.amount as f64 / 100.,
                details: Details {
                    wallet: rule.wallet,
                    source: "scheduled".into(),
                    ..Default::default()
                },
                added_at: Some(at),
                legacy_added_at: None,
            });
        }
        if !rule.advance() {
            self.ledger.rules.remove(i);
        }
    }
    // Commit the advanced cursor and charges in the same atomic book replacement.
    pub fn catch_up(&mut self, at: AddedAt) -> usize {
        let mut count = 0;
        for i in (0..self.ledger.rules.len()).rev() {
            while count < 500
                && self.ledger.rules[i].automatic()
                && self.ledger.rules[i].next <= at.date_naive()
            {
                let len = self.ledger.rules.len();
                self.record_rule(i, at, None);
                count += 1;
                if len != self.ledger.rules.len() {
                    break;
                }
            }
        }
        count
    }
    pub fn guess(&self, s: &str) -> String {
        let s = s.trim().to_lowercase();
        if s.len() < 2 {
            return self.first();
        }
        // Learn a merchant from previous notes on this device only.
        if let Some(e) = self.entries.iter().rev().find(|e| {
            let note = e.note().trim().to_lowercase();
            note.len() > 2 && (s.contains(&note) || note == s)
        }) {
            return e.cat.clone();
        }
        let words = [
            "bread|pain|خبز",
            "vegetable|légume|خضر",
            "fruit|فواكه",
            "fish|meat|viande|سمك|لحم|حوت",
            "market|grocer|marjane|carrefour|épicerie|تقضية",
            "rent|loyer|كراء|كرا",
            "bus|taxi|tram|train|fuel|essence|طاكسي|نقل",
            "phone|internet|wifi|اتصالات",
        ];
        self.cats
            .iter()
            .find(|c| {
                s.contains(&c.name.to_lowercase())
                    || s.contains(&c.display().to_lowercase())
                    || c.id
                        .strip_prefix('c')
                        .and_then(|v| v.parse::<usize>().ok())
                        .and_then(|i| words.get(i))
                        .is_some_and(|k| k.split('|').any(|w| s.contains(w)))
            })
            .map(|c| c.id.clone())
            .unwrap_or_else(|| {
                self.cats
                    .iter()
                    .find(|c| c.id == "c8")
                    .map(|c| c.id.clone())
                    .unwrap_or_else(|| self.first())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn jan() -> Day {
        "2027-01-31".parse().unwrap()
    }
    fn at() -> AddedAt {
        "2027-03-31T10:11:12+01:00".parse().unwrap()
    }
    fn rule(kind: Repeat) -> Rule {
        Rule {
            name: "Example".into(),
            amount: 1000,
            next: jan(),
            anchor: 31,
            weekly: false,
            cat: "c0".into(),
            wallet: 0,
            kind,
            left: None,
        }
    }
    fn saved(b: &Book) -> Book {
        Book::parse(&serde_json::to_string(b).unwrap()).unwrap()
    }
    #[test]
    fn legacy_json_has_no_plan_until_used() {
        let b = Book::default();
        let raw = serde_json::to_string(&b).unwrap();
        assert!(!raw.contains("ledger"));
        assert_eq!(saved(&b).balances(), vec![0]);
    }
    #[test]
    fn recurring_calendar_anchor_and_relaunch() {
        let mut b = Book::default();
        b.ledger.rules.push(rule(Repeat::Subscription));
        assert_eq!(b.catch_up(at()), 3);
        assert_eq!(
            b.entries.iter().map(|e| e.date.day()).collect::<Vec<_>>(),
            [31, 28, 31]
        );
        let mut b = saved(&b);
        assert_eq!(b.catch_up(at()), 0);
        assert_eq!(b.ledger.rules[0].next.to_string(), "2027-04-30");
        assert_eq!(b.balances(), vec![-3000]);
    }
    #[test]
    fn bills_are_manual_and_instalments_end() {
        let mut b = Book::default();
        b.ledger.rules.push(rule(Repeat::Bill));
        b.ledger.rules.push(Rule {
            left: Some(2),
            weekly: true,
            ..rule(Repeat::Instalment)
        });
        b.ledger.rules.push(rule(Repeat::Salary));
        assert_eq!(b.catch_up(at()), 5);
        assert_eq!(b.entries.len(), 2);
        assert_eq!(b.ledger.rules.len(), 2);
        assert_eq!(b.ledger.income(jan()), 1000);
        assert_eq!(b.due_total(jan()), 1000);
        b.record_rule(0, at(), Some(jan()));
        assert_eq!(b.balances(), vec![0]);
        assert_eq!(b.due_total(jan()), 0);
        assert_eq!(saved(&b).balances(), vec![0]);
    }
    #[test]
    fn transfers_debts_and_goals_do_not_inflate_spending() {
        let mut b = Book::default();
        let l = &mut b.ledger;
        l.cash_opening = 5000;
        l.wallets.push(Wallet {
            name: "Card".into(),
            opening: 3000,
        });
        for (kind, v) in [
            (Kind::Transfer, 2000),
            (Kind::Borrow, 1200),
            (Kind::Repay, 100),
            (Kind::Lend, 900),
            (Kind::Collect, 100),
        ] {
            l.flows.push(Flow {
                kind,
                name: "Alex".into(),
                wallet: 0,
                dest: 1,
                date: jan(),
                amount: v,
            });
        }
        l.goals.push(Goal {
            name: "Trip".into(),
            target: 2500,
            saved: 1400,
            people: String::new(),
            kind: 0,
            due: None,
        });
        assert_eq!(l.reserved(), 1400);
        assert_eq!(l.debt("Alex", true), 1100);
        assert_eq!(l.debt("alex", false), 800);
        let b = saved(&b);
        assert_eq!(b.balances(), vec![3300, 5000]);
        assert_eq!(b.net(), 8000);
        assert_eq!(total(&b.entries), 0);
    }
    #[test]
    fn rollover_never_compounds_and_bin_does_not_count() {
        let mut b = Book::default();
        b.budget = 30.;
        b.ledger.rollover = true;
        b.ledger.rules.push(rule(Repeat::Expense));
        b.catch_up(at());
        assert_eq!(b.budget_for(jan()), 3000);
        assert_eq!(b.budget_for(shift(jan(), 2)), 5000);
        assert_eq!(b.cap_used(jan(), "c0"), 1000);
        b.ledger.bin.push(b.entries.remove(0));
        assert_eq!(saved(&b).cap_used(jan(), "c0"), 0);
        b.ledger.bin[0].details.wallet = 333;
        assert!(Book::parse(&serde_json::to_string(&b).unwrap()).is_err());
    }
    #[test]
    fn broken_rule_does_not_enter_a_profile() {
        let mut b = Book::default();
        b.ledger.rules.push(Rule {
            anchor: 0,
            ..rule(Repeat::Salary)
        });
        assert!(Book::parse(&serde_json::to_string(&b).unwrap()).is_err());
    }
}
