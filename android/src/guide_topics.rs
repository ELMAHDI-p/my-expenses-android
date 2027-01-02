//! One row per step in English, French, Arabic and Moroccan Darija.
use crate::{art, guide::Article};
pub static GROUPS: &[(&str, &[&Article])] = &[
    ("Getting started", &[&FIRST, &BUDGET, &LANGUAGE]),
    (
        "Track spending",
        &[&EXPENSE, &EDIT_EXPENSE, &DETAILS, &CATEGORIES, &SMART],
    ),
    (
        "Review and export",
        &[&DASHBOARD, &HISTORY, &EXPORT, &REPORTS, &IMPORT],
    ),
    (
        "Plan your money",
        &[
            &PLAN, &WALLETS, &INCOME, &TRANSFER, &LIMITS, &GOALS, &DEBTS, &BILLS, &CALENDAR,
            &INSIGHTS, &TRASH,
        ],
    ),
    (
        "Backup and privacy",
        &[&DRIVE, &LOCAL, &VERSIONS, &ENCRYPTED, &SHARING, &OWNER],
    ),
    ("Personalise the app", &[&PRIVACY, &SHORTCUTS, &UPDATES]),
];
pub static FIRST: Article = Article {
    title: "First steps",
    icon: crate::guide::BOOK,
    steps: &[
        [
            "For Google sign-in and sync, tap Continue with Google. Choose Skip for now to keep your records on this phone.",
            "Choisissez Continuer avec Google pour synchroniser, ou Plus tard pour garder vos données sur ce téléphone.",
            "اختر المتابعة باستخدام Google للمزامنة أو تخطَّ الآن لحفظ البيانات على هذا الهاتف.",
            "اختار كمّل بحساب Google باش تزامن، ولا دابا لا باش تبقى الداتا فهاد التليفون.",
        ],
        [
            "Set a monthly budget with the pencil. In Plan, open Wallets to enter the cash you started with.",
            "Touchez le crayon pour fixer votre budget mensuel. Dans Plan, ouvrez Portefeuilles et indiquez votre solde initial en espèces.",
            "اضغط على القلم لتحديد ميزانية الشهر. من الخطة افتح المحافظ وأدخل المبلغ النقدي الأولي.",
            "ضغط على القلم باش تحدد ميزانية الشهر. فالخطة، حلّ المحافظ ودخّل الكاش اللي بديتي به.",
        ],
        [
            "Save a purchase in Add expense, then check History. Tap the question mark on any of the four tabs for help.",
            "Enregistrez un achat dans Ajouter puis consultez Historique. Le point d’interrogation de chaque onglet ouvre son aide.",
            "سجّل عملية شراء من إضافة مصروف ثم راجع السجل. اضغط على علامة الاستفهام في أي تبويب لعرض المساعدة.",
            "سجّل شي شرا فزيد مصروف وشوفو فالسجل. ضغط على علامة الاستفهام فكل تبويب باش تلقى الشرح ديالو.",
        ],
    ],
};

pub static BUDGET: Article = Article {
    title: "Monthly budget",
    icon: art::PEN,
    steps: &[
        [
            "Tap the pencil on the budget card or the currency next to the amount.",
            "Touchez le crayon sur le budget ou la devise à côté du montant.",
            "اضغط على القلم في بطاقة الميزانية أو على العملة بجانب المبلغ.",
            "ضغط على القلم فبطاقة الميزانية ولا على العملة حدا المبلغ.",
        ],
        [
            "Enter your monthly limit. Tap the currency, search by name or code such as MAD or USD, then select it.",
            "Saisissez votre plafond mensuel. Touchez la devise, cherchez son nom ou son code, par exemple MAD ou USD, puis sélectionnez-la.",
            "أدخل الحد الشهري. اضغط على العملة وابحث بالاسم أو الرمز مثل MAD أو USD ثم اخترها.",
            "دخّل سقف الشهر. ضغط على العملة وقلّب بالسميّة ولا بالكود بحال MAD ولا USD واختارها.",
        ],
        [
            "Tap Save budget. The currency changes for every month in this profile. Existing amounts stay the same without conversion.",
            "Touchez Enregistrer le budget. La devise change pour tous les mois de ce profil. Les montants existants restent identiques, sans conversion.",
            "اضغط على حفظ الميزانية. تتغير العملة لكل أشهر هذا الملف وتبقى الأرقام كما هي دون تحويل.",
            "ضغط على سجّل الميزانية. العملة كتبدّل فكاع شهور هاد البروفايل والأرقام كتبقى كيف هي بلا تحويل.",
        ],
    ],
};

pub static LANGUAGE: Article = Article {
    title: "Language and theme",
    icon: art::GLOBE,
    steps: &[
        [
            "Tap the globe in the top bar and pick English, Français, العربية or Moroccan Darija.",
            "Touchez le globe en haut et choisissez English, Français, العربية ou Moroccan Darija.",
            "اضغط على رمز الكرة الأرضية في الأعلى واختر English أو Français أو العربية أو Moroccan Darija.",
            "ضغط على الكرة الأرضية الفوق واختار English ولا Français ولا العربية ولا Moroccan Darija.",
        ],
        [
            "Tap the gear to choose Light, Dark or System mode. System follows your phone’s theme.",
            "Touchez la roue dentée et choisissez Clair, Sombre ou Système. Système suit le thème du téléphone.",
            "اضغط على الترس واختر المظهر الفاتح أو الداكن أو مظهر النظام لمتابعة إعدادات الهاتف.",
            "ضغط على الترس واختار الفاتح ولا الغامق ولا النظام باش يتبع التليفون.",
        ],
        [
            "Reopen this guide from the gear. Your language and theme stay on this phone.",
            "Retrouvez ce guide via la roue dentée. La langue et le thème restent sur ce téléphone.",
            "افتح الدليل مجددًا من الترس. تُحفظ اللغة والمظهر على هذا الهاتف.",
            "تقدر ترجع لهاد الدليل من الترس. اللغة والمظهر كيبقاو فهاد التليفون.",
        ],
    ],
};

pub static EXPENSE: Article = Article {
    title: "Add expense",
    icon: art::ADD,
    steps: &[
        [
            "Tap Today and pick a day. Use the arrows for other months. Type the amount or use +5, +10, +20 or +50. Clear resets the amount.",
            "Touchez Aujourd’hui pour changer la date. Saisissez le montant ou utilisez +5, +10, +20 ou +50. Effacer vide le montant.",
            "اضغط على اليوم لتغيير تاريخ الشراء. أدخل المبلغ أو استخدم ‎+5 أو ‎+10 أو ‎+20 أو ‎+50. زر مسح يفرغ المبلغ.",
            "ضغط على اليوم باش تبدّل تاريخ الشرا. كتب المبلغ ولا زيد بـ ‎+5 ولا ‎+10 ولا ‎+20 ولا ‎+50. مسح كيخوي المبلغ.",
        ],
        [
            "Choose a category and add an optional note. Open Details to change wallets, add tags or link a receipt.",
            "Choisissez une catégorie et ajoutez une note si besoin. Ouvrez Détails pour choisir un portefeuille, ajouter des étiquettes ou joindre un reçu.",
            "اختر الفئة وأضف ملاحظة إن أردت. افتح التفاصيل لاختيار المحفظة أو إضافة وسوم أو ربط إيصال.",
            "اختار الصنف وزيد ملاحظة إلا بغيتي. حلّ التفاصيل باش تختار المحفظة ولا تزيد وسوم ولا تربط التوصيل.",
        ],
        [
            "Use All categories to see the full list. Tap Manage to create categories or change their symbols and colours.",
            "Utilisez Toutes les catégories pour afficher la liste complète. Touchez Gérer pour créer une catégorie ou changer ses symboles et sa couleur.",
            "اختر كل الفئات لرؤية القائمة الكاملة. اضغط على إدارة لإنشاء فئات أو تغيير رموزها وألوانها.",
            "اختار كاع الأصناف باش تشوف اللائحة كاملة. ضغط على نظّم باش تصايب صنف ولا تبدّل الرموز واللون.",
        ],
        [
            "Tap Add expense below the note. History groups purchases by the date you picked and shows the time you saved them.",
            "Touchez Enregistrer la dépense. L’historique classe les achats par date choisie et affiche l’heure de saisie.",
            "اضغط على حفظ المصروف. يرتب السجل المشتريات حسب التاريخ المختار ويعرض وقت الحفظ.",
            "ضغط على سجّل المصروف. السجل كيرتّب الشرا على حساب النهار اللي ختاريتي وكيبيّن وقت التسجيل.",
        ],
    ],
};

pub static EDIT_EXPENSE: Article = Article {
    title: "Edit expense",
    icon: art::PEN,
    steps: &[
        [
            "Tap the pencil on the confirmation after saving, or tap a purchase in the daily list or History.",
            "Touchez le crayon sur la confirmation ou touchez un achat dans la liste du jour ou dans l’historique.",
            "اضغط على القلم في رسالة الحفظ أو على المصروف في قائمة اليوم أو السجل.",
            "ضغط على الستيلو فاش كيتسجّل المصروف، ولا على المصروف فلائحة النهار ولا فالسجل.",
        ],
        [
            "Correct the amount or note. Tap the category, date or wallet to change it. You can also edit the subcategory and tags.",
            "Corrigez le montant ou la note. Touchez la catégorie, la date ou le portefeuille pour les modifier. Vous pouvez aussi changer la sous-catégorie et les étiquettes.",
            "صحّح المبلغ أو الملاحظة. اضغط على الفئة أو التاريخ أو المحفظة لتغييرها. يمكنك أيضًا تعديل الفئة الفرعية والوسوم.",
            "صوّب المبلغ ولا الملاحظة. ضغط على الصنف ولا النهار ولا الجزدان باش تبدّلهم. تقدر تبدّل حتى الصنف الفرعي والوسوم.",
        ],
        [
            "Save changes updates the same purchase and keeps the original time and receipt. If you change the date, look under the new day. Cancel discards changes.",
            "Enregistrer conserve l’heure de saisie et le reçu. Si vous changez la date, cherchez l’achat au nouveau jour. Annuler abandonne les modifications.",
            "يحفظ زر حفظ التغييرات وقت التسجيل الأصلي والإيصال. إذا غيّرت التاريخ فابحث عن المصروف في اليوم الجديد. اضغط على إلغاء لتجاهل التغييرات.",
            "سجّل التغييرات باش يبقى نفس المصروف بنفس الوقت والوصل. إلا بدّلتي النهار، قلّب عليه فالنهار الجديد. إلغاء كيخلّي كلشي كيف كان.",
        ],
    ],
};

pub static DETAILS: Article = Article {
    title: "Expense details",
    icon: art::NOTE_ICON,
    steps: &[
        [
            "Below the expense form, tap Details. Pick the wallet you paid from, enter a subcategory and separate tags with commas.",
            "Sous le formulaire, touchez Détails. Choisissez le portefeuille utilisé, précisez la sous-catégorie et séparez les étiquettes par des virgules.",
            "اضغط على التفاصيل أسفل النموذج. اختر محفظة الدفع وأدخل فئة فرعية وافصل الوسوم بفواصل.",
            "تحت الفورمولير ضغط على التفاصيل. اختار المحفظة اللي خلّصتي منها ودخّل صنف فرعي وفرّق الوسوم بفواصل.",
        ],
        [
            "Link a receipt image if needed. Keep the original on this phone. The link does not sync to other devices.",
            "Vous pouvez joindre un reçu. Gardez l’image originale sur ce téléphone. Le lien ne se synchronise pas entre appareils.",
            "يمكنك ربط صورة الإيصال. احتفظ بالأصل على هذا الهاتف، فالرابط لا ينتقل إلى الأجهزة الأخرى.",
            "تقدر تربط تصويرة التوصيل. خلّي الأصل فهاد التليفون حيت الرابط ما كيدوزش لتليفون آخر.",
        ],
        [
            "For a foreign purchase, enter its code, amount and rate. If 1 USD costs 10 DH, enter USD and a rate of 10. Tap Apply, then save the expense.",
            "Pour un achat en devise, indiquez le code, le montant et le taux. Si 1 USD vaut 10 DH, entrez USD et un taux de 10. Appliquez puis enregistrez la dépense.",
            "للشراء بعملة أجنبية أدخل الرمز والمبلغ وسعر الصرف. إذا كان الدولار يساوي 10 دراهم، أدخل USD وسعر 10. اضغط على تطبيق ثم احفظ المصروف.",
            "إلا شريتي بعملة أخرى، دخّل الكود والمبلغ والصرف. إلا كان الدولار بـ 10 دراهم، كتب USD والصرف 10. طبّق وسجّل المصروف.",
        ],
    ],
};

pub static CATEGORIES: Article = Article {
    title: "My categories",
    icon: art::PEN,
    steps: &[
        [
            "Tap Manage beside Category. Type a name, choose symbols and a colour, then tap Create category.",
            "Touchez Gérer à côté de Catégorie. Saisissez un nom, choisissez les symboles et la couleur, puis créez la catégorie.",
            "اضغط على إدارة بجانب الفئة. أدخل الاسم واختر الرموز واللون ثم أنشئ الفئة.",
            "ضغط على نظّم حدا الصنف. كتب السميّة واختار الرموز واللون ومن بعد صايب الصنف.",
        ],
        [
            "Tap a category name to pick up to three symbols. Tap again to deselect, or reset to the automatic symbol. Apply your selection.",
            "Touchez un nom pour choisir jusqu’à trois symboles. Retouchez un symbole pour le retirer ou réinitialisez le choix automatique. Validez.",
            "اضغط على اسم الفئة لاختيار ثلاثة رموز كحد أقصى. اضغط مجددًا لإلغاء التحديد أو أعد الرمز التلقائي ثم طبّق اختيارك.",
            "ضغط على السميّة واختار حتى لثلاثة رموز. عاود ضغط على الرمز باش تحيدو ولا رجّع الرمز التلقائي وطبّق.",
        ],
        [
            "Tap the coloured dot. Drag the hue strip and shade area or type a hex colour, then apply it. A preset swatch applies immediately.",
            "Touchez le point coloré. Faites glisser le doigt sur la bande et la palette, ou entrez un code hexadécimal puis appliquez. Une couleur prédéfinie s’applique aussitôt.",
            "اضغط على النقطة الملونة. حرّك إصبعك على شريط اللون ولوحة الدرجات أو أدخل رمز اللون السداسي ثم طبّقه. اللون الجاهز يُطبّق فورًا.",
            "ضغط على النقطة الملوّنة. جرّ صبعك فالشريط والباليت ولا كتب كود اللون وطبّق. اللون الجاهز كيتطبّق دغيا.",
        ],
        [
            "Tap × to delete an unused category. You can’t remove one used in an expense, the recycle bin, a schedule or a category limit.",
            "Touchez × pour supprimer une catégorie inutilisée. Une dépense, la corbeille, une échéance ou un plafond peuvent empêcher sa suppression.",
            "اضغط على × لحذف فئة غير مستخدمة. لا يمكن حذف فئة مرتبطة بمصروف أو سجل في المحذوفات أو جدول أو حد إنفاق.",
            "ضغط على × باش تمسح صنف ما مستعملش. إلا كان فشي مصروف ولا فالمحذوفات ولا فشي تكرار ولا عندو سقف، ما يمكنش تمسحو.",
        ],
    ],
};

pub static SMART: Article = Article {
    title: "Smart entry",
    icon: art::SMART,
    steps: &[
        [
            "Open Smart entry in Plan or below a new expense. Paste text such as “Taxi 25 MAD”, dictate it or scan a receipt photo.",
            "Ouvrez Saisie rapide dans Plan ou sous une nouvelle dépense. Collez « Taxi 25 MAD », dictez le texte ou scannez un reçu.",
            "افتح الإدخال الذكي من الخطة أو أسفل المصروف الجديد. ألصق نصًا مثل «تاكسي 25 MAD» أو أمْلِه أو امسح صورة الإيصال.",
            "فتح دخّل بسرعة فالخطة ولا تحت المصروف الجديد. لصق نص بحال «طاكسي 25 MAD» ولا قولها بالصوت ولا سكانِي التوصيل.",
        ],
        [
            "Check the suggested text and amount. Scanning works best with printed Latin letters. Voice input uses your phone’s speech service.",
            "Vérifiez le texte et le montant. La lecture fonctionne mieux avec les caractères latins imprimés. La dictée utilise le service vocal du téléphone.",
            "راجع النص والمبلغ. يعمل المسح أفضل مع الحروف اللاتينية المطبوعة. يستخدم الإملاء خدمة الصوت في هاتفك.",
            "راجع النص والمبلغ. السكان كيقرا مزيان الحروف اللاتينية المطبوعة. الصوت كيستعمل الخدمة ديال التليفون.",
        ],
        [
            "Tap Review expense. Correct the date, category and note, then tap Add expense below the note.",
            "Touchez Vérifier la dépense. Corrigez la date, la catégorie et la note, puis enregistrez.",
            "اضغط على مراجعة المصروف. صحّح التاريخ والفئة والملاحظة ثم احفظ المصروف.",
            "ضغط على راجع المصروف. صوّب التاريخ والصنف والملاحظة ومن بعد سجّل المصروف.",
        ],
    ],
};
pub static DASHBOARD: Article = Article {
    title: "Dashboard",
    icon: art::STATS,
    steps: &[
        [
            "Use the month arrows. On the chart choose Cumulative for a running total, Daily for each day or 12 months to compare months.",
            "Changez de mois avec les flèches. Sur le graphique, choisissez le cumul, les dépenses par jour ou la comparaison sur 12 mois.",
            "بدّل الشهر بالسهمين. اختر الرسم التراكمي لمجموع الإنفاق حتى كل يوم، أو اليومي، أو 12 شهرًا للمقارنة.",
            "بدّل الشهر بالسهمين. فالرسم اختار المجموع حتى لكل نهار، ولا الصرف ديال كل نهار، ولا قارن 12 شهر.",
        ],
        [
            "Slide across the chart to read dates and amounts. The dashed red line marks the monthly budget on cumulative and yearly views.",
            "Glissez sur le graphique pour lire les dates et les montants. Les tirets rouges indiquent le budget mensuel sur le cumul et la vue annuelle.",
            "حرّك إصبعك على الرسم لقراءة التواريخ والمبالغ. يحدد الخط الأحمر المتقطع الميزانية الشهرية في العرض التراكمي والسنوي.",
            "جرّ صبعك فوق الرسم باش تشوف النهار والمبلغ. الخط الحمر المقطّع كيبين ميزانية الشهر فالمجموع وفالعرض ديال العام.",
        ],
        [
            "Below the chart, sort by amount, frequency or name. Switch between default colours and your own. Tap a category row to see its purchases in History.",
            "Sous le graphique, modifiez l’ordre ou les couleurs des catégories. Touchez une catégorie pour voir ses achats dans Historique.",
            "أسفل الرسم غيّر ترتيب الفئات أو ألوانها. اضغط على صف فئة لعرض مشترياتها في السجل.",
            "تحت الرسم بدّل الترتيب ولا الألوان. ضغط على السطر ديال الصنف باش تشوف شنو شريتي فالسجل.",
        ],
    ],
};

pub static HISTORY: Article = Article {
    title: "History",
    icon: art::CLOCK,
    steps: &[
        [
            "Select a month. Open Calendar and tap a day, or choose a category to narrow the list.",
            "Choisissez un mois. Ouvrez le calendrier et touchez un jour ou filtrez par catégorie.",
            "اختر الشهر. افتح التقويم واضغط على يوم، أو اختر فئة لتصفية القائمة.",
            "اختار الشهر. حلّ التقويم وضغط على نهار ولا اختار صنف باش تصفّي اللائحة.",
        ],
        [
            "Search by note, category or time such as 09:15. Change the sort order or tap a date to fold that day. Clear filters to see the month again.",
            "Recherchez une note, une catégorie ou une heure comme 09:15. Changez le tri ou touchez une date pour la replier. Effacez les filtres pour revoir le mois.",
            "ابحث بملاحظة أو فئة أو وقت مثل 09:15. غيّر الترتيب أو اضغط على تاريخ لطيّ اليوم. أزل عوامل التصفية لرؤية الشهر كله.",
            "قلّب بالملاحظة ولا الصنف ولا الوقت بحال 09:15. بدّل الترتيب ولا ضغط على التاريخ باش تطوي النهار. حيّد الفيلترات باش تشوف الشهر كامل.",
        ],
        [
            "Tap a purchase or its pencil to edit it. The bin deletes it. Undo last deletion brings it back.",
            "Touchez un achat ou son crayon pour le modifier. La corbeille le supprime. Annuler la suppression le rétablit.",
            "اضغط على المصروف أو القلم لتعديله. تحذفه السلة ويمكنك التراجع عن آخر حذف.",
            "ضغط على المصروف ولا الستيلو باش تصوّبو. السلة كتمسحو وتقدر ترجع آخر مصروف مسحتي.",
        ],
    ],
};

pub static EXPORT: Article = Article {
    title: "PDF and Excel",
    icon: art::NOTE_ICON,
    steps: &[
        [
            "Open Dashboard or History and choose a month. PDF includes that whole month. Excel includes all expenses, even when filters are active.",
            "Ouvrez Aperçu ou Historique et choisissez le mois. Le PDF couvre le mois entier. Excel inclut toutes les dépenses, même avec des filtres.",
            "افتح لوحة التحكم أو السجل واختر الشهر. يشمل PDF الشهر كاملًا ويشمل Excel جميع المصروفات حتى مع وجود فلاتر.",
            "حلّ الخلاصة ولا السجل واختار الشهر. PDF فيه الشهر كامل وExcel فيه كاع المصاريف حتى إلا كانو الفيلترات خدامين.",
        ],
        [
            "Tap the format, choose a folder and save. For a filtered CSV, use Reports in Plan.",
            "Touchez le format, choisissez un dossier et enregistrez. Pour un CSV filtré, ouvrez Rapports dans Plan.",
            "اضغط على الصيغة واختر مجلدًا واحفظ الملف. للحصول على CSV مفلتر، استخدم التقارير في الخطة.",
            "ضغط على النوع، اختار الدوسي وسجّل. إلا بغيتي CSV بالفيلترات سير للتقارير فالخطة.",
        ],
    ],
};

pub static REPORTS: Article = Article {
    title: "Reports",
    icon: art::REPORTS,
    steps: &[
        [
            "In Plan, open Reports. Enter dates as YYYY-MM-DD. Add a keyword, tag, amount range or wallet, then tap Search.",
            "Dans Plan, ouvrez Rapports. Entrez les dates au format AAAA-MM-JJ. Ajoutez un mot, une étiquette, des montants ou un portefeuille puis touchez Rechercher.",
            "افتح التقارير في الخطة. أدخل التواريخ بصيغة YYYY-MM-DD وحدد كلمة أو وسمًا أو نطاق مبلغ أو محفظة ثم اضغط على بحث.",
            "فتح التقارير فالخطة. كتب التاريخ بحال 2027-01-15 وزيد كلمة ولا وسم ولا مبلغ ولا محفظة وضغط على قلّب.",
        ],
        [
            "Or type a question such as “How much on transport last month?” and tap Find spending. Check the suggested filters.",
            "Ou saisissez « Combien en transport le mois dernier ? » et touchez Analyser la demande. Vérifiez les filtres proposés.",
            "أو اكتب «كم أنفقت على النقل الشهر الماضي؟» واضغط على بحث في الإنفاق. راجع الفلاتر المقترحة.",
            "ولا كتب «شحال صرفت فالنقل الشهر اللي فات؟» وضغط على قلّب فالمصاريف. راجع الفيلترات المقترحة.",
        ],
        [
            "Review the total and matching expenses. Scroll down to share a summary or export CSV.",
            "Vérifiez le total et les dépenses trouvées. Descendez pour partager le résumé ou exporter en CSV.",
            "راجع الإجمالي والمصروفات المطابقة. مرّر لأسفل لمشاركة ملخص أو تصدير CSV.",
            "راجع المجموع والمصاريف اللي لقيتي. هبط لتحت باش تشارك الملخص ولا تخرّج CSV.",
        ],
        [
            "To load an expense file, scroll to Import CSV below the filters. Open the Import CSV topic for column names and preview instructions.",
            "Pour charger des dépenses, descendez jusqu’à Importer un CSV. Consultez le sujet du même nom pour les colonnes et la vérification du fichier.",
            "لتحميل المصروفات مرّر إلى استيراد CSV تحت الفلاتر. راجع موضوع استيراد CSV لأسماء الأعمدة وخطوات المعاينة.",
            "باش تدخّل المصاريف هبط لدخّل CSV تحت الفيلترات. شوف موضوع دخّل CSV باش تعرف سميات الخانات وكيفاش تراجع الملف.",
        ],
    ],
};

pub static IMPORT: Article = Article {
    title: "Import CSV",
    icon: art::NOTE_ICON,
    steps: &[
        [
            "Prepare a UTF-8 CSV with Date and Amount columns. Category and Description are optional. Use dates like 2027-01-15.",
            "Préparez un CSV en UTF-8 avec Date et Montant. Catégorie et Description sont facultatives. Utilisez une date comme 2027-01-15.",
            "جهّز ملف CSV بترميز UTF-8 وعمودَي Date وAmount. عمودا Category وDescription اختياريان. استخدم تاريخًا مثل 2027-01-15.",
            "وجد CSV بترميز UTF-8 فيه Date وAmount. تقدر تزيد Category وDescription. كتب التاريخ بحال 2027-01-15.",
        ],
        [
            "Save a backup first. In Plan, open Reports, scroll to Import CSV and choose your file.",
            "Sauvegardez d’abord vos données. Dans Plan, ouvrez Rapports, descendez jusqu’à Importer un CSV et choisissez le fichier.",
            "احفظ نسخة احتياطية أولًا. من الخطة افتح التقارير ومرّر إلى استيراد CSV ثم اختر الملف.",
            "دير نسخة احتياطية اللول. فالخطة حلّ التقارير وهبط لدخّل CSV واختار الملف.",
        ],
        [
            "Every row counts as an expense. Exclude income and unwanted rows, check the total and confirm the import.",
            "Chaque ligne compte comme dépense. Excluez les revenus et les lignes inutiles, vérifiez le total et confirmez l’import.",
            "يُحسب كل صف كمصروف. استبعد الدخل والصفوف غير المرغوبة وراجع الإجمالي ثم أكّد الاستيراد.",
            "كل سطر كيتحسب مصروف. حيّد المداخيل والسطور اللي ما بغيتيش وراجع المجموع وعاد أكّد.",
        ],
    ],
};

pub static PLAN: Article = Article {
    title: "Plan",
    icon: art::CAL,
    steps: &[
        [
            "Start with Wallets, then add income. Wallet balance adds up all wallets across months. Net worth also includes loans and debts.",
            "Commencez par Portefeuilles puis ajoutez un revenu. Le solde regroupe tous les portefeuilles sur tous les mois. Le patrimoine net tient compte des prêts et dettes.",
            "ابدأ بالمحافظ ثم أضف الدخل. يجمع الرصيد كل المحافظ عبر جميع الأشهر. ويأخذ صافي الثروة القروض والديون في الحسبان.",
            "بدا بالمحافظ وزيد المداخيل. الرصيد كيجمع المحافظ ديال كاع الشهور. الصافي كيحسب حتى السلف والكريديات.",
        ],
        [
            "Safe to spend estimates what is left after your budget, wallet funds, goals and upcoming bills this month. It uses only your entries.",
            "Le montant disponible tient compte du budget, des soldes, des objectifs et des factures à venir ce mois-ci. Il dépend de vos saisies.",
            "يقدّر المبلغ المتاح للإنفاق من الميزانية والأرصدة والأهداف وفواتير الشهر القادمة حسب ما سجلته.",
            "المبلغ اللي تقدر تصرف كيتحسب بالميزانية والرصيد والأهداف وفواتير هاد الشهر، غير على حساب داكشي اللي دخّلتي.",
        ],
        [
            "Scroll down to see all tools. Open one and tap its question mark for instructions. Save before closing the window.",
            "Faites défiler pour voir les outils. Ouvrez-en un puis touchez le point d’interrogation pour voir les étapes. Enregistrez avant de fermer.",
            "مرّر لرؤية الأدوات. افتح أداة واضغط على علامة الاستفهام لمعرفة الخطوات. احفظ قبل إغلاق النافذة.",
            "هبط باش تشوف الأدوات. حلّ شي وحدة وضغط على علامة الاستفهام للشرح. سجّل قبل ما تسدّ.",
        ],
    ],
};

pub static WALLETS: Article = Article {
    title: "Wallets",
    icon: art::WALLET,
    steps: &[
        [
            "In Plan, open Wallets. Choose Cash to set its starting balance or New wallet to name another account.",
            "Dans Plan, ouvrez Portefeuilles. Choisissez Espèces pour définir le solde initial ou Nouveau pour nommer un autre portefeuille.",
            "افتح المحافظ في الخطة. اختر النقد لضبط رصيده الأولي أو محفظة جديدة لتسمية حساب آخر.",
            "حلّ المحافظ فالخطة. اختار الكاش باش تضبط الرصيد اللول ولا محفظة جديدة وسمّيها.",
        ],
        [
            "Enter the balance from before your first recorded purchase and tap Save. Older purchases are already counted in Cash.",
            "Entrez le solde avant le premier achat enregistré puis validez. Les anciens achats sont déjà déduits des espèces.",
            "أدخل الرصيد قبل أول شراء مسجّل ثم احفظ. المشتريات السابقة محسوبة بالفعل في النقد.",
            "دخّل الرصيد اللي كان قبل أول شرا مسجّل وسجّل. الشرا القديم محسوب ديجا فالكاش.",
        ],
        [
            "Tap a wallet’s balance to use it for the next expense.",
            "Touchez le solde d’un portefeuille pour l’utiliser lors du prochain achat.",
            "اضغط على رصيد محفظة لاستخدامها للمصروف التالي.",
            "ضغط على رصيد المحفظة باش تستعملها فالمصروف الجاي.",
        ],
    ],
};
pub static INCOME: Article = Article {
    title: "Add income",
    icon: art::INCOME,
    steps: &[
        [
            "In Plan, tap Add income. Enter the source, amount and date.",
            "Dans Plan, touchez Ajouter un revenu. Indiquez la source, le montant et la date.",
            "من الخطة اضغط على إضافة دخل وأدخل المصدر والمبلغ والتاريخ.",
            "فالخطة ضغط على زيد مدخول ودخّل المصدر والمبلغ والتاريخ.",
        ],
        [
            "Choose the receiving wallet and save. For a regular salary, use Bills & repeats and avoid entering it twice.",
            "Choisissez le portefeuille qui reçoit l’argent et enregistrez. Pour un salaire récurrent, passez par Échéances et évitez la double saisie.",
            "اختر محفظة الاستلام واحفظ. للراتب المتكرر استخدم الفواتير والتكرار وتجنب تسجيله مرتين.",
            "اختار المحفظة اللي غادي يدخل ليها المبلغ وسجّل. للشهرية المتكررة استعمل الفواتير والتكرار باش ما تسجّلهاش جوج مرات.",
        ],
    ],
};

pub static TRANSFER: Article = Article {
    title: "Transfer",
    icon: art::TRANSFER,
    steps: &[
        [
            "Create a second wallet first. Open Transfer in Plan and enter the amount and date.",
            "Créez d’abord un deuxième portefeuille. Dans Plan, ouvrez Transfert et entrez le montant et la date.",
            "أنشئ محفظة ثانية أولًا. افتح التحويل في الخطة وأدخل المبلغ والتاريخ.",
            "صايب محفظة ثانية اللول. فالخطة ضغط على حوّل ودخّل المبلغ والتاريخ.",
        ],
        [
            "Choose the source wallet, then a different destination. Save to move the balance without adding an expense.",
            "Choisissez le portefeuille de départ puis une autre destination. Enregistrez pour déplacer le solde sans créer de dépense.",
            "اختر محفظة المصدر ثم محفظة وجهة مختلفة. احفظ لنقل الرصيد دون إضافة مصروف.",
            "اختار منين تخرج الفلوس وفين غادي تمشي وسجّل. التحويل ما كيتحسبش مصروف.",
        ],
    ],
};

pub static LIMITS: Article = Article {
    title: "Envelopes",
    icon: art::GAUGE,
    steps: &[
        [
            "Open Envelopes in Plan, enter a monthly limit and select the category. Tap Save. Save zero to remove that limit.",
            "Dans Plan, ouvrez Enveloppes, saisissez le plafond mensuel et choisissez la catégorie. Enregistrez. Un montant de zéro retire le plafond.",
            "افتح المظاريف من الخطة وأدخل حدًا شهريًا واختر الفئة ثم احفظ. لحذف الحد احفظ صفرًا.",
            "حلّ الظروف فالخطة ودخّل سقف الشهر واختار الصنف وسجّل. سجّل صفر باش تحيّد السقف.",
        ],
        [
            "Check each bar against its limit. Rollover adds unused base budget from the previous month if it had expenses. It does not add up across months.",
            "Comparez les barres aux plafonds. Reporter le solde ajoute le reste du budget de base du mois précédent s’il y a eu des dépenses, sans cumul.",
            "قارن الأشرطة بالحدود. يضيف الترحيل المتبقي من الميزانية الأساسية للشهر السابق إن كانت فيه مصروفات، دون تراكم.",
            "شوف كل شريط مع السقف ديالو. دوز الباقي كيزيد اللي بقى من ميزانية الشهر اللي فات إلا كانت فيه مصاريف، بلا تراكم.",
        ],
    ],
};

pub static GOALS: Article = Article {
    title: "Goals",
    icon: art::TARGET,
    steps: &[
        [
            "Open Goals in Plan. Pick a goal type, give it a name and enter your target, current savings and date. Daret also lets you list participants.",
            "Dans Plan, ouvrez Objectifs. Choisissez le type et saisissez le nom, la cible, l’épargne et la date. Pour Daret, ajoutez les participants.",
            "افتح الأهداف من الخطة. اختر النوع وأدخل الاسم والمبلغ المستهدف والمدخرات والتاريخ. يمكنك إدراج المشاركين في جمعية الادخار.",
            "حلّ الأهداف فالخطة. اختار النوع ودخّل السميّة والهدف وشحال جمّعتي والتاريخ. فدارت تقدر تزيد المشاركين.",
        ],
        [
            "Save, then enter a contribution amount above your goals. Tap Deposit or Withdraw on the right goal. This changes the reserve without moving cash.",
            "Enregistrez puis entrez le montant au-dessus des objectifs. Touchez Ajouter ou Retirer sur l’objectif voulu. La réserve change sans transfert d’argent.",
            "احفظ ثم أدخل المبلغ أعلى الأهداف. اضغط على إيداع أو سحب عند الهدف المقصود. يتغير الاحتياطي دون تحريك النقد.",
            "سجّل ودخّل المبلغ فوق الأهداف. ضغط على زيد ولا نقص فالهدف اللي بغيتي. كيتبدّل الاحتياطي بلا ما يتحرّك الكاش.",
        ],
    ],
};

pub static DEBTS: Article = Article {
    title: "Debts",
    icon: art::DEBTS,
    steps: &[
        [
            "Open Debts in Plan. Choose Borrowed if you received money or Lent if you gave it. Enter the person, amount, date and wallet, then save.",
            "Dans Plan, ouvrez Dettes. Choisissez Emprunt si vous avez reçu l’argent ou Prêt si vous l’avez avancé. Saisissez la personne, le montant, la date et le portefeuille puis validez.",
            "افتح الديون في الخطة. اختر اقترضت إذا استلمت المال أو أقرضت إذا أعطيته. أدخل الشخص والمبلغ والتاريخ والمحفظة ثم احفظ.",
            "فتح الكريديات فالخطة. اختار واش تسلّفتي ولا سلّفتي. دخّل السميّة والمبلغ والتاريخ والمحفظة وسجّل.",
        ],
        [
            "Use the same name for each payment. Choose Repaid when you pay someone or Collected when they pay you.",
            "Gardez le même nom à chaque paiement. Choisissez Remboursé quand vous payez ou Récupéré quand on vous rembourse.",
            "استخدم الاسم نفسه لكل دفعة. اختر سددت عندما تدفع أو استرددت عندما تستلم المبلغ.",
            "كتب نفس السميّة فكل دفعة. اختار خلّصت ملي تردّ الفلوس ولا رجّعت فلوسي ملي يردّوها ليك.",
        ],
    ],
};

pub static BILLS: Article = Article {
    title: "Bills & repeats",
    icon: art::BILLS,
    steps: &[
        [
            "Open Bills & repeats in Plan. Choose a type, enter a name, amount and first date. Set the frequency, wallet and category where shown.",
            "Dans Plan, ouvrez Échéances. Choisissez le type, indiquez le nom, le montant et la première date. Réglez la fréquence, le portefeuille et la catégorie si proposés.",
            "افتح الفواتير والتكرار في الخطة. اختر النوع وأدخل الاسم والمبلغ وأول تاريخ. حدّد التكرار والمحفظة والفئة عند ظهورها.",
            "حلّ الفواتير والتكرار فالخطة. اختار النوع وكتب السميّة والمبلغ والتاريخ اللول. حدّد التكرار والمحفظة والصنف إلا بانو.",
        ],
        [
            "For instalments enter the payment count. Save once. Due expenses, salaries, subscriptions and instalments post automatically when you save or open the app.",
            "Pour un paiement échelonné, précisez le nombre de versements. Enregistrez une fois. Dépenses, salaires, abonnements et versements échus sont inscrits à la sauvegarde ou à l’ouverture.",
            "للأقساط أدخل عدد الدفعات واحفظ مرة واحدة. تُسجّل المصروفات والرواتب والاشتراكات والأقساط المستحقة تلقائيًا عند الحفظ أو فتح التطبيق.",
            "فالتقسيط كتب عدد الدفعات وسجّل مرة وحدة. المصاريف والشهريات والاشتراكات والأقساط اللي وصل وقتها كيتسجلو بوحدهم ملي كتسجّل ولا كتحل التطبيق.",
        ],
        [
            "For bills and trials, tap Mark paid only after payment. Stop repeating ends the schedule in the app. Cancel subscriptions with the provider separately.",
            "Pour une facture ou un essai, touchez Marquer comme payé après paiement. Arrêter la répétition ne résilie pas l’abonnement auprès du fournisseur.",
            "للفواتير والتجارب اضغط على تسجيل الدفع بعد السداد فقط. إيقاف التكرار يوقف الجدول في التطبيق. ألغِ الاشتراك لدى المزوّد بشكل منفصل.",
            "فالفواتير والتجارب ضغط على تخلّصات غير من بعد الخلاص. توقيف التكرار كيحبس الجدول فالتطبيق. لغِي الاشتراك عند الشركة بوحدها.",
        ],
    ],
};

pub static CALENDAR: Article = Article {
    title: "Cash calendar",
    icon: art::CAL,
    steps: &[
        [
            "In Plan, open Cash calendar. Change months with the arrows. Darker dates show higher spending.",
            "Dans Plan, ouvrez Calendrier. Changez de mois avec les flèches. Les cases foncées signalent les dépenses les plus élevées.",
            "افتح تقويم الأموال من الخطة. غيّر الشهر بالسهمين. الأيام الأغمق تدل على إنفاق أكبر.",
            "حلّ التقويم فالخطة وبدّل الشهر بالسهمين. النهارات الغامقين فيهم الصرف كثر.",
        ],
        [
            "Tap a day for its total and purchases. Scroll to Upcoming to see scheduled items in that month.",
            "Touchez un jour pour voir le total et les achats. Descendez pour consulter les échéances du mois.",
            "اضغط على يوم لرؤية مجموعه ومشترياته. مرّر لأسفل للاطلاع على المواعيد المجدولة لهذا الشهر.",
            "ضغط على نهار باش تشوف المجموع والشرا. هبط لتحت باش تشوف المواعيد اللي جاية فداك الشهر.",
        ],
    ],
};
pub static INSIGHTS: Article = Article {
    title: "Insights",
    icon: art::INSIGHTS,
    steps: &[
        [
            "Open Insights in Plan. Use the arrows to compare monthly totals, the annual total and the projection based on daily spending.",
            "Dans Plan, ouvrez Analyse. Avec les flèches, comparez les totaux mensuels, le cumul annuel et la projection fondée sur le rythme quotidien.",
            "افتح التحليلات في الخطة. بدّل الشهر بالسهمين لمقارنة المجاميع الشهرية والسنوية والتوقع المبني على الإنفاق اليومي.",
            "فتح تحليلات فالخطة وبدّل الشهر بالسهمين. قارن مجموع الشهر والعام والتوقّع على حساب الصرف اليومي.",
        ],
        [
            "A score of 100 means the projection fits the budget. Review unusual amounts and possible repeats in History before correcting anything.",
            "Une note de 100 indique que la projection respecte le budget. Vérifiez les montants inhabituels et les répétitions possibles dans Historique avant toute correction.",
            "تعني درجة 100 أن التوقع ضمن الميزانية. راجع المبالغ غير العادية والعمليات المتكررة المحتملة في السجل قبل أي تصحيح.",
            "إلا كانت النقطة 100 راه التوقّع داخل الميزانية. شوف المبالغ الغريبة والشرا اللي يقدر يكون تعاود فالسجل قبل ما تصوّب شي حاجة.",
        ],
    ],
};

pub static TRASH: Article = Article {
    title: "Recycle bin",
    icon: art::BIN,
    steps: &[
        [
            "Open Recycle bin in Plan and check the date, category and amount. Tap Restore expense to return a purchase to History.",
            "Dans Plan, ouvrez Corbeille et vérifiez la date, la catégorie et le montant. Touchez Restaurer la dépense pour la remettre dans Historique.",
            "افتح المحذوفات في الخطة وتحقق من التاريخ والفئة والمبلغ. اضغط على استعادة المصروف لإعادته للسجل.",
            "فالخطة حلّ المحذوفات وشوف التاريخ والصنف والمبلغ. ضغط على رجّع المصروف باش يرجع للسجل.",
        ],
        [
            "To discard it, tap Remove and confirm. Earlier backups may still contain it.",
            "Pour l’effacer, touchez Supprimer et confirmez. Les anciennes sauvegardes peuvent encore contenir cet achat.",
            "للتخلص منه اضغط على حذف وأكّد. قد يظل في النسخ الاحتياطية القديمة.",
            "باش تمسحو ضغط على مسح وأكّد. يقدر يبقى فالنسخ القديمة.",
        ],
    ],
};

pub static DRIVE: Article = Article {
    title: "Backup & sync",
    icon: art::CLOUD,
    steps: &[
        [
            "Tap Backup or the sync status at the top. Connect your Google account and allow Drive access. If asked, choose Copy and sync to include offline records.",
            "En haut, touchez Sauvegarde ou l’état de synchronisation. Connectez votre compte Google et autorisez Drive. Si proposé, choisissez Copier et synchroniser pour inclure les données hors ligne.",
            "اضغط على النسخ الاحتياطي أو حالة المزامنة بالأعلى. اربط حساب Google واسمح بالوصول إلى Drive. اختر النسخ والمزامنة عند سؤالك لتضمين السجلات المحلية.",
            "ضغط على النسخة ولا حالة المزامنة الفوق. ربط حساب Google وسمح لـ Drive. إلا تسولتي اختار نسخ وزامن باش تزيد الداتا المحلية.",
        ],
        [
            "Tap Sync now and wait for Synced. To restore your data on a new phone, sign in with the same Google account.",
            "Touchez Synchroniser et attendez « À jour ». Sur un autre téléphone, utilisez le même compte Google. En cas de conflit, comparez les copies avant de choisir le téléphone ou Drive.",
            "اضغط على مزامنة الآن وانتظر ظهور متزامن. استخدم حساب Google نفسه على الهاتف الآخر. إن اختلفت النسختان فقارنهما قبل اختيار الهاتف أو Drive.",
            "ضغط على زامن دابا وتسنى حتى يبان تزامن. فالتليفون الآخر استعمل نفس حساب Google. إلا كان اختلاف قارن النسختين قبل ما تختار التليفون ولا Drive.",
        ],
        [
            "If copies conflict, compare them. Use this phone keeps the local copy. Use Drive restores the cloud copy. Cancel if you’re unsure which records to replace.",
            "En cas de conflit, comparez les copies. Sur ce téléphone conserve la copie locale. Sur Drive restaure la copie en ligne. En cas de doute, annulez.",
            "عند التعارض قارن النسختين. اختر نسخة هذا الهاتف للاحتفاظ بالمحلية أو نسخة Drive لاستعادة السحابية. ألغِ العملية إن لم تكن متأكدًا.",
            "إلا كان اختلاف قارن النسختين. نسخة التليفون كتخلي اللي فالتليفون ونسخة Drive كترجّع اللي فالسحابة. إلا ما كنتيش متأكّد لغِي العملية.",
        ],
        [
            "Sync before signing out. Signing out returns to separate offline records. Each Google account has its own profile.",
            "Synchronisez avant de vous déconnecter. Vous retrouvez alors les données hors ligne. Chaque compte Google a son propre profil.",
            "زامن قبل تسجيل الخروج. بعد الخروج تظهر السجلات المحلية المنفصلة. لكل حساب Google ملفه الخاص.",
            "زامن قبل ما تخرج من الحساب. ملي كتخرج كترجع للداتا المحلية. كل حساب Google عندو البروفايل ديالو.",
        ],
    ],
};

pub static LOCAL: Article = Article {
    title: "Local backup",
    icon: art::NOTE_ICON,
    steps: &[
        [
            "Tap Backup or the sync status, then Save JSON backup. Choose a private folder. This file includes amounts and notes in readable form.",
            "Touchez l’état de sauvegarde puis Sauvegarder en JSON. Choisissez un dossier privé. Le fichier contient les montants et les notes en clair.",
            "اضغط على حالة النسخ ثم حفظ نسخة بصيغة JSON. اختر مجلدًا خاصًا لأن المبالغ والملاحظات قابلة للقراءة.",
            "ضغط على حالة النسخة ومن بعد سجّل نسخة JSON. اختار دوسي خاص حيت المبالغ والملاحظات كيتقراو فالملف.",
        ],
        [
            "To recover data, first save your current profile separately. Tap Restore backup, choose the JSON file and check the expense count.",
            "Avant une restauration, sauvegardez le profil actuel séparément. Touchez Restaurer une sauvegarde, choisissez le fichier JSON et vérifiez le nombre de dépenses.",
            "قبل الاستعادة احفظ ملفك الحالي بشكل منفصل. اضغط على استعادة نسخة احتياطية واختر ملف JSON وتحقق من عدد المصروفات.",
            "قبل ما ترجع البيانات دير نسخة بوحدها من البروفايل الحالي. ضغط على رجّع النسخة الاحتياطية، اختار JSON وراجع عدد المصاريف.",
        ],
        [
            "Confirm only if you want to replace this profile. The restored data can sync to Drive. Keep receipt images separately.",
            "Confirmez uniquement pour remplacer ce profil. La copie restaurée peut se synchroniser avec Drive. Gardez les images des reçus séparément.",
            "أكّد فقط إن أردت استبدال هذا الملف. قد تتم مزامنة البيانات المستعادة مع Drive. احتفظ بصور الإيصالات بشكل منفصل.",
            "أكّد غير إلا بغيتي تبدّل هاد البروفايل. البيانات اللي رجّعتي تقدر تزامن مع Drive. خزن تصاور التواصيل بوحدهم.",
        ],
    ],
};

pub static VERSIONS: Article = Article {
    title: "Backup history",
    icon: art::CLOCK,
    steps: &[
        [
            "Save a separate backup of your current records. In Plan, open Backup history to see up to three earlier local saves.",
            "Sauvegardez vos données actuelles à part. Dans Plan, ouvrez Sauvegardes pour voir jusqu’à trois versions locales précédentes.",
            "احفظ نسخة منفصلة من سجلاتك الحالية. افتح النسخ السابقة في الخطة لعرض آخر ثلاث نسخ محلية متاحة.",
            "خزن الداتا الحالية فنسخة بوحدها. فالخطة حلّ النسخ القديمة باش تشوف حتى لثلاثة ديال النسخ المحلية.",
        ],
        [
            "Choose the right copy and tap Confirm restore. It replaces this profile and may sync to Drive.",
            "Choisissez la bonne version et touchez Confirmer la restauration. Elle remplace ce profil et peut se synchroniser avec Drive.",
            "اختر النسخة الصحيحة واضغط على تأكيد الاستعادة. ستحل محل الملف الحالي وقد تتزامن مع Drive.",
            "اختار النسخة الصحيحة وضغط على أكّد الاسترجاع. غادي تعوّض هاد البروفايل وتقدر تزامن مع Drive.",
        ],
    ],
};

pub static ENCRYPTED: Article = Article {
    title: "Encrypted backup",
    icon: art::NOTE_ICON,
    steps: &[
        [
            "In Plan, open Privacy & tools. Under Encrypted backup, enter a password of at least 10 characters, tap Save encrypted file and choose a folder.",
            "Dans Plan, ouvrez Confidentialité. Sous Sauvegarde chiffrée, entrez au moins 10 caractères comme mot de passe, touchez Enregistrer le fichier chiffré et choisissez un dossier.",
            "افتح الخصوصية والأدوات في الخطة. ضمن النسخة المشفرة أدخل كلمة مرور من 10 أحرف على الأقل واضغط على حفظ ملف مشفر واختر مجلدًا.",
            "فالخطة حلّ الخصوصية والأدوات. فالنسخة المشفرة كتب كود فيه على الأقل 10 حروف، ضغط على سجّل ملف مشفر واختار الدوسي.",
        ],
        [
            "Keep the password separately. It protects only this .mex file. Without that password the app cannot open it.",
            "Gardez le mot de passe à part. Il protège uniquement ce fichier .mex. Sans lui, l’application ne peut pas l’ouvrir.",
            "احتفظ بكلمة المرور بشكل منفصل. تحمي ملف ‎.mex هذا فقط ولا يمكن فتحه من دونها.",
            "حافظ على الكود بوحدو. كيحمي غير هاد الملف ‎.mex وما تقدرش تحلو بلا بيه.",
        ],
        [
            "To restore, enter the same password, tap Open encrypted file and pick the file. Check the backup before replacing your profile.",
            "Pour restaurer, entrez le même mot de passe, touchez Ouvrir un fichier chiffré puis sélectionnez le fichier. Vérifiez la copie avant de remplacer votre profil.",
            "للاستعادة أدخل كلمة المرور نفسها واضغط على فتح ملف مشفر وحدّد الملف. راجع النسخة قبل استبدال بياناتك.",
            "باش ترجع النسخة كتب نفس الكود وضغط على حل ملف مشفر واختار الملف. راجع النسخة قبل ما تبدّل البروفايل.",
        ],
    ],
};

pub static SHARING: Article = Article {
    title: "Activity sharing",
    icon: art::CLOUD,
    steps: &[
        [
            "While signed in, open the sync status and select Activity sharing if available. Turn it on only if you want to contribute to activity counts.",
            "Une fois connecté, touchez l’état de synchronisation puis Partage d’activité si disponible. Activez-le pour contribuer au décompte des comptes actifs.",
            "بعد تسجيل الدخول افتح حالة المزامنة واختر مشاركة النشاط إن توفرت. فعّلها فقط إن أردت المساهمة في إحصاء النشاط.",
            "ملي تدخل للحساب حلّ حالة المزامنة واختار مشاركة النشاط إلا كانت. شعلها غير إلا بغيتي تشارك فحساب النشاط.",
        ],
        [
            "The app sends a coded account ID while open. Turn off and remove stops check-ins on this phone and requests deletion. Repeat on your other devices.",
            "L’application ouverte envoie un identifiant codé. Désactivez le partage et demandez l’effacement sur chaque téléphone utilisé.",
            "يرسل التطبيق معرّفًا مرمّزًا أثناء الاستخدام. أوقف المشاركة واطلب حذف البيانات على هذا الهاتف وكرر ذلك على أجهزتك الأخرى.",
            "التطبيق كيصيفط رمز ديال الحساب ملي كيكون محلول. طفي المشاركة وطلب المسح فهاد التليفون وعاودها فالأجهزة الأخرى.",
        ],
    ],
};
pub static OWNER: Article = Article {
    title: "Owner dashboard",
    icon: art::STATS,
    steps: &[
        [
            "In Backup & sync, open Owner dashboard. Enter the private setup key on your device and refresh totals.",
            "Dans Sauvegarde et synchro, ouvrez Espace propriétaire. Entrez la clé privée de configuration sur votre appareil puis actualisez les totaux.",
            "من النسخ والمزامنة افتح لوحة المالك وأدخل مفتاح الإعداد الخاص على جهازك ثم حدّث المجاميع.",
            "فالنسخ والمزامنة حلّ لوحة مول التطبيق ودخّل مفتاح الإعداد الخاص فالجهاز ديالك وجدّد الأرقام.",
        ],
        [
            "Active accounts count participants only. Downloads include repeats. Use Forget setup key to remove access on this phone.",
            "Seuls les comptes participants sont comptés. Les téléchargements incluent les répétitions. Touchez Oublier la clé pour retirer l’accès sur ce téléphone.",
            "تُحتسب الحسابات المشاركة فقط والتنزيلات تشمل التكرار. استخدم نسيان مفتاح الإعداد لإزالة الوصول من هذا الهاتف.",
            "كيتحسبو غير الحسابات المشاركة. التحميلات فيها حتى اللي تعاودو. ضغط على حيّد مفتاح الإعداد باش تحيد الولوج من هاد التليفون.",
        ],
    ],
};

pub static PRIVACY: Article = Article {
    title: "Privacy & tools",
    icon: art::SETTINGS,
    steps: &[
        [
            "In Plan, open Privacy & tools. Enable app lock to require phone authentication. Hide amounts masks totals, but fields, notes and exports may still show numbers.",
            "Dans Plan, ouvrez Confidentialité. Activez le verrouillage pour exiger l’authentification. Masquer les montants cache les totaux. Champs, notes et exports peuvent conserver des chiffres.",
            "افتح الخصوصية والأدوات في الخطة. فعّل قفل التطبيق لطلب مصادقة الهاتف. إخفاء المبالغ يحجب المجاميع وقد تبقى الأرقام ظاهرة في الحقول والملاحظات والصادرات.",
            "فالخطة حلّ الخصوصية والأدوات. شعل قفل التطبيق باش يطلب التحقق ديال التليفون. خبّي المبالغ كيخبي المجاميع، ولكن الأرقام تقدر تبقى فالخانات والملاحظات والملفات.",
        ],
        [
            "Tap Daily bill reminders and allow notifications. If prompted, tap the reminder option again after granting permission.",
            "Touchez Rappels de factures et autorisez les notifications. Si demandé, retouchez l’option après l’autorisation.",
            "اضغط على تذكير يومي بالفواتير واسمح بالإشعارات. إن طُلب منك اضغط على الخيار مجددًا بعد منح الإذن.",
            "ضغط على تفكير يومي بالفواتير وسمح بالإشعارات. إلا طلب منك عاود ضغط من بعد ما تعطي الإذن.",
        ],
        [
            "Scroll past Encrypted backup. Tap dashboard rows to show or hide them. Device colours uses your phone’s palette when available.",
            "Sous Sauvegarde chiffrée, touchez les lignes de l’aperçu à afficher ou masquer. Couleurs de l’appareil utilise la palette du téléphone si disponible.",
            "أسفل النسخة المشفرة اضغط على صفوف لوحة التحكم لإظهارها أو إخفائها. استخدم ألوان الجهاز لاعتماد لوحة الهاتف إن توفرت.",
            "هبط تحت النسخة المشفرة وضغط على السطور ديال الخلاصة باش تبيّنهم ولا تخبّيهم. ألوان الجهاز كتاخد ألوان التليفون إلا كانت متوفرة.",
        ],
    ],
};

pub static SHORTCUTS: Article = Article {
    title: "Shortcuts and widget",
    icon: art::ADD,
    steps: &[
        [
            "Long-press the My Expenses icon on your home screen to see Android shortcuts, then choose an action such as Add income.",
            "Appuyez longuement sur l’icône My Expenses de l’écran d’accueil pour afficher les raccourcis, puis choisissez une action comme Ajouter un revenu.",
            "اضغط مطولًا على أيقونة My Expenses في الشاشة الرئيسية ثم اختر اختصارًا مثل إضافة دخل.",
            "ضغط مطوّل على أيقونة My Expenses فالشاشة الرئيسية واختار اختصار بحال زيد مدخول.",
        ],
        [
            "Use your home screen’s widget picker to add the balance widget. App lock or Hide amounts hides the widget total.",
            "Ajoutez le widget de solde depuis le sélecteur de widgets de l’écran d’accueil. Le verrouillage ou le masquage des montants cache son total.",
            "أضف أداة الرصيد من قائمة أدوات الشاشة الرئيسية. يُحجب المجموع عند قفل التطبيق أو إخفاء المبالغ.",
            "زيد ويدجت الرصيد من لائحة الويدجت فالشاشة الرئيسية. القفل ولا إخفاء المبالغ كيخبي المجموع ديالو.",
        ],
        [
            "For faster entry, edit Android Quick Settings and add the My Expenses tile.",
            "Pour une saisie rapide, modifiez les réglages rapides Android et ajoutez la tuile My Expenses.",
            "للوصول السريع عدّل الإعدادات السريعة في Android وأضف مربّع My Expenses.",
            "باش تسجّل دغيا، بدّل الإعدادات السريعة ديال Android وزيد فيها My Expenses.",
        ],
    ],
};

pub static UPDATES: Article = Article {
    title: "App updates",
    icon: art::CLOUD,
    steps: &[
        [
            "Tap the gear, open App updates and check for updates. You can also enable notifications to hear about new releases.",
            "Touchez la roue dentée puis Mises à jour et lancez la recherche. Vous pouvez activer les notifications de nouvelles versions.",
            "اضغط على الترس وافتح تحديثات التطبيق وابحث عن تحديثات. يمكنك تفعيل الإشعارات لمعرفة الإصدارات الجديدة.",
            "ضغط على الترس وحلّ تحديثات التطبيق وقلّب على تحديث. تقدر تشعل الإشعارات باش تعرف بالجديد.",
        ],
        [
            "Save a backup first. Tap Download update, or choose Not now to stay on your version. Wait for the APK check to finish.",
            "Sauvegardez vos données. Touchez Télécharger la mise à jour ou choisissez Plus tard. Attendez la vérification de l’APK.",
            "احفظ نسخة احتياطية أولًا. اضغط على تنزيل التحديث أو أجّله للبقاء على نسختك. انتظر اكتمال التحقق من ملف APK.",
            "دير نسخة احتياطية اللول. ضغط على حمّل التحديث ولا خليه من بعد. تسنّى حتى يسالي التحقق من APK.",
        ],
        [
            "Tap Install update and confirm in Android. Keep the existing app installed to retain your local profiles.",
            "Touchez Installer la mise à jour et confirmez dans Android. Gardez l’application installée pour conserver vos profils locaux.",
            "اضغط على تثبيت التحديث وأكّد في Android. اترك التطبيق الحالي مثبتًا للاحتفاظ بملفاتك المحلية.",
            "ضغط على ثبّت التحديث وأكّد فـ Android. ما تحيدش التطبيق القديم باش تبقى عندك البروفايلات المحلية.",
        ],
    ],
};
