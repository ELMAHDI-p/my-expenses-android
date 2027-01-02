# My Expenses 3.0.3 for Android

My Expenses tracks purchases and monthly budgets in the currency you choose. Use it offline or connect a Google account for private Google Drive backups.

[Download the Android APK](https://github.com/ELMAHDI-p/my-expenses-android/releases/download/v3.0.3/My-Expenses-3.0.3.apk) · [Release notes](https://github.com/ELMAHDI-p/my-expenses-android/releases/tag/v3.0.3) · [Privacy policy](https://my-expenses-android.pages.dev/privacy)

## Install or update

The APK supports Android 7.0 or later. Open it on your phone and follow the Android installation prompts. Version 3.0.3 uses version code 21.

Save a JSON backup before updating. Install the APK over version 1.2, 2.0, 2.1, 2.2, 2.3, 2.4, 2.5, 2.6, 2.6.1, 2.6.2, 2.6.3, 2.7.0, 2.8.0, 2.8.1, 3.0.0, 3.0.1 or 3.0.2 without uninstalling it. This update uses the same package name and Android debug signing certificate as the 1.2 release. Android normally prevents installing an older version over a newer one. Uninstalling clears the local profiles.

The app opens the existing expenses.json in Android private storage. Offline data and each Google account have separate directories. It reads the same profile identifiers, sync baselines, first-launch choice and theme preferences as 1.2. It leaves the original JSON bytes untouched until you save or restore records.

## Edit a saved expense

Tap the pencil on the **Expense added** confirmation, or tap a purchase in the daily list or **History**. Change the amount, date, category, note, subcategory, tags or wallet. The wallet selector appears when you have more than one wallet. Tap **Save changes** to update the original purchase. **Cancel** or Back leaves it untouched.

The purchase keeps its original entry time and any linked receipt. Moving it to a different day or category updates the totals. Look under the new date or clear your History filters if the purchase leaves your current view. Changing a converted amount removes the previous conversion calculation.

The editor, confirmation and expanded days in History use short transitions that follow Android’s animation setting. Plan has distinct icons for wallets, limits, goals, bills and other tools.

## In-app help

Tap **?** for instructions about the screen or tool you are using. To browse the full guide, tap **All topics**, open **Settings → Help guide** or choose **Help guide** on the welcome screen. Type a word such as “receipt” or “wallet” and tap **Search**. Select **Clear** to show every topic again. Press Back to return to the results or the form you were filling in.

The guide works offline in English, French, Arabic and Moroccan Darija. Search matches the current language and English. Owner dashboard instructions only appear for the configured owner.

## Getting started with Plan

Tap a tool on **Plan** to open a centred window over the blurred screen. Scroll inside the window to reach longer forms. Use the close button, tap outside or press Back to return to the same place. Save your changes before closing. The animations follow Android’s motion settings.

**Before updating, save a JSON backup and update each phone using the same Drive profile.** Earlier versions can discard 3.0 fields if they save or sync changes. The profile keeps the same file location and existing purchases. Purchases without a wallet belong to Cash. Wallet balances include the entire recorded history. Enter a starting balance from before that history, or a wallet may initially show a negative balance.

| Where to go | What to do |
| --- | --- |
| Plan → Wallets | Set the opening Cash balance, create bank or household wallets and choose a wallet for new purchases. |
| Plan → Add income / Transfer | Record salary and other inflows, or move funds between wallets without inflating spending. |
| Add expense → Details | Choose the wallet, type a subcategory and tags, link a receipt image or manually convert a foreign purchase. The rate is the amount of your profile currency for one foreign unit. |
| Plan → Envelopes | Select a category and save a monthly cap. The optional rollover adds leftover base budget from the previous month if it had expenses. It does not compound. |
| Plan → Goals | Set savings targets and add or withdraw reserves. Emergency, Ramadan, Eid and Daret presets include targets and dates. Daret also has a participants field. Reserves do not move cash. |
| Plan → Bills & repeats | Create weekly or monthly expenses, salaries, subscriptions or instalments. Due transactions post on creation or when opening the main screen. Catch-up is limited to 500 postings per pass. Bills and trial dates are reminders until you choose Mark paid. Stop a trial reminder before a cancelled trial is due. |
| Plan → Debts | Record money lent and borrowed. Use the same person name for repayments. The net worth figure combines tracked wallets and outstanding loans. |
| Plan → Insights / Cash calendar | Explore monthly and annual spending, upcoming dates, projections and repeated or unusually large purchases. The budget score is a spending comparison. |
| Plan → Reports | Filter expenses by date, wallet, amount or keyword. Ask a short question with a category, #tag or total and a period. Review the resulting filters before sharing a summary or exporting CSV. |
| Plan → Recycle bin | Restore a deleted expense or confirm its removal. Older backups can still contain removed records. |
| Plan → Privacy & tools | Hide displayed totals, enable device authentication, set bill reminders, select dashboard rows, use device accent colours on supported phones, or export a password-protected backup. |

**Safe to spend** uses the lower of remaining monthly budget and recorded wallet funds after reserves, then deducts scheduled outgoing amounts due this month. It is an estimate based only on what you entered. The app has no automatic connection to your bank. The monthly projection uses the daily average so far. The suggested budget averages spending in the active months out of the last three. A purchase above three times the monthly median may be highlighted once there are at least four purchases. Repeats match a note, amount and category in consecutive months.

### Import and smart entry

- **Smart entry** accepts pasted or shared text with a numeric amount. You can also scan an image or ask the phone’s speech recognizer for a draft. Android receives the selected language, including ar-MA for Moroccan Darija. Check the amount, date and category before tapping Add expense. Remove sensitive text from notes before saving.
- The bundled Latin-script text recognizer processes images on the device. It looks for common total and MAD labels, the first merchant line and supported dates. Arabic-only receipts, handwriting and complex receipts may need manual entry. The phone’s speech service can require a network connection. This app requests offline recognition. It does not read your SMS inbox or bank notifications.
- **CSV import** expects UTF-8 with comma or semicolon separators, a Date and Amount column and optional Category and Description. ISO dates and DD/MM/YYYY work. French headers including Montant, Débit and Libellé are recognized. Use expense-only files. Review the preview and exclude credits before confirming. Matching rows already in the ledger are skipped. Unmatched wallets default to Cash. A complete JSON backup preserves more information than CSV.
- Long-press the launcher icon for income and expense shortcuts. Add the My Expenses tile from Quick Settings or place the balance widget on your home screen.

### Privacy and recovery

The optional lock uses Android’s biometric or device credential prompt on Android 11 and later and screen lock confirmation on older devices. Hiding amounts masks displayed totals. Input fields, notes and exported files may still show numbers. The home widget hides totals with either lock or privacy enabled.

**Backup history** rotates up to three earlier local copies for the active profile. A restore replaces the current profile and can sync to Drive. Keep a separate backup before restoring. Local files and plain JSON Drive sync keep their existing format. Only a manually exported .mex file is password-encrypted with AES-256-GCM and a PBKDF2-HMAC-SHA256 derived key. Losing that password makes the file unusable. Receipt links remain local and require access to the original image. They do not travel through a backup or Drive.

The app uses local rules and purchase history for suggestions. There is no cloud AI assistant, automatic exchange-rate feed, direct bank integration or live multi-user wallet collaboration. A household can use the same device with a dedicated wallet and tags.

## Time of entry

The confirmation, daily list and History show when you saved a purchase, down to the second. You can search History by time, for example 09:15. If you pick another expense date, the list also shows the date you entered it. The selected expense date still determines the budget and the daily totals.

New records keep the original local time and UTC offset in the optional JSON field **addedAt**. This survives backup and restore. Earlier versions encoded the instant in the expense ID without its time zone. For recognized IDs the app uses the viewing phone’s time zone at that instant. Other old records show no time. The PDF log and Excel Entries sheet include the time of entry separately from the expense date.

## Languages

Tap the globe next to the gear in the top bar. The globe shows the current language code. You can also use **Language** on the welcome screen or in **Settings**. Select English, Français, العربية or Moroccan Darija (الدارجة المغربية). English is the initial language. Your choice is saved on this device across restarts and profile changes.

Arabic and Moroccan Darija use right-to-left layouts. You can enter either Western or Arabic numerals and use a decimal point, comma or Arabic decimal separator. Currency search accepts the localized name, English name or ISO code. A language change leaves your currency, budget, amounts, notes and custom category names intact. Built-in categories have localized display labels. Backups keep their original values.

PDF and Excel reports use the language selected at export time. The spreadsheet translates sheet names, headers, date formats and formula references. The JSON backup stays compatible across languages.

## App updates

After setup, My Expenses checks the [latest public GitHub release](https://github.com/ELMAHDI-p/my-expenses-android/releases/latest) when you open the app. Choose **Download update** or **Not now**. The GitHub build streams the APK to private cache and shows progress. You can cancel or continue entering expenses. Before offering **Install update**, it verifies the byte count, GitHub SHA-256 digest, package name, version, higher Android version code and signing certificate. Android may ask you to allow installs from this source. You make the final choice in the Android installer. Only the separate release notes link opens GitHub.

To check again, tap the gear or the backup status, then **App updates**. Use **Check for updates** to refresh the result, or reopen the download panel after dismissing an alert. Each fresh launch or reopening from the home screen checks for an update, even after an Android notification. Choosing **Not now** dismisses the prompt for that session. Returning from a file picker or permission screen keeps your choice. If the connection fails, you can still track expenses and try again later.

For alerts while the app is closed, open **App updates → Enable notifications** and allow Android notifications. When enabled, Android schedules a daily check with a network connection and keeps the schedule across reboots. Android may delay checks to save battery. Tap the alert or **View update** to open My Expenses, or swipe to dismiss. Manage alerts through **Notification settings**.

The check uses the public GitHub API without a token. GitHub receives a standard network request including the device's IP address. Expenses, backups, Google credentials and profile names stay out of that request. Release and notification preferences are stored locally, separately from Drive. Background checks reuse successful results for up to 12 hours and wait an hour after a failed request. Opening the app or requesting a manual refresh checks GitHub directly.

### Publishing compatible updates

Increase the Android version code and keep the Cargo and Gradle version names in sync. Sign the universal APK with the same certificate as the existing installation. Publish a stable release on [ELMAHDI-p/my-expenses-android](https://github.com/ELMAHDI-p/my-expenses-android/releases) and mark it latest. Use a numeric tag with two or three parts prefixed by v and attach the matching APK. For example, tag `v2.6.3` pairs with `My-Expenses-2.6.3.apk`. The GitHub release API must supply a SHA-256 digest for the APK. Drafts, prereleases, mismatched links and unfinished uploads are ignored. Users of versions before 2.6.2 need to install an update with this feature manually once.

## Optional activity sharing

Signed-in users can turn on **Backup & sync → Activity sharing**. It starts off for each account on each device. While the app is in the foreground it sends a pseudonymous identifier derived from the active profile to a Cloudflare Worker over HTTPS about every two minutes. The Worker receives network metadata such as the IP address and uses it for rate limiting. The activity database keeps only a server-protected identifier and the latest check-in time. Entries expire from counts after 30 days and are cleaned up hourly. Choosing **Turn off and remove** stops check-ins and requests deletion. If offline, the app retries when that profile is active. A second opted-in phone may check in again.

The configured owner account can open **Backup & sync → Owner dashboard** and enter the private setup key once per device. The service authenticates the key before returning totals. Use **Refresh totals** to update the view and **Forget setup key** to remove local access. Five-minute and 30-day counts estimate distinct participating accounts across devices. They cannot establish an exact number of people online. Public GitHub APK download counts include repeat downloads, updates and tests. No email, Google access token, backup or expense data is included in activity requests.

## Budget and currency

Tap the pencil on the budget card or the unit beside a new amount. Choose a currency, then tap Save budget. The list starts with Moroccan dirham (MAD, displayed as DH) and US dollar (USD). Search by name or code. The unit applies to all months in that profile, including reports and backups. Changing the unit keeps the existing numbers and the app's two-decimal precision. Older backups default to MAD. Older app versions may drop the currency setting when saving.

Clear empties the amount field without deleting a record.

## Category symbols and colours

Open **Add expense → Manage**. To make a category, type its name, choose **Symbols** and **Colour**, then tap **Create category**. To edit an existing category, tap its name for symbols or its coloured dot for colour.

Choose up to three of the 48 symbols across Food, Home, Travel and More. For example, select Bread, Vegetables and Fruit for Groceries. Tap a selected symbol again to remove it. **Reset** restores the automatic icon based on the category name. Tap **Apply symbols** to save your choice, or close the window to discard your edits.

Drag on the colour field and hue strip to preview a shade, or type a hex code, then tap **Apply colour**. Tapping a quick colour applies it immediately. The app adjusts symbol contrast for light and dark themes while keeping the chosen colour for charts.

Existing categories keep their automatic icons until you change them. The category settings are part of the profile and its JSON and Drive backups. Update each device before editing a shared profile because older versions may discard custom symbols on save.

## Backup and sync

On the first launch, select Continue with Google or Skip for now. The welcome window uses a blurred illustration. To connect later, tap Backup in the header. The same button shows the sync status once connected. Select Sync now to check Drive, or use Save JSON backup and Restore backup for local files. The app asks before replacing any records. Android opens its own account and file pickers.

## Design and motion

The first launch shows a wallet, dropping coins and a sunrise over the Atlas mountains. On a fresh launch a coin drops into a wallet above the city. Tap anywhere to skip it. Returning from the home screen or another app takes you directly back to your screen, even if you left during the intro. Android task restoration also skips the intro. App lock still requires authentication when enabled. Dark mode replaces the sun with a crescent. Android controls the duration and can disable motion. The old per-app switch no longer applies.

Backup, sync, sign-out, restore and account decisions use the same centred window as the budget, currency, date and history category pickers. Short windows fit their contents. Longer ones scroll inside the window. Closing a picker without applying changes preserves the underlying page. The app redraws the blurred backdrop once when the window opens and reuses it across steps.

Tap the gear to open **Settings** over the current screen. The app blurs the background in memory. Select System, Light or Dark to apply the theme immediately. Tap the close icon, tap outside the panel or press Back to dismiss it. The app keeps unsaved text and your scroll position.

The bottom bar switches between expense entry, the dashboard, history and Plan. Selecting a category keeps the keyboard open. The quick amount buttons send a small animated label towards the total. Saving an expense shows its category and amount in a temporary confirmation near the top of the screen. When system animations are off, Android shows a short message instead. The dashboard shows a cumulative curve, daily bars and monthly bars. The dashed red line marks the monthly limit in the cumulative and 12-month charts. Tap or slide horizontally over any trend chart to read a date and amount. The selection stays visible when you lift your finger. The arrows step through the values. Vertical swipes scroll the page. Changing months updates the month, figures, chart and lists in place. History retains the search query and category when changing months and clears the selected day. Sorting and changing colours preserve your scroll position. In History the calendar expands when requested.

## Implementation

All application code is Rust. The Android SDK provides the Activity, native views, drawing APIs, secure HTTP transport and file pickers. Google Play services provides Google account authorization. The application does not include a WebView, JavaScript, HTML, Java or Kotlin source. Gradle packages the Rust libraries, Android resources and external SDKs.

| Location in android | Responsibility |
| --- | --- |
| activity.rs | Generates the Activity, update job, widget, Quick Settings tile, authentication and reminder entry points |
| src/finance.rs, src/planner.rs | Per-profile money records, recurrence, analytics and the Plan screens |
| src/device.rs, src/tools.rs | Android integrations, authentication, CSV, encrypted copies, receipt recognition and input review |
| src/updates.rs, src/download.rs, src/alerts.rs | GitHub release checks, APK verification, Android installation prompts and notifications |
| src/audience.rs, src/worker.rs | Optional activity sharing, owner dashboard and background tasks |
| src/app.rs | Lifecycle, user actions, Google consent, sync scheduling and background jobs |
| src/currency.rs, src/picker.rs | Offline currency catalogue and touch colour selection |
| src/symbols.rs | Category symbol library, automatic icons and multi-selection picker |
| src/model.rs | Data model, money, dates, statistics, validation and atomic storage |
| src/screens.rs, src/view.rs, src/paint.rs | Android screens, accessibility, themes and drawing |
| src/guide.rs, src/guide_topics.rs | Searchable help, screen-specific instructions and translated steps |
| src/modal.rs, src/appearance.rs | Shared windows, blur, sync feedback and theme choices |
| src/editor.rs | Editing a saved purchase, validating changes and keeping the original receipt link |
| src/feedback.rs | Expense and report confirmations, quick amounts and export controls |
| src/chart.rs | Trend drawing, touch selection and value labels |
| src/art.rs, src/motion.rs, src/launch.rs | Vector illustrations, icons and native Android property animations |
| src/platform.rs | JNI calls into Android and Google Play services |
| src/i18n.rs, src/strings.tsv | Offline language choices, calendar labels, messages and currency names |
| src/drive.rs | Private Drive files, owner validation, conflict checks and mock tests |
| src/reports.rs | Vector A4 dashboard and paginated expense log |
| src/excel.rs, src/excel/ | Excel formulas, chart data and the original 1.2 XML layout templates |

The interface and PDF reports use static instances of DM Sans. PDF reports also embed a regular instance of [Noto Sans Arabic](https://github.com/google/fonts/tree/main/ofl/notosansarabic) for Arabic text. Both typefaces are distributed under the SIL Open Font License in res/raw/dm_sans_license.txt and res/raw/noto_arabic_license.txt. Currency translations in src/strings.tsv were prepared using Intl.DisplayNames with Moroccan terms for common currencies.

Tap the PDF or Excel button on Dashboard or History, choose where to save the file and wait for confirmation. Each report uses a snapshot taken when you tap its button. Report creation can run alongside a Drive sync.

The monthly PDF follows the 1.2 dashboard and paginated expense log. Descriptions wrap and continue across pages. The Excel workbook contains Summary, Entries, Daily and Monthly. Change the blue budget in Summary or edit the full history in the Entries table to update the formulas and chart. Both exports use the selected currency.

## Build on Windows

Install stable Rust MSVC, Visual Studio C++ build tools, Windows SDK, JDK 17, Android SDK platform 36, build tools 36.0.0, NDK r28c and Gradle 8.11.1. Set JAVA_HOME, ANDROID_HOME and ANDROID_NDK_HOME. Put Cargo and Gradle on PATH. Run from the repository root.

```powershell
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo test --locked --manifest-path .\android\Cargo.toml
.\android\build.ps1
```

The script builds arm64-v8a, armeabi-v7a and x86_64. It stages output in the local MesDepensesBuild directory. For a signed APK, set EXPENSES_KEYSTORE to your private Android keystore outside the project. The Android signing tool prompts for the password. A Play upload key is separate from the installed app signing key.

The optional activity service uses two build settings. MY_EXPENSES_ACTIVITY_URL identifies the deployed Worker and MY_EXPENSES_OWNER_HASH is the SHA-256 of the lowercased support account email. These are public routing and display settings. The server enforces access with a separate owner key. Never compile the key into the APK. Builds without these settings hide activity features. The Play build omits the APK installation permission and in-app download feature.

## Google Drive and privacy

Enable the Drive API and register an Android OAuth client for app.myexpenses and the installed signing certificate. The single scope is drive.appdata. Each installation writes its own private snapshot named my-expenses-v1.json. If the two copies have diverged, use Sync now to review the choices. Export a backup before replacing either copy. Sign out to return to the separate offline profile.

Keep keystores, passwords, records, exported documents and service configuration outside Git. The ignore file allows only reviewed source and resource files. Exported reports and backups contain private records.
