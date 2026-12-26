server-notice-offline = Vector לא הצליחה להגיע לשרת הזה לאחרונה. ההעלאות מנותבות למקום אחר עד שיחזור לענות.
server-notice-maxed = מכסה בשרת הזה נוצלה. ההעלאות מנותבות למקום אחר עד שתתפנה.
server-notice-no-access = השרת הזה לא יקבל העלאות מהחשבון שלך.
server-notice-disabled = מושבת — העלאות לא מנותבות לכאן.
server-remove = הסרה
server-add-failed = לא ניתן היה להוסיף את השרת
server-disable = השבתה
server-enable = הפעלה
server-latency = זמן תגובה
server-upload = העלאה
server-best = הטוב ביותר
server-unit-ms = אלפיות שנייה
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] העלאה אחת
    [two] שתי העלאות
   *[other] { $count } העלאות
}
server-speed-of-last = { $count ->
    [one] מהירות ההעלאה האחרונה שלך
    [two] מהירות שתי ההעלאות האחרונות שלך
   *[other] מהירות { $count } ההעלאות האחרונות שלך
}
server-meter-of = מתוך { $size }
server-accepts-up-to = מקבל קבצים עד { $size }.
server-no-access = אין גישה
server-member = חבר/ה
server-your-plan = החבילה שלך
server-per-file = לכל קובץ
server-storage = אחסון
server-files = { $count ->
    [one] קובץ אחד
    [two] שני קבצים
   *[other] { $count } קבצים
}
server-today = היום
server-resets = מתאפס ב-00:00 UTC
server-caps-title = מה למדנו
server-caps-blurb = השרת הזה לא מצהיר מה הוא מקבל, ולכן Vector לומדת תוך כדי שליחה: הקובץ הגדול ביותר שהתקבל מכל סוג, והסוגים שנדחו. ההעלאות מנותבות אוטומטית לשרת המתאים ביותר.
server-caps-loading = טוען…
server-caps-error = לא ניתן היה לטעון את נתוני היכולות.
server-caps-none = עדיין אין נתוני יכולות. Vector לומדת את מגבלות סוגי הקבצים והגודל של כל שרת תוך כדי שליחת קבצים.
server-caps-accepts = מקבל
server-caps-limited = מוגבל בגודל
server-caps-rejects = דוחה
server-cap-encrypted = מוצפן
    .tip = נבדק עם נתוני צ'אט מוצפנים
server-cap-public = ציבורי
    .tip = נבדק עם העלאות ציבוריות (אווטאר, באנר וכו׳)
server-cap-max = עד { $size }
server-cap-rejects-from = דוחה ≥ { $size }
server-exists = השרת כבר קיים
server-not-found = השרת לא נמצא
server-is-default = אי אפשר להוסיף שרת ברירת מחדל כשרת מותאם אישית
