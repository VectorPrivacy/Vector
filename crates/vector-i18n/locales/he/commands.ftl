command-text-arg = ההודעה לצביעה
command-message-arg = מה לכתוב לפניה
command-rainbow = שליחת ההודעה בצבעי הקשת
command-gradient = הדרגתיות של ההודעה מצבע אחד לאחר
command-gradient-from = הצבע שבו מתחילים: שם או #hex
command-gradient-to = הצבע שבו מסיימים: שם או #hex
command-colour = שליחת ההודעה בצבע אחד
command-colour-arg = הצבע: שם או #hex
command-time = שעה שכולם רואים באזור הזמן שלהם
command-time-arg = כמו “friday 8pm” או “in 2 hours”
command-face = הוספת { $face } להודעה
command-coinflip = הטלת מטבע: עץ או פלי
command-coinflip-heads = 🪙 הטלת מטבע: **עץ**
command-coinflip-tails = 🪙 הטלת מטבע: **פלי**
command-translate = תרגום ההודעה ואז עריכה לפני השליחה
command-translate-language = שפה או הקוד שלה, כמו “ja” או “German”
command-translate-text = מה לתרגם
command-translate-unknown = /translate: “{ $language }” היא לא שפה ש-Vector יכולה לתרגם אליה
command-arg-too-long = "{ $name }" ארוך מדי (עד 1024 תווים)
command-arg-whole-number = "{ $name }" חייב להיות מספר שלם
command-arg-number = "{ $name }" חייב להיות מספר
command-arg-bool = "{ $name }" חייב להיות true או false
command-arg-user = "{ $name }" חייב להיות משתמש (npub)
command-arg-choice = "{ $name }" חייב להיות אחד מאלה: { $choices }
command-arg-colour = "{ $name }" חייב להיות שם צבע או #hex
command-arg-missing = חסר הארגומנט הנדרש "{ $name }"
command-unclosed-quote = מרכאות לא סגורות ב-/{ $command }
command-error = /{ $command }: { $error }
command-loading-bots = { $count ->
    [one] טוען בוט אחד…
    [two] טוען שני בוטים…
   *[other] טוען { $count } בוטים…
}
command-finding-bots = מחפש בוטים…
command-recent = שימוש אחרון
command-checking-updates = בודק עדכונים
command-using = משתמשים ב-<b>{ $command }</b> עם <bot>{ $bot }</bot>
