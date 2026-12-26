day-today = היום
day-yesterday = אתמול

typing-dm = מקלידים...

typing-group = { $count ->
    [1] { $first } מקליד/ה...
    [2] { $first } ו-{ $second } מקלידים...
    [3] { $first }, { $second } ו-{ $third } מקלידים...
   *[other] כמה אנשים מקלידים...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> מקליד/ה
    [2] <b>{ $first }</b> ו-<b>{ $second }</b> מקלידים
    [3] <b>{ $first }</b>, <b>{ $second }</b> ו-<b>{ $third }</b> מקלידים
   *[other] כמה אנשים מקלידים
}

hidden-blocked = הודעה חסומה
hidden-unauthorized = שולח/ת ללא הרשאה
hidden-no-send = פורסמה במקום שאי אפשר לשלוח בו
hidden-timed-out = נשלחה בזמן השהיה
hidden-blocked-run = { $count ->
    [one] הודעה חסומה אחת
    [two] שתי הודעות חסומות
   *[other] { $count } הודעות חסומות
}
hidden-hide = { $what } · הסתרה

system-left = <b>{ $name }</b> עזב/ה
system-joined = <b>{ $name }</b> הצטרף/ה
system-joined-via = <b>{ $name }</b> הצטרף/ה דרך { $link }
system-removed = <b>{ $name }</b> הוסר/ה
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> שינה/תה את הטפט
    [two] <b>{ $name }</b> שינה/תה את הטפט פעמיים
   *[other] <b>{ $name }</b> שינה/תה את הטפט { $count } פעמים
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> הסיר/ה את הטפט
    [two] <b>{ $name }</b> הסיר/ה את הטפט פעמיים
   *[other] <b>{ $name }</b> הסיר/ה את הטפט { $count } פעמים
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> שינה/תה את ההצמדות
    [two] <b>{ $name }</b> שינה/תה את ההצמדות פעמיים
   *[other] <b>{ $name }</b> שינה/תה את ההצמדות { $count } פעמים
}
system-timer-set = <b>{ $name }</b> הגדיר/ה את טיימר ההשמדה העצמית ל-{ $duration }
system-timer-off = <b>{ $name }</b> כיבה/תה את טיימר ההשמדה העצמית
system-via-tip = קישור ההזמנה של { $name }

compose-lock-blocked = כדי לשלוח הודעות צריך לבטל את החסימה
compose-lock-dissolved = הקהילה הזו פורקה.
compose-lock-no-permission = אין לך הרשאה לשלוח הודעות בערוץ הזה
compose-lock-key-pending = המפתח שלך לפרסום כאן בדרך
compose-lock-timed-out = את/ה בהשהיה עד { $until }

chat-end-blocked = חסום/ה: לא יתקבלו הודעות חדשות ממנו/ה
chat-end-dissolved = הקהילה הזו פורקה על ידי הבעלים.
chat-end-dissolved-named = { $name } פורקה על ידי הבעלים.

wallpaper-remove-title = להסיר את הטפט?
wallpaper-remove-text = הטפט יוסר ותחזור ערכת הנושא ברירת המחדל. השינוי מסתנכרן עם איש הקשר ועם המכשירים האחרים שלך.
wallpaper-uploading = מעלים…
wallpaper-uploading-percent = מעלים… { $percent }%

block-user-title = חסימת משתמש
block-user-text = לחסום את המשתמש הזה? לא יתקבלו ממנו יותר הודעות פרטיות.

chat-notify-failed = הגדרות התראות
chat-mute-failed = השתקה

unread-jump-syncing = מסנכרנים…
unread-jump-syncing-percent = מסנכרנים… { $percent }%
unread-jump-unreachable = לא ניתן היה להגיע להודעה הראשונה שלא נקראה.

emoji-unavailable-title = האמוג'י לא זמין
emoji-unavailable-text = לא ניתן היה לטעון את האמוג'י הזה (ייתכן שהמארח לא מחובר, או שהקובץ הוסר).
emoji-unavailable-why = לא ניתן היה לטעון את האמוג'י הזה ({ $why }).

block-user-done = המשתמש נחסם
unblock-user-done = החסימה בוטלה
unblock-user-title = ביטול חסימת משתמש
unblock-user-text = לבטל את החסימה של { $name }?
request-accept-failed = הקבלה נכשלה
wallpaper-remove-failed = הטפט לא הוסר
wallpaper-processing = מעבדים תמונה...
wallpaper-bad-image = לא ניתן היה להשתמש בתמונה הזו
wallpaper-edit-mode = מצב עריכה פועל.
wallpaper-static-title = טפטים סטטיים בלבד
wallpaper-static-text = הטפטים של Vector לא זזים. לקחנו את הפריים הראשון של התמונה שלך ואותו נשתמש.
wallpaper-hidden-title = טפט רקע
wallpaper-hidden-text = הטפט שלך הוגדר. כדי לראות אותו, יש להפעיל <b>הגדרות → תצוגה → טפט רקע</b>.
wallpaper-not-sent = הטפט לא נשלח

chat-notes = הערות
chat-notes-subtitle = הערות מוצפנות לעצמי
chat-call = שיחה
chat-options = אפשרויות צ'אט
chat-menu-self-destruct = טיימר השמדה עצמית
chat-menu-auto-translate = תרגום אוטומטי
chat-menu-edit-channel = עריכת ערוץ
chat-menu-wallpaper-change = החלפת טפט
chat-menu-wallpaper-remove = הסרת טפט

self-destruct-permanent = קבוע
self-destruct-channel = טיימר הערוץ ({ $duration })
self-destruct-years = { $count ->
    [one] שנה אחת
    [two] שנתיים
   *[other] { $count } שנים
}
self-destruct-weeks = { $count ->
    [one] שבוע אחד
    [two] שבועיים
   *[other] { $count } שבועות
}
self-destruct-days = { $count ->
    [one] יום אחד
    [two] יומיים
   *[other] { $count } ימים
}
self-destruct-hours = { $count ->
    [one] שעה אחת
    [two] שעתיים
   *[other] { $count } שעות
}
self-destruct-minutes = { $count ->
    [one] דקה אחת
    [two] שתי דקות
   *[other] { $count } דקות
}
self-destruct-seconds = { $count ->
    [one] שנייה אחת
    [two] שתי שניות
   *[other] { $count } שניות
}

chat-timeline = הודעות
day-divider = <b>{ $day }</b>, { $time }
history-loading = טוענים הודעות ישנות יותר…
history-failed = לא ניתן היה לטעון הודעות ישנות יותר
history-retry = ניסיון חוזר
chat-unread-divider = חדש
chat-start-channel-title = ברוכים הבאים אל #{ $name }
chat-start-channel = זו תחילת הערוץ.
chat-start-channel-alone = זו ממש תחילת הערוץ, אפשר להגיד שלום! 👋
chat-start-limited = זו תחילת ההיסטוריה שלך.
chat-start-notes = זו תחילת ההערות שלך.
chat-start-dm = זו תחילת השיחה שלכם.
unread-jump-lots = יש המון היסטוריה שלא נקראה: להמשיך לטעון?
unread-jump-count = { NUMBER($count) }+ הודעות חדשות

request-title = בקשת הודעה
request-load-pictures = קבלה כדי לטעון מדיה ופרופיל
request-load = קבלה כדי לטעון מדיה
request-block = חסימה
request-accept = קבלה
emoji-why-cancelled = בוטל
emoji-why-not-found = לא נמצא
emoji-why-invalid = תמונה לא תקינה
emoji-why-too-large = התמונה גדולה מדי
emoji-why-no-cache = אין תיקיית מטמון
emoji-why-bad-url = כתובת אמוג'י לא תקינה
emoji-why-integrity = התמונה נכשלה בבדיקת התקינות
wallpaper-blur = טשטוש
wallpaper-brightness = בהירות

react-by-1 = תגובה מאת { $a }
react-by-2 = תגובה מאת { $a } ו-{ $b }
react-by-3 = תגובה מאת { $a }, { $b } ו-{ $c }
react-by-more = { $count ->
    [one] תגובה מאת { $a }, { $b }, { $c } ועוד אחד/ת
    [two] תגובה מאת { $a }, { $b }, { $c } ועוד שניים
   *[other] תגובה מאת { $a }, { $b }, { $c } ועוד { $count }
}
react-details = קליק ימני לפרטים

jump-present = מעבר להווה
jump-new = { $count ->
    [one] הודעה חדשה אחת
    [two] שתי הודעות חדשות
   *[other] { $count } הודעות חדשות
}
jump-new-many = 99+ הודעות חדשות
share-choose-chat = יש לבחור צ'אט להעברה אליו
