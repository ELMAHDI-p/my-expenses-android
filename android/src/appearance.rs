//! Theme choices share the same window as the other short tasks.
use crate::{app::Action, art, platform::Obj, view::*, Result};
const OPTIONS: [(&str, &str, &str); 3] = [
    ("system", "System", "M8 2.5H16Q18.5 2.5 18.5 5V19Q18.5 21.5 16 21.5H8Q5.5 21.5 5.5 19V5Q5.5 2.5 8 2.5Z M10 18H14"),
    ("light", "Light", "M17 12A5 5 0 1 1 7 12A5 5 0 1 1 17 12 M12 1.5V4 M12 20V22.5 M1.5 12H4 M20 12H22.5 M4.6 4.6L6.3 6.3 M17.7 17.7L19.4 19.4 M19.4 4.6L17.7 6.3 M6.3 17.7L4.6 19.4"),
    ("dark", "Dark", art::THEME),
];

impl Ui<'_, '_> {
    pub(crate) fn appearance(&self, content: &Obj, theme: &str) -> Result {
        let e = self.e;
        for (key, label, path) in OPTIONS {
            let label = crate::i18n::tr(label);
            e.frame(|| {
                self.space(content, 9)?;
                let on = key == theme;
                let row = self.row(content)?;
                self.pad(&row, 14, 9)?;
                self.int(&row, "setMinimumHeight", self.px(60))?;
                self.shape(
                    &row,
                    if on { self.soft } else { self.bg },
                    16,
                    Some(if on { self.accent } else { self.line }),
                )?;
                self.action(&row, Action::Theme(key))?;
                let fg = if on { self.accent } else { self.ink };
                let text = self.label(&row, label, 16, fg, true, FLEX)?;
                self.icon(
                    &text,
                    path,
                    if on { self.accent } else { self.dim },
                    22,
                    false,
                )?;
                self.int(&text, "setCompoundDrawablePadding", self.px(13))?;
                self.int(&text, "setImportantForAccessibility", 2)?;
                let mark = self.widget("android/widget/TextView")?;
                self.style(&mark, 0, fg, false)?;
                self.int(&mark, "setGravity", 17)?;
                if on {
                    self.shape(&mark, self.accent, 11, None)?;
                    self.icon(
                        &mark,
                        art::CHECK,
                        if self.dark { self.bg } else { WHITE },
                        16,
                        true,
                    )?;
                    self.int(&mark, "setCompoundDrawablePadding", 0)?;
                    self.pad(&mark, 0, 3)?;
                } else {
                    self.shape(
                        &mark,
                        self.bg,
                        11,
                        Some(if self.dark { 0x77718e } else { 0xb9b5ce }),
                    )?;
                }
                self.place(&row, &mark, 22, 22, 1)?;
                self.desc(&row, label)?;
                e.v(&row, "setSelected", "(Z)V", &[on.into()])
            })?;
        }
        self.space(content, 5)?;
        Ok(())
    }
}

impl Ui<'_, '_> {
    pub(crate) fn language_button(&self, p: &Obj) -> Result {
        let title = crate::i18n::tr("Language");
        let current = ["English", "Français", "العربية", "Moroccan Darija"][crate::i18n::index()];
        let text = format!("{title}  ·  {current}  ▾");
        let b = self.button(
            p,
            &text,
            Action::Open(crate::app::Page::Language),
            FILL,
            self.soft,
            self.accent,
            15,
        )?;
        self.icon(
            &b,
            "M12 2A10 10 0 1 0 12 22A10 10 0 1 0 12 2M2 12H22M12 2Q4 12 12 22Q20 12 12 2",
            self.accent,
            20,
            false,
        )?;
        self.desc(&b, title)
    }
    pub(crate) fn language_picker(&self, p: &Obj) -> Result {
        for (code, name) in crate::i18n::LANGUAGES {
            let active = crate::i18n::code() == code;
            self.space(p, 7)?;
            let row = self.row(p)?;
            self.shape(
                &row,
                if active { self.soft } else { self.bg },
                16,
                Some(if active { self.accent } else { self.line }),
            )?;
            self.pad(&row, 14, 13)?;
            let fg = if active { self.accent } else { self.ink };
            let text = self.label(&row, name, 16, fg, true, FLEX)?;
            self.int(&text, "setImportantForAccessibility", 2)?;
            let mark = self.label(&row, if active { "✓" } else { "" }, 18, fg, true, 30)?;
            self.int(&mark, "setGravity", 17)?;
            self.action(&row, Action::Language(code))?;
            self.desc(&row, name)?;
            self.e.v(&row, "setSelected", "(Z)V", &[active.into()])?;
        }
        Ok(())
    }
}
