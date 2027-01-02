//! Offline help. Only transient navigation and the search box live in app state.
use crate::{
    app::{Action, App, Page},
    guide_topics::*,
    i18n::{index, tr},
    planner::Panel,
    platform::Obj,
    view::*,
    Result,
};

pub const SEARCH_FIELD: i32 = 350;
const QUESTION:&str="M12 2A10 10 0 1 1 12 22A10 10 0 1 1 12 2Z M9 9Q9 6.6 12 6.6Q15 6.6 15 9Q15 10.7 13.3 11.6Q12 12.3 12 14M12 17.3V17.5";
pub(crate) const BOOK: &str = "M12 6Q7 3 2 5V19Q7 17 12 20Q17 17 22 19V5Q17 3 12 6V20";

#[derive(Debug)]
pub struct Article {
    pub title: &'static str,
    pub icon: &'static str,
    pub steps: &'static [[&'static str; 4]],
}

pub struct Guide {
    pub origin: Page,
    pub parent_y: i32,
    pub index_y: Option<i32>,
    pub article: Option<&'static Article>,
    pub query: String,
}
impl Guide {
    pub fn new(origin: Page, parent_y: i32) -> Self {
        Self {
            origin,
            parent_y,
            index_y: None,
            article: None,
            query: String::new(),
        }
    }
}

impl App {
    pub(crate) fn underlay(&self) -> Page {
        if self.page == Page::Guide {
            self.guide.origin
        } else {
            self.page
        }
        .underlay()
    }
}

pub fn context(s: &App) -> Option<&'static Article> {
    Some(match s.page {
        Page::Planner => match s.plan.panel {
            Panel::Home => &PLAN,
            Panel::Wallets => &WALLETS,
            Panel::Income => &INCOME,
            Panel::Transfer => &TRANSFER,
            Panel::Limits => &LIMITS,
            Panel::Savings => &GOALS,
            Panel::Bills => &BILLS,
            Panel::Debts => &DEBTS,
            Panel::Insights => &INSIGHTS,
            Panel::Calendar => &CALENDAR,
            Panel::Trash => &TRASH,
            Panel::Details => &DETAILS,
            Panel::Reports => &REPORTS,
            Panel::Settings => &PRIVACY,
            Panel::Smart => &SMART,
            Panel::Import => &IMPORT,
            Panel::Versions => &VERSIONS,
        },
        Page::Budget | Page::Currency => &BUDGET,
        Page::Expense | Page::ExpenseCategory | Page::ExpenseWallet => &EDIT_EXPENSE,
        Page::Dates if s.expense_edit.is_some() => &EDIT_EXPENSE,
        Page::Dates => &EXPENSE,
        Page::Filter => &HISTORY,
        Page::Color | Page::Symbols => &CATEGORIES,
        Page::Backup | Page::Copy | Page::Conflict | Page::SignOut => &DRIVE,
        Page::Restore => &LOCAL,
        Page::Sharing => &SHARING,
        Page::Updates => &UPDATES,
        Page::Language => &LANGUAGE,
        _ => return None,
    })
}

fn normalized(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter_map(|c| {
            Some(match c {
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'à' | 'â' => 'a',
                'î' | 'ï' => 'i',
                'ô' => 'o',
                'û' | 'ù' => 'u',
                'ç' => 'c',
                'أ' | 'إ' | 'آ' => 'ا',
                'ـ' | '\u{64b}'..='\u{65f}' => return None,
                _ => c,
            })
        })
        .collect()
}

impl Article {
    fn matches(&self, group: &str, terms: &str) -> bool {
        if terms.is_empty() {
            return true;
        }
        let mut text = format!("{} {} {} {}", self.title, tr(self.title), group, tr(group));
        for step in self.steps {
            text.push(' ');
            text.push_str(step[index()]);
            if index() != 0 {
                text.push(' ');
                text.push_str(step[0]);
            }
        }
        let text = normalized(&text);
        terms.split_whitespace().all(|term| text.contains(term))
    }
}

impl Ui<'_, '_> {
    pub(crate) fn help_button(&self, p: &Obj, topic: &'static Article, hero: bool) -> Result {
        let fg = if hero { WHITE } else { self.accent };
        let v = self.button(
            p,
            "",
            Action::Help(Some(topic)),
            44,
            if hero { 0x39278d } else { self.card },
            fg,
            14,
        )?;
        self.int(&v, "setHeight", self.px(44))?;
        self.pad(&v, 0, 11)?;
        self.icon(&v, QUESTION, fg, 22, true)?;
        self.int(&v, "setCompoundDrawablePadding", 0)?;
        self.desc(&v, tr("Help"))
    }
    pub(crate) fn guide_link(&self, p: &Obj) -> Result {
        self.file_action(p, tr("Help guide"), BOOK, Action::Help(None))
    }
    pub(crate) fn help_guide(&self, p: &Obj, s: &App) -> Result {
        let g = &s.guide;
        if let Some(topic) = g.article {
            for (n, step) in topic.steps.iter().enumerate() {
                self.e.frame(|| {
                    self.space(p, 9)?;
                    let r = self.row(p)?;
                    self.int(&r, "setGravity", 48)?;
                    let number = self.label(&r, &(n + 1).to_string(), 14, self.accent, true, 30)?;
                    self.shape(&number, self.soft, 15, None)?;
                    self.int(&number, "setHeight", self.px(30))?;
                    self.int(&number, "setGravity", 17)?;
                    let text = self.label(&r, step[index()], 15, self.ink, false, FLEX)?;
                    self.pad(&text, 10, 4)?;
                    self.e.v(
                        &text,
                        "setLineSpacing",
                        "(FF)V",
                        &[0f32.into(), 1.16f32.into()],
                    )?;
                    if self.motion.entry() {
                        self.rise(&r, 7, n as i64 * 28, 220)?;
                    }
                    Ok(())
                })?;
            }
            self.space(p, 14)?;
            let more = self.btn(p, tr("All topics"), Action::Help(None), FILL, false)?;
            self.icon(&more, BOOK, self.accent, 19, false)?;
            return Ok(());
        }
        let row = self.row(p)?;
        self.field(&row, SEARCH_FIELD, tr("Search help"), &g.query, false, FLEX)?;
        self.btn(&row, tr("Search"), Action::FindHelp, WRAP, true)?;
        let terms = normalized(g.query.trim());
        if !g.query.is_empty() {
            self.btn(p, tr("Clear"), Action::ClearHelp, FILL, false)?;
        } else {
            self.info(p, tr("Tap a topic for step-by-step help."))?;
        }
        let mut results = 0;
        for &(group, topics) in GROUPS {
            let mut first = true;
            for &topic in topics {
                if std::ptr::eq(topic, &OWNER) && !s.audience.owner {
                    continue;
                }
                if !topic.matches(group, &terms) {
                    continue;
                }
                if first {
                    self.space(p, 12)?;
                    self.label(p, tr(group), 14, self.accent, true, FILL)?;
                    first = false;
                }
                self.e.frame(|| {
                    self.space(p, 5)?;
                    self.file_action(p, tr(topic.title), topic.icon, Action::Help(Some(topic)))
                })?;
                results += 1;
            }
        }
        if results == 0 {
            self.space(p, 16)?;
            self.info(p, tr("Try a shorter word or clear the search."))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn localized_topics_are_unique_and_complete() {
        let mut titles = std::collections::HashSet::new();
        for &(group, topics) in GROUPS {
            for t in topics {
                assert!(titles.insert(t.title));
                assert!(t.steps.len() >= 2);
                for &(code, _) in &crate::i18n::LANGUAGES {
                    crate::i18n::select(code);
                    if index() != 0 {
                        assert!(
                            include_str!("strings.tsv")
                                .lines()
                                .any(|row| row.split('\t').next() == Some(t.title)),
                            "{}",
                            t.title
                        );
                        assert_ne!(tr(group), group);
                    }
                    assert!(t.steps.iter().all(|step| !step[index()].trim().is_empty()));
                    assert!(t.matches(group, &normalized(tr(t.title))));
                }
            }
        }
        crate::i18n::select("en");
    }
    #[test]
    fn help_search_finds_localized_steps_and_ignores_accents() {
        crate::i18n::select("fr");
        assert!(BUDGET.matches("", &normalized("devise budget")));
        assert!(CATEGORIES.matches("", &normalized("categories")));
        crate::i18n::select("ar");
        assert!(EXPENSE.matches("", &normalized("اضافة")));
        crate::i18n::select("en");
        assert!(DASHBOARD.matches("", &normalized("chart")));
        assert!(!BUDGET.matches("", "qwerty"));
    }
}
