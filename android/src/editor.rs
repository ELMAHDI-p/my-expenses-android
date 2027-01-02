//! A saved expense is edited in isolation from the quick-entry form and the journal.
use crate::{
    app::{Action, App, Page},
    art,
    finance::Details,
    i18n::{date, decimal, phrase, tr},
    model::{amount, cents, format_amount, Book, Day, Entry},
    platform::{Env, Obj},
    view::*,
    Result,
};

pub const PRICE: i32 = 360;
pub const MEMO: i32 = 361;
pub const SUB: i32 = 362;
pub const TAGS: i32 = 363;
pub const STALE: &str = "This expense has changed. Open it again.";

pub struct Draft {
    original: Entry,
    pub amount: String,
    pub date: Day,
    pub cat: String,
    note: String,
    pub details: Details,
}

impl Draft {
    pub fn new(entry: &Entry) -> Self {
        Self {
            original: entry.clone(),
            amount: decimal(format_amount(entry.value())),
            date: entry.date,
            cat: entry.cat.clone(),
            note: entry.note().to_owned(),
            details: entry.details.clone(),
        }
    }

    // CSV imports and scheduled charges use the same field for provenance.
    fn has_conversion(&self) -> bool {
        self.details.source.contains(" × ")
    }

    pub fn capture(&mut self, e: &Env, a: &Obj) -> Result {
        // The modal can be detached while Android recreates the activity.
        if !find(e, a, PRICE)?.is_null() {
            self.amount = input(e, a, PRICE)?;
            self.note = input(e, a, MEMO)?;
            self.details.sub = input(e, a, SUB)?;
            self.details.tags = input(e, a, TAGS)?;
        }
        Ok(())
    }

    /// Recheck the snapshot, then replace only this row. The id also links the
    /// receipt in local storage. A no-op should not create a new sync version.
    pub fn apply(&self, book: &mut Book) -> Result<Option<usize>> {
        let index = book
            .entries
            .iter()
            .position(|x| x == &self.original)
            .ok_or(STALE)?;
        let value = amount(&self.amount)?;
        if value < 0.01 {
            return Err(phrase("Enter at least 0.01 {}.", &[&book.unit()]).into());
        }
        if !book.cats.iter().any(|c| c.id == self.cat)
            || self.details.wallet > book.ledger.wallets.len()
        {
            return Err(STALE.into());
        }
        let old = &self.original;
        let mut next = old.clone();
        next.date = self.date;
        next.cat.clone_from(&self.cat);
        next.details.clone_from(&self.details);
        if old.value() != cents(value) {
            next.amt = value;
            // The old conversion no longer describes the corrected total.
            if self.has_conversion() {
                next.details.source.clear();
            }
        }
        if self.note != old.note() {
            next.note = Some(self.note.trim().into());
        }
        if self.details.sub != old.details.sub {
            next.details.sub = self.details.sub.trim().into();
        }
        if self.details.tags != old.details.tags {
            next.details.tags = self.details.tags.trim().into();
        }
        if next == *old {
            return Ok(None);
        }
        book.entries[index] = next;
        Ok(Some(index))
    }
}

impl App {
    pub(crate) fn expense_draft(&mut self) -> Result<&mut Draft> {
        self.expense_edit.as_mut().ok_or_else(|| STALE.into())
    }
    pub(crate) fn picked_day(&self) -> Day {
        self.expense_edit
            .as_ref()
            .map_or(self.day, |draft| draft.date)
    }
}

impl<'e, 'l> Ui<'e, 'l> {
    pub(crate) fn edit_button(&self, row: &Obj, id: &str, label: &str) -> Result<Obj<'l>> {
        let v = self.button(
            row,
            "",
            Action::EditExpense(id.into()),
            43,
            self.soft,
            self.accent,
            14,
        )?;
        self.icon(&v, art::PEN, self.accent, 19, true)?;
        self.pad(&v, 0, 12)?;
        self.int(&v, "setCompoundDrawablePadding", 0)?;
        self.desc(&v, label)?;
        Ok(v)
    }

    fn edit_link(&self, p: &Obj, label: &str, value: &str, page: Page) -> Result<Obj<'l>> {
        let row = self.linear(false)?;
        self.shape(&row, self.soft, 14, None)?;
        self.pad(&row, 11, if self.height < 680 { 3 } else { 6 })?;
        self.place(p, &row, FILL, WRAP, 2)?;
        let name = self.label(&row, value, 15, self.accent, true, FLEX)?;
        self.int(&name, "setMinHeight", self.px(37))?;
        let arrow = self.label(&row, "", 0, self.accent, true, 20)?;
        let path = if crate::i18n::rtl() {
            "M15 6L9 12L15 18"
        } else {
            "M9 6L15 12L9 18"
        };
        self.icon(&arrow, path, self.accent, 16, true)?;
        self.int(&arrow, "setCompoundDrawablePadding", 0)?;
        self.desc(&row, &format!("{} · {value}", tr(label)))?;
        self.action(&row, Action::Open(page))?;
        Ok(name)
    }

    pub(crate) fn expense_editor(&self, p: &Obj, s: &App) -> Result {
        let d = s.expense_edit.as_ref().ok_or(STALE)?;
        let book = &s.book;
        if s.page == Page::ExpenseCategory {
            for c in &book.cats {
                self.e.frame(|| {
                    let v = self.btn(
                        p,
                        c.display(),
                        Action::EditCategory(c.id.clone()),
                        FILL,
                        false,
                    )?;
                    self.chip_state(&v, c.id == d.cat)?;
                    self.category_icon(&v, c, 21, false)?;
                    self.pad(&v, 13, 10)?;
                    self.int(&v, "setGravity", 0x800013)?;
                    Ok(())
                })?;
            }
            return Ok(());
        }
        if s.page == Page::ExpenseWallet {
            for i in 0..=book.ledger.wallets.len() {
                self.e.frame(|| {
                    let v = self.btn(p, book.ledger.name(i), Action::EditWallet(i), FILL, false)?;
                    self.chip_state(&v, i == d.details.wallet)?;
                    self.icon(&v, art::WALLET, self.accent, 19, false)?;
                    self.int(&v, "setGravity", 0x800013)?;
                    self.pad(&v, 13, 10)?;
                    Ok(())
                })?;
            }
            return Ok(());
        }
        let short = self.height < 680;
        let price = self.col(p, FILL)?;
        if !short {
            let amount = self.label(
                &price,
                &format!("{}  ·  {}", tr("Amount"), book.unit()),
                14,
                self.dim,
                true,
                FILL,
            )?;
            self.int(&amount, "setLabelFor", PRICE)?;
        }
        let row = self.row(&price)?;
        self.field(&row, PRICE, "0.00", &d.amount, true, FLEX)?;
        if short {
            self.label(&row, book.unit(), 15, self.ink, true, WRAP)?;
        }
        self.button(
            &row,
            tr("Clear"),
            Action::ClearAmount,
            WRAP,
            self.soft,
            self.red,
            14,
        )?;
        if d.has_conversion() {
            self.info(
                &price,
                &phrase(
                    "Changing the amount removes the conversion {}.",
                    &[&d.details.source],
                ),
            )?;
        }
        self.space(p, if short { 3 } else { 9 })?;
        let choices = self.col(p, FILL)?;
        let cat = book.category(&d.cat);
        let category =
            self.edit_link(&choices, "Category", cat.display(), Page::ExpenseCategory)?;
        self.category_icon(&category, cat, 21, false)?;
        let day = self.edit_link(
            &choices,
            "Expense date",
            &date(d.date, "%d %b %Y"),
            Page::Dates,
        )?;
        self.icon(&day, art::CAL, self.accent, 19, false)?;
        if !book.ledger.wallets.is_empty() {
            let wallet = self.edit_link(
                &choices,
                "Wallet",
                book.ledger.name(d.details.wallet),
                Page::ExpenseWallet,
            )?;
            self.icon(&wallet, art::WALLET, self.accent, 19, false)?;
        }
        self.space(p, if short { 3 } else { 9 })?;
        let fields = self.col(p, FILL)?;
        self.field(&fields, MEMO, tr("Note (optional)"), &d.note, false, FILL)?;
        let extras = if short {
            self.row(&fields)?
        } else {
            self.col(&fields, FILL)?
        };
        let width = if short { FLEX } else { FILL };
        self.field(
            &extras,
            SUB,
            tr("Subcategory"),
            &d.details.sub,
            false,
            width,
        )?;
        self.field(
            &extras,
            TAGS,
            tr(if short {
                "Tags"
            } else {
                "Tags · trip, family, project"
            }),
            &d.details.tags,
            false,
            width,
        )?;
        self.space(p, if short { 4 } else { 12 })?;
        let actions = self.row(p)?;
        self.btn(&actions, tr("Cancel"), Action::Back, WRAP, false)?;
        let save = self.button(
            &actions,
            tr("Save changes"),
            Action::SaveExpense,
            FLEX,
            PURPLE,
            WHITE,
            15,
        )?;
        self.icon(&save, art::CHECK, WHITE, 18, false)?;
        self.pad(&save, 10, 9)?;
        if self.motion.entry() {
            for (n, section) in [&price, &choices, &fields, &actions]
                .into_iter()
                .enumerate()
            {
                self.rise(section, 9, n as i64 * 28, 235)?;
                self.tween(section, "alpha", &[0.3, 1.], n as i64 * 28, 185)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{finance::Wallet, model::total};

    fn example() -> Book {
        let mut b = Book::default();
        b.ledger.wallets.push(Wallet {
            name: "Bank".into(),
            opening: 10000,
        });
        let entry = Entry {
            id: "first".into(),
            cat: b.first(),
            date: Day::from_ymd_opt(2026, 12, 30).unwrap(),
            added_at: Some("2026-12-31T09:15:20+01:00".parse().unwrap()),
            legacy_added_at: None,
            amt: 25.,
            note: Some("Market".into()),
            details: Details {
                wallet: 0,
                sub: "Food".into(),
                tags: "family".into(),
                source: "CSV".into(),
            },
        };
        b.entries.push(entry.clone());
        b.entries.push(Entry {
            id: "second".into(),
            ..entry
        });
        b
    }

    #[test]
    fn edit_moves_one_purchase_and_preserves_identity_through_backup() {
        let mut b = example();
        let before = b.entries.clone();
        let mut edit = Draft::new(&before[0]);
        edit.date = Day::from_ymd_opt(2027, 1, 1).unwrap();
        edit.cat = b.cats[2].id.clone();
        edit.amount = "٣٥٫٥٠".into();
        edit.details.wallet = 1;
        edit.details.sub = "  Fruit ".into();
        edit.note = "  Fresh fruit  ".into();
        assert_eq!(edit.apply(&mut b).unwrap(), Some(0));
        let b = Book::parse(&serde_json::to_string(&b).unwrap()).unwrap();
        let x = &b.entries[0];
        assert_eq!(b.entries.len(), 2);
        assert_eq!(x.id, before[0].id);
        assert_eq!(x.added_at, before[0].added_at);
        assert_eq!(x.note(), "Fresh fruit");
        assert_eq!(x.details.sub, "Fruit");
        assert_eq!(x.details.tags, "family");
        assert_eq!(x.details.source, "CSV");
        assert_eq!(b.entries[1], before[1]);
        assert_eq!(total(b.in_month(before[0].date)), 2500);
        assert_eq!(b.cap_used(edit.date, &edit.cat), 3550);
        assert_eq!(b.balances(), vec![-2500, 6450]);
        assert!(b.ledger.bin.is_empty());
    }

    #[test]
    fn no_op_invalid_and_stale_edits_do_not_touch_the_journal() {
        let mut b = example();
        let before = b.entries.clone();
        let mut draft = Draft::new(&before[0]);
        assert_eq!(draft.apply(&mut b).unwrap(), None);
        for value in ["", "0", "0.00", "-5", "4.555", "abc"] {
            draft.amount = value.into();
            assert!(draft.apply(&mut b).is_err());
        }
        draft.amount = "35,50".into();
        draft.cat = "unknown".into();
        assert!(draft.apply(&mut b).is_err());
        draft.cat = b.first();
        draft.details.wallet = 2;
        assert!(draft.apply(&mut b).is_err());
        assert_eq!(b.entries, before);
        draft.details.wallet = 1;
        b.entries[0].note = Some("Updated elsewhere".into());
        assert!(draft.apply(&mut b).is_err());
        assert_eq!(b.entries[0].note(), "Updated elsewhere");
        b.entries.remove(0);
        assert!(draft.apply(&mut b).is_err());
        assert_eq!(b.entries, vec![before[1].clone()]);
    }

    #[test]
    fn keep_provenance_and_original_time_for_legacy_entries() {
        let mut b = example();
        let x = &mut b.entries[0];
        x.legacy_added_at = x.added_at.take();
        let instant = x.added();
        x.details.source = "scheduled".into();
        let mut edit = Draft::new(x);
        edit.amount = "42,80".into();
        edit.apply(&mut b).unwrap();
        assert_eq!(b.entries[0].details.source, "scheduled");
        assert_eq!(b.entries[0].added(), instant);
        assert!(b.entries[0].added_at.is_none());
        b.entries[0].details.source = "4 EUR × 10.7".into();
        let mut edit = Draft::new(&b.entries[0]);
        edit.note.clear();
        edit.apply(&mut b).unwrap();
        assert_eq!(b.entries[0].details.source, "4 EUR × 10.7");
        assert!(b.entries[0].note().is_empty());
        let mut edit = Draft::new(&b.entries[0]);
        edit.amount = "43".into();
        edit.apply(&mut b).unwrap();
        assert!(b.entries[0].details.source.is_empty());
    }
}
