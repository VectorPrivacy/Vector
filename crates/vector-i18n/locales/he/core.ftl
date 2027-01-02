core-upload-stalled-accepted-nothing-bytes = ההעלאה נתקעה: { $server } לא קיבל כלום במשך { $seconds } שנ׳ ({ $sent } מתוך { $total } בייטים נשלחו)
core-upload-stalled-received-all-bytes = ההעלאה נתקעה: { $server } קיבל את כל { $total } הבייטים אבל לא ענה תוך { $seconds } שנ׳
core-upload-request-failed = בקשת ההעלאה נכשלה: { $error }
core-upload-no-upload-attempts-were = לא בוצעו ניסיונות העלאה
core-upload-accepted-upload-but-blob = { $server } קיבל את ההעלאה אבל אי אפשר לשלוף את ה-blob
core-upload-no-media-server-configured = לא הוגדר שרת מדיה.
core-upload-accept-files = { $host } לא מקבל קובצי { $kind }.
core-upload-refused-files-before = { $host } כבר סירב בעבר לקבצים בגודל { $size }.
core-upload-today-upload-allowance-used = מכסת ההעלאה היומית של { $limit } ב-{ $host } נוצלה ({ $used } הועלו עד עכשיו). היא מתאפסת בחצות UTC.
core-upload-today-s-upload-allowance-on-is = מכסת ההעלאה היומית ב-{ $host } נוצלה. היא מתאפסת בחצות UTC.
core-upload-storage-full-delete-some = האחסון שלך ב-{ $host } מלא ({ $used } מתוך { $limit }). אפשר למחוק שם קבצים, או להשתמש בשרת אחר.
core-upload-storage-full = האחסון שלך ב-{ $host } מלא.
core-upload-allows-files-up-account = { $host } מאפשר קבצים עד { $limit } לחשבון שלך.
core-upload-accept-file-large = { $host } לא יקבל קובץ גדול כזה.
core-upload-accept-kind-file = { $host } לא מקבל קובץ מהסוג הזה.
core-upload-only-takes-uploads-from = { $host } מקבל העלאות רק מחשבונות Vector שהוא מכיר. { $detail }
core-upload-rate-limiting-try-again = { $host } מגביל את קצב הבקשות שלך; אפשר לנסות שוב בעוד { $seconds } שנ׳.
core-upload-is-rate-limiting-you-try-again = { $host } מגביל את קצב הבקשות שלך; אפשר לנסות שוב עוד מעט.
core-upload-out-space = ב-{ $host } נגמר המקום.
core-upload-blocked-file = { $host } חסם את הקובץ הזה.
core-upload-vector-checking-time-relays = Vector בודקת את השעה מול הממסרים שלך; אפשר לנסות שוב בעוד רגע.
core-upload-turn-decentralised-clock-settings = אפשר להפעיל שעון מבוזר בהגדרות, או להגדיר שהשעון של המכשיר יתעדכן אוטומטית.
core-upload-rejected-upload-signature-timestamp = { $host } דחה את חותמת הזמן של חתימת ההעלאה — ייתכן שהשעון של המכשיר לא מדויק.
core-upload-rejected-upload-authorization = { $host } דחה את אישור ההעלאה ({ $detail }).
core-upload-hit-internal-error = ב-{ $host } אירעה שגיאה פנימית.
core-upload-refused-vector-upload-signature = { $host } סירב לחתימת ההעלאה של Vector ({ $detail }).
core-upload-having-trouble-http = ל-{ $host } יש תקלה (HTTP { $status }).
core-upload-request-failed-short = בקשת ההעלאה נכשלה
core-upload-cancelled = ההעלאה בוטלה
core-upload-stalled = ההעלאה נתקעה
core-upload-stopped-accepting-file-mid = { $host } הפסיק לקבל את הקובץ באמצע.
core-upload-could-not-reached = לא ניתן היה להגיע אל { $host }.
core-upload-altered-file-instead-storing = { $host } שינה את הקובץ במקום לשמור אותו.
core-upload-no-media-server-is-configured-add = לא הוגדר שרת מדיה. אפשר להוסיף אחד ב״הגדרות → רשת״.
core-upload-no-media-server-accepted = אף שרת מדיה לא קיבל את הקובץ:
core-upload-i2p-only-media-servers = מצב I2P בלבד פעיל, ולכן שרתי המדיה שלך כבויים.
core-upload-take-uploads-from-account = { $host } לא מקבל העלאות מהחשבון הזה.
core-upload-allows-files-up = { $host } מאפשר קבצים עד { $bytes }.
core-upload-invalid-server-url = כתובת שרת לא תקינה: { $error }
core-upload-clock-slow = לפי { $host }, השעון של המכשיר מפגר בכ-{ $span }. { $hint }
core-upload-clock-fast = לפי { $host }, השעון של המכשיר מקדים בכ-{ $span }. { $hint }
core-span-seconds = { $count ->
    [one] שנייה אחת
    [two] שתי שניות
   *[other] { $count } שניות
}
core-span-minutes = { $count ->
    [one] דקה אחת
    [two] שתי דקות
   *[other] { $count } דקות
}
core-span-hours = { $count ->
    [one] שעה אחת
    [two] שעתיים
   *[other] { $count } שעות
}
core-span-days = { $count ->
    [one] יום אחד
    [two] יומיים
   *[other] { $count } ימים
}

core-media-server-url-cannot-empty = ה-URL לא יכול להיות ריק
core-media-server-url-must-use-https = ה-URL חייב להתחיל ב-https:// או ב-http://
core-media-server-url-must-include-host = ה-URL חייב לכלול מארח
core-media-server-invalid-url = URL לא תקין: { $error }

core-reaction-message-reached-reaction-limit = ההודעה הזו הגיעה למגבלת התגובות
core-reaction-used-all-new-reactions = ניצלת את כל התגובות החדשות להודעה הזו

core-call-calls-not-available = שיחות לא זמינות
core-call-voice-available-platform-yet = קול עדיין לא זמין בפלטפורמה הזו
core-call-not-available-platform = לא זמין בפלטפורמה הזו
core-call-not-valid-npub = npub לא תקין
core-call-leave-voice-channel-first = קודם יש לעזוב את ערוץ הקול
core-call-already-call = כבר בשיחה
core-call-no-incoming-call-accept = אין שיחה נכנסת לקבל
core-call-no-call = אין שיחה
core-call-they-cannot-receive-video = אי אפשר לשלוח אליהם וידאו
core-call-their-vector-cannot-play = ה-Vector בצד השני לא יכול להציג את הווידאו שלך. גרסה חדשה יותר יכולה.
core-call-screen-recording-off-vector = הקלטת מסך כבויה עבור Vector בהגדרות המערכת

core-voice-not-call = לא בשיחה הזו
core-voice-unavailable = קול לא זמין: { $error }
core-voice-end-call-first = קודם יש לסיים את השיחה
core-voice-channel = זה לא ערוץ קול
core-voice-channel-key-hasn-arrived = המפתח של הערוץ הזה עדיין לא הגיע
core-voice-connect-channel = אי אפשר להתחבר לערוץ הזה
core-voice-share-video-channel = אי אפשר לשתף וידאו בערוץ הזה
core-voice-not-in-that-call = לא בשיחה ההיא
core-voice-moderator-muted-call = מפקח/ת השתיקו אותך בשיחה הזו
core-voice-moderator-deafened-call = מפקח/ת השתיקו לך את השמע בשיחה הזו
core-voice-video-ready-call-yet = הווידאו עדיין לא מוכן בשיחה הזו
core-voice-they-share-video-here = הם לא יכולים לשתף כאן וידאו
core-voice-no-such-channel = אין ערוץ כזה

core-preset-one-message = { $count ->
    [one] התאמה אחת
    [two] שתי התאמות
   *[other] { $count } התאמות
} בהודעה אחת
core-preset-window = { $count ->
    [one] התאמה אחת
    [two] שתי התאמות
   *[other] { $count } התאמות
} בחלון הזמן
core-preset-trips = מופעל ב-{ $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] מילה אחת
    [two] שתי מילים
   *[other] { $count } מילים
} ברשימה, מותאמות כמילים שלמות אלא אם עוטפים אותן ב-*.
core-preset-link-domains = דומיינים בקישורים
core-preset-blocked-subdomains-included = { $count ->
    [one] דומיין אחד
    [two] שני דומיינים
   *[other] { $count } דומיינים
} חסומים, כולל תת-דומיינים.
core-preset-same-message-repeated = אותה הודעה שחוזרת
core-preset-one-account-posting-same = חשבון אחד שמפרסם את אותו דבר שוב ושוב בתוך { $minutes ->
    [one] דקה אחת
    [two] שתי דקות
   *[other] { $minutes } דקות
}. אותיות גדולות וקטנות, פיסוק וספרות מתעלמים מהם, ולכן שינוי שלהם לא עוזר.
core-preset-one-account-posting-the-same-thing = חשבון אחד שמפרסם את אותו דבר שוב ושוב. אותיות גדולות וקטנות, פיסוק וספרות מתעלמים מהם, ולכן שינוי שלהם לא עוזר.
core-preset-posting-too-fast = פרסום מהיר מדי
core-preset-one-account-messages-counted = הודעות של חשבון אחד שנספרות בכל טווח של { $seconds ->
    [one] שנייה אחת
    [two] שתי שניות
   *[other] { $seconds } שניות
}, בלי קשר לתוכן.
core-preset-mass-tagging = תיוג המוני
core-preset-how-many-distinct-people = כמה אנשים שונים מופיעים בהודעה אחת. תיוג של אותו אדם שוב ושוב נספר פעם אחת.
core-preset-many-accounts-one-line = הרבה חשבונות, שורה אחת
core-preset-more-separate-accounts-posting = { $count } חשבונות נפרדים או יותר שמפרסמים את אותה שורה באותו זמן. התבנית של פשיטה.
core-preset-join-flood = הצפת הצטרפויות
core-preset-more-joins-within-minutes = { $count } הצטרפויות או יותר בתוך { $minutes ->
    [one] דקה אחת
    [two] שתי דקות
   *[other] { $minutes } דקות
}.
core-preset-new-account = חשבון חדש
core-preset-joined-less-than-hours = הצטרף לפני פחות מ-{ $hours ->
    [one] שעה
    [two] שעתיים
   *[other] { $hours } שעות
}.
core-preset-barely-posted = כמעט לא פרסם
core-preset-posted-most = פרסם לכל היותר { $count ->
    [one] הודעה אחת
    [two] שתי הודעות
   *[other] { $count } הודעות
}.
core-preset-someone-posts-word-from = מישהו מפרסם מילה מהרשימה שלך.
core-preset-words-catch = מילים לזיהוי
core-preset-one-per-line-use = אחת בכל שורה. אפשר להשתמש ב-*word* כדי להתאים גם בתוך מילים ארוכות יותר.
core-preset-someone-posts-link-domain = מישהו מפרסם קישור לדומיין מהרשימה שלך.
core-preset-domains-block = דומיינים לחסימה
core-preset-one-per-line-matches = אחד בכל שורה. מתאים לדומיין ולתת-הדומיינים שלו.
core-preset-one-account-posting-same-thing-over-over = חשבון אחד שמפרסם את אותו דבר שוב ושוב בתוך חצי שעה. אותיות גדולות וקטנות, פיסוק וספרות מתעלמים מהם, ולכן שינוי שלהם לא עוזר.
core-preset-one-message-naming-crowd = הודעה אחת שמציינת המון אנשים. נספרים אנשים שונים, כך שעשרים פינגים לאדם אחד נחשבים לאדם אחד — מעצבן, אבל לא פשיטה.
core-preset-one-account-posting-faster = חשבון אחד שמפרסם מהר יותר ממה שאדם מקליד בדרך כלל, בלי קשר למה שהוא אומר. תופס ספאמר ששונה את הטקסט שלו בדיוק כדי להיראות אחר בכל פעם.
core-preset-over-how-many-seconds = במשך כמה שניות
core-preset-span-counts-within-10 = הטווח שבתוכו סופרים. 10 תופס פרץ; 60 תופס הצפה מתמשכת.
core-preset-separate-accounts-posting-same = חשבונות נפרדים שמפרסמים את אותה שורה באותו זמן. התבנית של פשיטה.
core-preset-vector-defaults = ברירות המחדל של Vector
core-preset-raid-detection-running-here = זיהוי פשיטות, שכבר פועל כאן. אפשר לפתוח כדי לקרוא כל כלל, או לשמור גרסה משלך.
core-preset-swarm-fresh-accounts-posting = להקת חשבונות חדשים שמפרסמים שורה אחת
core-preset-built-anti-raid-policy = מדיניות מובנית נגד פשיטות: מזהה פשיטות באופן יזום ומתריעה עם רשימת חשודים לטיפול מהיר.
core-preset-what-these-rules-do = מה הכללים האלה עושים
core-preset-every-rule-runs-here = כל כלל שפועל כאן, לפי הסדר.
core-preset-how-much-takes-trip = כמה צריך כדי להפעיל כלל, ועד כמה התוצאה בטוחה.
core-preset-scam-links = קישורי הונאה
core-preset-blocks-link-shorteners-redirectors = חוסם מקצרי קישורים ומפנים שהונאות מסתתרות מאחוריהם.
core-preset-claim-airdrop-bit-ly = קבלו את האיירדרופ שלכם ב-bit.ly/…
core-preset-only-catches-shorteners-bundled = תופס רק מקצרים מהרשימה המובנית, ועוד כל דומיין שמוסיפים.
core-preset-also-block-these-domains = לחסום גם את הדומיינים האלה
core-preset-one-per-line-bundled = אחד בכל שורה. רשימת המקצרים המובנית תמיד כלולה.
core-preset-never-flag-these-domains = לעולם לא לסמן את הדומיינים האלה
core-preset-own-links-docs-anything = קישורים משלך, מסמכים, כל מה שאפשר לסמוך עליו.
core-preset-no-spam = בלי ספאם
core-preset-same-message-over-over = אותה הודעה שוב ושוב, מחשבון אחד או מהרבה.
core-preset-same-pitch-twelve-times = אותה הצעה, שתים עשרה פעמים
core-preset-counts-shapes-not-words = סופר תבניות ולא מילים: שינוי אותיות גדולות וקטנות, פיסוק או ספרות לא עוזר לספאמר.
core-preset-word-filter = מסנן מילים
core-preset-any-list-words-choose = כל רשימת מילים שבוחרים, עם חריגים לפי ערוץ.
core-preset-spoilers-slurs-scam-phrase = ספוילרים, קללות או ביטוי הונאה
core-preset-whole-words-default-filtering = מילים שלמות כברירת מחדל, כך שסינון של "art" משאיר את "start" בשקט.
core-preset-allowed-these-channels = מותר בערוצים האלה
core-preset-filter-ignores-these-channels = המסנן מתעלם לגמרי מהערוצים האלה.
core-preset-mass-tagging-name = תיוג המוני
core-preset-one-message-names-crowd = הודעה אחת שמציינת המון אנשים, ולא אדם אחד.
core-preset-post-tagging-twelve-people = פוסט שמתייג שנים עשר אנשים בבת אחת
core-preset-counts-distinct-people-per = סופר אנשים שונים בכל הודעה: פינג לאותו אדם עשרים פעם נספר כאחד, כי זה מה שזה.
core-preset-announcement-channels-where-tagging = ערוצי הכרזות שבהם כל הפואנטה היא לתייג את כולם.
core-preset-rate-limit = הגבלת קצב
core-preset-too-many-messages-too = יותר מדי הודעות מהר מדי מחשבון אחד, בלי קשר לתוכן.
core-preset-twelve-messages-ten-seconds = שתים עשרה הודעות בעשר שניות
core-preset-counts-messages-not-content = סופר הודעות ולא תוכן: מי שמקליד מהר בערוץ פעיל עלול להפעיל אותו, ולכן כדאי לראות תצוגה מקדימה לפני ההפעלה.
core-preset-start-from-scratch = התחלה מאפס
core-preset-empty-policy-name-add = מדיניות ריקה. נותנים לה שם, מוסיפים את הכללים הרצויים ורואים תצוגה מקדימה לפני שמשהו רץ.
core-preset-whatever-community-actually-needs = כל מה שהקהילה הזו באמת צריכה
core-preset-policy-no-rules-catches = מדיניות בלי כללים לא תופסת כלום, והתצוגה המקדימה תגיד את זה.
core-preset-policy-name = שם המדיניות
core-preset-what-will-see-list = מה שיופיע ברשימה.
core-preset-add-many-like-any = אפשר להוסיף כמה שרוצים. כל אחד מהם יכול להרשיע בפני עצמו.
core-preset-these-channels-ignored-entirely = הערוצים האלה לא נלקחים בחשבון בכלל.
core-preset-new-policy = מדיניות חדשה
core-preset-words = מילים
core-preset-patterns = תבניות
core-preset-rules = כללים
core-preset-expressions = { $count ->
    [one] ביטוי אחד
    [two] שני ביטויים
   *[other] { $count } ביטויים
} שמותאמים מול כל הודעה.
core-preset-hits = { $count ->
    [one] התאמה אחת
    [two] שתי התאמות
   *[other] { $count } התאמות
}
core-preset-then = { $first }, ואז { $next }

core-policy-posted-same-message-other = אותה הודעה פורסמה גם על ידי { $count ->
    [one] חבר/ה נוסף/ת
    [two] שני חברים נוספים
   *[other] { $count } חברים נוספים
} — “{ $quoted }”
core-policy-joined-burst = הצטרף/ה בגל של { $count }
core-policy-barely-posted = כמעט לא פרסם/ה
core-policy-repeated-one-message-times = חזר/ה על הודעה אחת { $count ->
    [one] פעם אחת
    [two] פעמיים
   *[other] { $count } פעמים
}
core-policy-posted-flagged-link = פורסם { $count ->
    [one] קישור מסומן אחד
    [two] שני קישורים מסומנים
   *[other] { $count } קישורים מסומנים
}
core-policy-posted-flagged-link-s = פורסם { $count ->
    [one] קישור מסומן אחד
    [two] שני קישורים מסומנים
   *[other] { $count } קישורים מסומנים
}: { $domains }
core-policy-used-time = נעשה שימוש ב-{ $name } { $count ->
    [one] (פעם אחת)
    [two] (פעמיים)
   *[other] ({ $count } פעמים)
}
core-policy-matched-rule = תאם/ה לכלל { $rule }
core-policy-long-standing-member = חבר/ה ותיק/ה
core-policy-sent-messages = נשלחו { $count ->
    [one] הודעה אחת
    [two] שתי הודעות
   *[other] { $count } הודעות
} תוך { $seconds } שנ׳

core-raid-community-owner = הבעלים של הקהילה
core-raid-holds-role = מחזיק/ה בתפקיד
core-raid-posted-same-message-other = אותה הודעה פורסמה גם על ידי { $count ->
    [one] חבר/ה נוסף/ת
    [two] שני חברים נוספים
   *[other] { $count } חברים נוספים
}
core-raid-joined-last-24h = הצטרף/ה ב-24 השעות האחרונות
core-raid-never-posted = מעולם לא פרסם/ה
core-raid-only-message = רק { $count ->
    [one] הודעה אחת
    [two] שתי הודעות
   *[other] { $count } הודעות
}
core-raid-repeats-one-message = חוזר/ת על הודעה אחת
core-raid-long-standing-active-member = חבר/ה ותיק/ה ופעיל/ה
core-raid-varied-conversation-history = היסטוריית שיחות מגוונת

core-community-svg-supported-community-icons = SVG לא נתמך בסמלים או בבאנרים של קהילות
core-community-relay-stopped-answering = הממסר הפסיק לענות
core-community-still-connecting-wait-moment = { $network } עדיין מתחבר. אפשר להמתין רגע ולנסות שוב.
core-community-none-community-relays-reachable = אף אחד מהממסרים של הקהילה הזו לא נגיש ב-{ $network }.
core-community-no-relay-accepted-event = אף ממסר לא קיבל את האירוע
core-community-no-relay-accepted-the-event-within = אף ממסר לא קיבל את האירוע תוך { $seconds } שנ׳
core-community-only-community-staff-hold = רק צוות הקהילה מחזיק במפתח הכתיבה של הקהילה הזו; אפשר לבקש ממנהל/ת לשלוח שוב את הקידום שלך
core-community-already-invite-link-labeled = כבר יש לך קישור הזמנה בשם “{ $label }”. יש לבחור שם אחר.
core-community-needs-permission = { $action } דורש את ההרשאה { $permission }
core-community-category-needs-name = לקטגוריה צריך להיות שם
core-community-holds-most-categories = קהילה יכולה להכיל עד { $max } קטגוריות
core-community-no-room-another-category = אין מקום לקטגוריה נוספת
core-community-no-room-between-those = אין מקום בין הקטגוריות האלה
core-community-no-room-between-those-channels = אין מקום בין הערוצים האלה
core-community-category-sets-own-permissions = הקטגוריה הזו קובעת הרשאות משלה, ולכן ערוץ שבתוכה דורש ניהול תפקידים כדי לשנות אותן
core-community-duplicate-private-channel-read = אי אפשר לשכפל ערוץ פרטי שאין לך גישה לקרוא בו
core-community-channel-permissions-set-above = לערוץ הזה יש הרשאות שמוגדרות מעל התפקידים שלך, ולכן רק מי שמעליך יכול לשכפל אותו
core-community-channel-made-but-not = הערוץ נוצר, אבל לא הכול הועתק אליו: { $error }
core-community-no-room-order-these = אין מקום לסדר את אלה
core-community-making-channel-private-needs = הפיכת ערוץ לפרטי דורשת שהקהילה תעבור לתפקידים החדשים
core-community-only-edit-private-channel = אפשר לערוך רק ערוץ פרטי שיש לך גישה לקרוא בו
core-community-turn-view-channel-back = יש להפעיל שוב את „צפייה בערוץ” לכולם לפני שהופכים את הערוץ לציבורי
core-community-channel-public-every-member = הערוץ ציבורי: כל החברים כבר קוראים אותו
core-community-channel-is-public-every-member-already = הערוץ ציבורי — כל החברים כבר קוראים אותו
core-community-not-authorized-manage-channel = אין הרשאה לנהל את הגישה לערוץ הזה
core-community-channel-no-permission-less = בערוץ אין תפקיד גישה בלי הרשאות להעניק
core-community-channel-public-there-no = הערוץ ציבורי — אין גישה לבטל
core-community-owner-supreme-cannot-removed = הבעלים הוא העליון ואי אפשר להסיר אותו
core-community-channel-access-role-not = תפקיד הגישה של הערוץ הזה עדיין לא הוטמע — יש לנסות שוב כשמישור הבקרה יגיש אותו
core-community-we-hold-no-key = אין בידינו מפתח לערוץ הזה, ולכן אי אפשר להחליף אותו
core-community-roster-read-whole-no = לא ניתן היה לקרוא את רשימת החברים במלואה, ולכן עדיין לא הוחלף מפתח של אף ערוץ
core-community-the-roster-couldn-t-be-read = לא ניתן היה לקרוא את רשימת החברים במלואה, ולכן עדיין לא הוחלף מפתח של אף ערוץ; מנסים שוב במעקב הבא
core-community-too-many-invite-links = יותר מדי קישורי הזמנה לסנכרון: קודם יש לבטל כמה מהם, או לתת להם לפוג
core-community-private-channel-key-not = המפתח של הערוץ הפרטי הזה עדיין לא הגיע
core-community-copy-invite-list-read = לא ניתן היה לקרוא עותק של רשימת ההזמנות שלך, ולכן היא לא נדרסה: { $error }
core-community-channel-pins-sealed-under = ההצמדות של הערוץ הזה חתומות תחת מפתח שאין לך; הצמדה תמחק אותן
core-community-channel-already-holds-pins = בערוץ הזה כבר יש { $max } הצמדות; קודם יש לבטל הצמדה אחת
core-dm-already-holds-pins = בצ'אט הזה כבר יש { $max } הצמדות. קודם יש לבטל אחת מהן.
core-community-message-not-found-device = ההודעה לא נמצאה בהיסטוריה של המכשיר הזה
core-community-message-wrap-no-longer = הממסרים של הקהילה הזו כבר לא מגישים את העטיפה של ההודעה
core-community-message-from-key-epoch = ההודעה הזו היא מתקופת מפתחות שכבר אין למכשיר הזה
core-community-message-seal-form-cannot = אי אפשר להצמיד את צורת החותם של ההודעה הזו
core-community-message-proof-did-not = ההוכחה של ההודעה הזו לא עברה אימות
core-community-message-from-root-epoch = ההודעה הזו היא מתקופת שורש שכבר אין למכשיר הזה
core-community-no-invite-list-found = לא נמצאה רשימת הזמנות לביטול ממנה
core-community-control-plane-read-whole = לא ניתן היה לקרוא את מישור הבקרה במלואו
core-community-invite-expired = ההזמנה הזו פגה
core-community-invite-link-been-revoked = קישור ההזמנה הזה בוטל
core-community-invite-bundle-not-found = חבילת ההזמנה לא נמצאה בממסרים
core-community-timed-out-here-until = את/ה מושהים כאן עד { $time }
core-community-not-authorized-kick-member = אין הרשאה להוציא את החבר/ה הזה
core-community-only-time-out-members = אפשר להשהות רק חברים שמתחתיך, עם ההרשאה השהיית חברים
core-community-nickname-hold-line-breaks = כינוי לא יכול להכיל מעברי שורה או תווי בקרה
core-community-nickname-most-characters = כינוי יכול להכיל עד { $max } תווים
core-community-change-nickname-here = אי אפשר לשנות כאן את הכינוי שלך
core-community-only-change-nicknames-members = אפשר לשנות רק כינויים של חברים שמתחתיך, עם ההרשאה ניהול כינויים
core-community-do-not-outrank-member = אין לך דרגה גבוהה מהחבר/ה הזה
core-community-rescuing-stranded-members-requires = חילוץ חברים תקועים דורש סמכות להחלפת מפתחות (בעלים או הרחקת חברים)
core-community-rescue-requires-split-community = חילוץ דורש קהילה מפוצלת (אין מפתח ציבורי של בקרה)
core-community-dissolved-accepts-no-new = הקהילה הזו פורקה — היא לא מקבלת פעולות פיקוח חדשות
core-community-hide-message-channel = אי אפשר להסתיר את ההודעה הזו בערוץ הזה
core-community-hide-system-channel = אי אפשר להסתיר הודעות מערכת בערוץ הזה
core-community-only-owner-dissolve-community = רק הבעלים יכול לפרק קהילה
core-community-been-dissolved-cannot-founded = הקהילה הזו פורקה; אי אפשר לייסד אותה מחדש
core-community-founding-requires-ban-permission = ייסוד מחדש דורש את ההרשאה הרחקת חברים ודרגה גבוהה מכל חבר שהוסר
core-community-control-plane-too-deep = מישור הבקרה של הקהילה עמוק מכדי לקרוא אותו במלואו כרגע; הייסוד מחדש נעצר כדי שאף חבר לא יישאר מאחור.
core-community-do-member = אי אפשר לעשות את זה לחבר/ה הזה
core-community-move-them-voice-channel = יש להעביר אותם לערוץ קול
core-community-banned-from-community = הורחקת מהקהילה הזו
core-community-fragment-would-not-open = קטע לא נפתח, ואולי הוא העותק החדש ביותר — מסרבים לכתוב
core-community-no-relay-we-write = אף ממסר שאנחנו כותבים אליו לא ענה לקריאה
core-community-hold-fragments-refusing-rewrite = יש בידינו { $count } מתוך { $total } קטעים — מסרבים לכתוב מחדש קבוצה שלא קראנו במלואה
core-community-tombstone-published-but-relays = המצבה פורסמה אבל היא לא נמצאת בממסרים
core-community-admin-rights-synced-device = הרשאות הניהול שלך עדיין לא מסונכרנות במכשיר הזה — יש לפתוח מחדש את הקהילה ולנסות שוב
core-community-founded-mid-action-epoch = הקהילה יוסדה מחדש באמצע הפעולה (תקופה { $old } -> { $new }); יש לנסות שוב
core-community-hold-community-staff-write = אין לך את מפתח הכתיבה של צוות הקהילה הזו, ולכן עדיין אי אפשר לקדם לצוות
core-community-held-staff-write-key = מפתח הכתיבה של הצוות שנשמר בקהילה הזו פגום; יש לסנכרן מחדש לפני קידום
core-community-only-community-owner-grant = רק הבעלים של הקהילה יכול להעניק @admin
core-community-only-community-owner-revoke = רק הבעלים של הקהילה יכול לבטל @admin
core-community-managing-roles-needs-manage = ניהול תפקידים דורש את ההרשאה ניהול תפקידים
core-community-role-current-state-could = לא ניתן היה לשלוף את המצב הנוכחי של התפקיד הזה; יש לנסות שוב כשהממסרים יגישו את מישור הבקרה
core-community-holds-most-roles = קהילה יכולה להכיל עד { $max } תפקידים
core-community-there-no-room-beneath = אין מקום מתחת לתפקיד שלך לתפקיד חדש; קודם יש לסדר מחדש את התפקידים
core-community-give-role-permissions-hold = אי אפשר להעניק לתפקיד הרשאות שאין לך
core-community-only-edit-roles-beneath = אפשר לערוך רק תפקידים שמתחת לתפקיד שלך
core-community-role-channel-changed-once = אי אפשר לשנות את הערוץ של תפקיד אחרי שנוצר
core-community-move-permissions-hold = אי אפשר להעביר את "{ $role }": יש לו הרשאות שאין לך
core-community-still-uses-legacy-roster = הקהילה הזו עדיין משתמשת ברשימת החברים הישנה
core-community-roles-read-try-again = לא ניתן היה לקרוא את התפקידים של הקהילה; יש לנסות שוב
core-community-no-room-left-bottom = לא נשאר מקום בתחתית; קודם יש לסדר מחדש את התפקידים
core-community-only-move-roles-beneath = אפשר להעביר רק תפקידים שמתחת לתפקיד שלך, למקום שמתחת לתפקיד שלך
core-community-no-room-between-those-roles-move = אין מקום בין התפקידים האלה; קודם יש להזיז תפקיד שכן
core-community-moving-there-would-take = העברת "{ $role }" לשם תשלול אותו מחברים שאי אפשר להעניק להם אותו
core-community-only-delete-roles-beneath = אפשר למחוק רק תפקידים שמתחת לתפקיד שלך
core-community-give-everyone-permissions-hold = אי אפשר להעניק לכולם הרשאות שאין לך
core-community-only-channel-permissions-set = אפשר להגדיר לכל ערוץ רק הרשאות ערוץ
core-community-no-such-channel-category = אין ערוץ או קטגוריה כאלה
core-community-owner-holds-every-permission = הבעלים מחזיק בכל ההרשאות בכל מקום
core-community-only-set-permissions-hold = אפשר להגדיר רק הרשאות שיש לך, עבור תפקידים וחברים שמתחתיך
core-community-syncing-swaps-permissions-set = הסנכרון מחליף הרשאות שאי אפשר להגדיר; אפשר לבקש ממי שיכול
core-community-change-who-see-private = אי אפשר לשנות מי רואה את הערוץ הפרטי הזה: אין לך גישה אליו בעצמך.
core-community-device-hold-channel-key = למכשיר הזה אין את המפתח של הערוץ הזה
core-community-active-signer-account = המחתים הפעיל הוא לא של החשבון הזה
core-community-roster-read-whole-no-key-delivered = לא ניתן היה לקרוא את רשימת החברים במלואה; לא נמסר מפתח
core-community-only-owner-moves-community = רק הבעלים יכול להעביר קהילה לתפקידים החדשים
core-community-already-uses-new-roles = הקהילה הזו כבר משתמשת בתפקידים החדשים
core-community-moves-new-roles-most = אפשר להעביר קהילה לתפקידים החדשים עם עד { $max } ערוצים
core-community-too-many-roles-carry = יותר מדי תפקידים להעברה
core-community-the-control-plane-couldn-t-be = לא ניתן היה לקרוא את מישור הבקרה במלואו; שום דבר לא שונה
core-community-member-holds-permissions-their = לחבר/ה הזה יש הרשאות שאין לך, ולכן אי אפשר לשמור את ההחלטות שלו/ה; אפשר לבקש ממי שיש לו אותן
core-community-member-decided-more-than = לחבר/ה הזה יש יותר החלטות ממה שרשומה אחת יכולה לשמור; שום דבר לא שונה
core-community-member-earlier-record-being = הרשומה הקודמת של החבר/ה הזה לא מוגשת; שום דבר לא שונה, אפשר לנסות שוב עוד מעט
core-community-only-owner-sets-owner = רק הבעלים קובע את התפקידים של הבעלים
core-community-owner-holds-roles-only = לבעלים יש תפקידים רק במערכת התפקידים החדשה
core-community-only-change-roles-members = אפשר לשנות תפקידים רק של חברים שמתחתיך
core-community-grant-beneath-own-role = אי אפשר להעניק את "{ $role }": הוא לא מתחת לתפקיד שלך
core-community-remove-beneath-own-role = אי אפשר להסיר את "{ $role }": הוא לא מתחת לתפקיד שלך
core-community-member-holds-most-roles = חבר/ה יכול/ה להחזיק עד { $max } תפקידים
core-community-give-opens-access-someone = אי אפשר להעניק { $what }: זה פותח גישה ל-{ $channels } שאין לך גישה אליהם. מישהו עם גישה צריך לעשות את זה, או שקודם צריך לקבל גישה.
core-community-member-current-grant-could = לא ניתן היה לשלוף את ההענקה הנוכחית של החבר/ה הזה; יש לנסות שוב כשהממסרים יגישו את מישור הבקרה
core-community-editing-banlist-needs-ban = עריכת רשימת ההרחקות דורשת את ההרשאה הרחקת חברים
core-community-you-do-not-outrank-a-member = אין לך דרגה גבוהה מחבר/ה שההרחקה מכוונת אליו/ה
core-community-private-channel-details-sealed = הפרטים של הערוץ הפרטי הזה חתומים תחת מפתח שאין למכשיר הזה
core-community-history-read-full-try = לא ניתן היה לקרוא את ההיסטוריה של הקהילה הזו במלואה; יש לנסות שוב עוד רגע

core-move-relay-address = { $address } הוא לא כתובת ממסר
core-move-community-needs-least-one = לקהילה צריך להיות לפחות ממסר אחד
core-move-community-lists-most-relays = קהילה יכולה לרשום עד { $max } ממסרים
core-move-answer = { $relay } לא ענה
core-move-account-changed-during-move = החשבון השתנה במהלך ההעברה
core-move-accept-which-concord-community = { $relay } לא מקבל { $what }, ש-Concord דורשת לקהילה, ולכן שום דבר לא שונה. הוא ענה: { $error }
core-move-rate-limiting-check-relay = הוא הגביל את קצב הבדיקה, וממסר שמפיל תוכן שהוא קיבל תחת עומס יאבד פוסטים של הקהילה הזו כשהוא עמוס.
core-move-said-saved-test-but = { $relay } אמר ששמר { $what } לבדיקה אבל לא מגיש אותו בחזרה, ולכן שום דבר לא שונה.{ $load }
core-move-only-reached-over-device = אפשר להגיע אל { $relay } רק דרך { $kind }, והמכשיר הזה לא משתמש כרגע ב-{ $kind }, ולכן לא ניתן היה לבדוק אותו ושום דבר לא שונה.
core-move-checking = בודקים את { $relay }
core-move-checking-relays = בודקים { $count ->
    [one] ממסר אחד
    [two] שני ממסרים
   *[other] { $count } ממסרים
}
core-move-copying-message-history-far = מעתיקים היסטוריית הודעות ({ $count } עד עכשיו)
core-move-refused-some-message-history = { $relay } סירב לחלק מהיסטוריית ההודעות ({ $error })
core-move-catching-up-anything-posted = משלימים כל מה שפורסם בינתיים
core-move-channel-histories-read-whole = לא ניתן היה לקרוא { $count ->
    [one] היסטוריית ערוץ אחת
    [two] שתי היסטוריות ערוץ
   *[other] { $count } היסטוריות ערוץ
} במלואן מהממסרים הישנים, ולכן ייתכן שחלק מהפוסטים הישנים חסרים בחדשים
core-move-reading-community-from-relays = קוראים את הקהילה מהממסרים שלה
core-move-none-relays-could-read = לא ניתן היה לקרוא אף אחד מהממסרים שלה
core-move-read-end = לא ניתן היה לקרוא את { $relay } עד הסוף
core-move-read-whole = לא ניתן היה לקרוא אותה במלואה
core-move-community-rules-read-full = לא ניתן היה לקרוא את הכללים של הקהילה הזו במלואם ({ $error }), ולכן שום דבר לא שונה.
core-move-parts-community-history-read = לא ניתן היה לקרוא { $count ->
    [one] חלק אחד
    [two] שני חלקים
   *[other] { $count } חלקים
} מהיסטוריית הקהילה במלואם מהממסרים הישנים שלה
core-move-copying-community-structure = מעתיקים את מבנה הקהילה
core-move-accept-all-community-events = { $relay } לא קיבל את כל האירועים של הקהילה, ולכן שום דבר לא שונה. הוא ענה: { $error }
core-move-confirming-holds = מוודאים ש-{ $relay } מחזיק בה
core-move-accepted-community-events-but = { $relay } קיבל את האירועים של הקהילה אבל לא מגיש את כולם בחזרה, ולכן שום דבר לא שונה.
core-move-announcing-move = מכריזים על ההעברה
core-move-community-no-longer-held = הקהילה הזו כבר לא בידינו
core-move-community-relays-changed-while = הממסרים של הקהילה השתנו בזמן ההעברה, ולכן לא הוכרז דבר; יש לנסות שוב
core-move-none-current-relays-took = אף אחד מהממסרים הנוכחיים לא קיבל את ההכרזה, ולכן חברים לא יכלו לדעת על ההעברה ושום דבר לא שונה ({ $error })
core-move-take-announcement = { $relay } לא קיבל את ההכרזה ({ $error })
core-move-updating-community-list = מעדכנים את רשימת הקהילות שלך

core-channel-join-calls-channel = אי אפשר להצטרף לשיחות בערוץ הזה
core-channel-only-channel-writers-post = רק כותבי הערוץ הזה יכולים לפרסם כאן

core-crypto-account-changed-before-write = החשבון השתנה לפני הכתיבה הזו; המפתח שלו כבר לא פתוח
core-crypto-decryption-failed-wrong-key = הפענוח נכשל (מפתח שגוי או נתונים פגומים)
core-crypto-account-key-derivation-from = גזירת המפתח של החשבון הזה היא מגרסה חדשה יותר של Vector; יש לעדכן כדי לבטל את הנעילה
core-crypto-account-key-derivation-record = רשומת גזירת המפתח של החשבון הזה פגומה
core-crypto-account-encryption-changed-while = ההצפנה של החשבון הזה השתנתה בזמן ביטול הנעילה; יש להזין שוב את ה-PIN
core-crypto-incorrect-password = סיסמה שגויה
core-crypto-encryption-failed = ההצפנה נכשלה: { $error }
core-crypto-file-too-large-encrypt = הקובץ גדול מכדי להצפין כקובץ מצורף אחד (מעל 64 GiB)
core-crypto-refusing-download-name-outside = מסרבים לשם הורדה מחוץ לתיקיית ההורדות
core-crypto-file-changed-while-being = הקובץ השתנה בזמן שנשלח. יש לצרף אותו שוב כדי לשלוח.

core-delete-account-changed-before-deletion = החשבון השתנה לפני שהמחיקה נחתמה

core-emoji-pack-not-found-any = החבילה לא נמצאה באף ממסר
core-emoji-equip-most-packs-remove = אפשר להפעיל עד { $max } חבילות. אפשר להסיר אחת כדי להוסיף אחרת.
core-emoji-pack-hold-most-emojis = חבילה יכולה להכיל עד { $max } אמוג'ים.
core-emoji-cannot-delete-pack-own = אי אפשר למחוק חבילה שאינה שלך
core-emoji-account-swapped-during-reorder = החשבון הוחלף בזמן סידור מחדש — בוטל

core-send-too-large-send-once = גדול מדי לשליחה: { $size } אחרי הצפנה, וממסרים מקבלים לכל היותר 64 KB
core-send-read-file = לא ניתן היה לקרוא את הקובץ: { $error }
core-send-upload-failed = ההעלאה נכשלה:
core-send-upload-failed-error = ההעלאה נכשלה: { $error }
core-send-no-relay-accepted-message = אף ממסר לא קיבל את ההודעה.
core-send-failed-send-dm-after = שליחת ההודעה הפרטית נכשלה אחרי { $max } ניסיונות (אף ממסר לא קיבל את ה-gift-wrap)
core-send-invalid-npub = npub לא תקין: { $error }

core-i2p-service-port-i2p-sam = השירות בפורט { $port } הוא לא גשר SAM של I2P.
core-i2p-sam-port = SAM { $version } בפורט { $port }
core-i2p-not-answering = לא עונה
core-i2p-building = בונים… { $seconds } שנ׳
core-i2p-off-i2p-only = כבוי (I2P בלבד)
core-i2p-no-outproxy-answering = אף Outproxy לא עונה
core-i2p-through = דרך { $name }
core-i2p-not-used-yet = עדיין לא בשימוש
core-i2p-reach-i2p-router-127 = אי אפשר להגיע לנתב I2P שלך ב-127.0.0.1:{ $port }.
core-i2p-router-open-session = הנתב שלך לא הצליח לפתוח סשן: { $error }
core-i2p-lost-i2p-session-reconnecting = סשן ה-I2P אבד. מתחברים מחדש.
core-i2p-refused-port = פורט { $port } נדחה ({ $code })
core-i2p-busy = עסוק ({ $code })
core-i2p-router-closed-session = הנתב סגר את הסשן
core-i2p-router-closed-connection = הנתב סגר את החיבור
core-i2p-no-router-answered-port = אף נתב לא ענה בפורט { $port }
core-i2p-found-router-sam = נמצא נתב. SAM { $version }.
core-i2p-no-router-answered-on-this-port = אף נתב לא ענה בפורט הזה.
core-i2p-port-sam-bridge = הפורט הזה הוא לא גשר SAM.
core-i2p-router-asks-sam-username = הנתב שלך מבקש שם משתמש וסיסמה של SAM.
core-i2p-router-turned-down-sam = הנתב שלך דחה את שם המשתמש או הסיסמה של SAM.
core-i2p-router-sam-too-old = ה-SAM של הנתב שלך ישן מדי. Vector דורשת גרסה 3.2 ומעלה.
core-i2p-router-speaks-sam-vector = הנתב שלך מדבר SAM { $version }. Vector דורשת גרסה 3.2 ומעלה.
core-i2p-looking = מחפשים…
core-i2p-tunnels = מנהרות
core-i2p-ready = מוכן
core-i2p-waiting = ממתינים…

core-image-svg-images-supported-use = תמונות SVG לא נתמכות; יש להשתמש ב-PNG, ב-JPEG, ב-GIF או ב-WebP
core-image-not-image-vector-read = זו לא תמונה ש-Vector יכולה לקרוא (PNG, JPEG, GIF או WebP)
core-image-read-strip-metadata = לא ניתן היה לקרוא את ה-{ $format } הזה כדי להסיר ממנו מטא-נתונים
core-image-x-too-many-pixels = התמונה הזו היא { $width }x{ $height }: יותר מדי פיקסלים לקידוד מחדש
core-image-brought-under-kb = אי אפשר להקטין את התמונה הזו מתחת ל-{ $size } KB
core-image-gif-declares-x-canvas = ה-GIF הזה מצהיר על קנבס של { $width }x{ $height }; המקסימום הוא 4096x4096

core-inbox-i2p-only-their-inbox = מצב I2P בלבד פעיל, ולכן ממסרי תיבת הדואר שלהם כבויים.
core-inbox-their-inbox-relays-only = אפשר להגיע לממסרי תיבת הדואר שלהם רק דרך { $network }.
core-inbox-none-their-inbox-relays = אי אפשר להגיע לאף אחד מממסרי תיבת הדואר שלהם ברשת הזו.
core-inbox-i2p-only-vector-find = מצב I2P בלבד פעיל, ולכן Vector לא יכולה למצוא את ממסרי תיבת הדואר שלהם.
core-inbox-vector-find-their-inbox = Vector לא יכולה למצוא את ממסרי תיבת הדואר שלהם ברשת הזו.

core-app-dms-no-per-message = להודעות פרטיות אין תפוגה לכל הודעה
core-app-only-own-author-withdraw = רק מי שכתב/ה תגובה יכול/ה למשוך אותה
core-app-empty-image-file = קובץ תמונה ריק
core-app-no-blossom-servers-configured = לא הוגדרו שרתי Blossom
core-app-not-vector-invite-link = זה לא קישור הזמנה של Vector
core-app-community-been-dissolved-invite = הקהילה הזו פורקה — ההזמנה הוסרה
core-app-npub-hex-pubkey = { $bot } הוא לא npub או מפתח ציבורי בהקסדצימלי
core-app-empty-file = קובץ ריק
core-app-community-been-dissolved = הקהילה הזו פורקה
core-app-reacted-message-not-found = ההודעה שהגיבו אליה לא נמצאה
core-app-message-not-found-already = ההודעה לא נמצאה (אולי כבר נמחקה?)
core-app-no-such-channel-community = אין ערוץ כזה בקהילה הזו
core-app-private-channel-no-key = לערוץ הפרטי הזה עדיין אין מפתח (ממתין למסירת מפתח חדש)
core-app-moderation-tools-require-concord = כלי פיקוח דורשים קהילת Concord v2
core-app-policies-require-concord-v2 = מדיניות דורשת קהילת Concord v2
core-app-policy-exceeds-maximum-document = המדיניות חורגת מגודל המסמך המרבי
core-app-none-relays-answered = אף אחד מהממסרים שלך לא ענה
core-app-founding-requires-concord-v2 = ייסוד מחדש דורש קהילת Concord v2
core-app-kicking-requires-concord-v2 = הוצאת חברים דורשת קהילת Concord v2
core-app-pins-only-available-concord = הצמדות זמינות רק בקהילות Concord v2
core-app-message-not-pinned = ההודעה הזו לא מוצמדת
core-app-pin-carries-no-attachment = להצמדה הזו אין קובץ מצורף
core-app-roles-need-concord-v2 = תפקידים דורשים קהילת Concord v2
core-app-new-roles-channel-access = בתפקידים החדשים, הגישה לערוץ מוגדרת בערוץ עצמו
core-app-needs-concord-v2-community = זה דורש קהילת Concord v2
core-app-rescuing-requires-concord-v2 = חילוץ דורש קהילת Concord v2
core-app-community-image-url-refused = כתובת תמונת הקהילה נדחתה: { $error }
core-app-community-image-too-large = תמונת הקהילה גדולה מדי
core-app-community-image-failed-integrity = תמונת הקהילה נכשלה בבדיקת השלמות
core-app-relay-address = { $relay } הוא לא כתובת ממסר
core-app-voice-relay-https-address = { $relay }: ממסר קול הוא כתובת https://
core-app-most-voice-relays = עד { $max } ממסרי קול
core-app-join-leave-messages-go = הודעות הצטרפות ועזיבה נשלחות לערוץ צ'אט
core-app-new-members-start-public = חברים חדשים מתחילים בערוץ טקסט או פורום ציבורי
core-app-send-uncompressed-share = { $error }; אפשר לשלוח בלי דחיסה כדי לשתף כמו שהוא
core-app-invalid-nsec = nsec לא תקין: { $error }

core-media-file-changed-while-being = הקובץ השתנה בזמן שהועבר פנימה
core-media-keep-file = לא ניתן היה לשמור את הקובץ: { $error }

core-net-only-http-urls-allowed = מותרות רק כתובות HTTP(S)
core-net-private-internal-ip-addresses = כתובות IP פרטיות או פנימיות אסורות
core-net-local-hostnames-not-allowed = שמות מארח מקומיים אסורים
core-net-vector-open-local-proxy = Vector לא הצליחה לפתוח את הפרוקסי המקומי שלה.
core-net-network-changed = הרשת השתנתה.

core-embed-not-post-article-video = זה לא הפניה לפוסט, למאמר או לסרטון
core-embed-not-found-any-relay = לא נמצא באף ממסר
core-embed-repost-say-what-reposted = הפוסט החוזר הזה לא מציין מה שותף מחדש
core-embed-reposted-post-wasn-found = הפוסט ששותף מחדש לא נמצא
core-embed-unsupported-nostr-event-kind = אירוע Nostr לא נתמך (סוג { $kind })

core-notify-sent-message = נשלחה הודעה
core-notify-sent-you-a-message = נשלחה אליך הודעה
core-notify-new-message = הודעה חדשה
core-notify-received-message = התקבלה הודעה

core-pins-pin-up-chats-unpin = אפשר להצמיד עד { $max } צ'אטים — קודם יש לבטל הצמדה של אחד
core-pins-chat-not-pinned = הצ'אט הזה לא מוצמד

core-profile-relays-one-vector-read = הפרופיל שלך בממסרים הוא לא כזה ש-Vector יכולה לקרוא, ולכן הוא נשאר כמו שהוא
core-profile-find-profile-relays = לא ניתן היה למצוא את הפרופיל שלך בממסרים שלך
core-profile-read-profile-from-relays = לא ניתן היה לקרוא את הפרופיל שלך מהממסרים שלך

core-rail-arranged-newer-version-vector = הסרגל הזה סודר על ידי גרסה חדשה יותר של Vector
core-rail-holds-most-folders = סרגל יכול להכיל עד { $max } תיקיות
core-rail-no-such-folder = אין תיקייה כזו
core-rail-no-such-row = אין שורה כזו
core-rail-no-such-community = אין קהילה כזו

core-download-file-exceeds-maximum-download = הקובץ חורג מגודל ההורדה המרבי
core-download-cancelled = ההורדה בוטלה
core-download-failed-prepare-download = ההכנה להורדה נכשלה
core-download-failed-save-download = שמירת ההורדה נכשלה

core-expiry-message-already-expired = תוקף ההודעה הזו כבר פג

core-signer-network-changed-try-again = הרשת השתנתה. יש לנסות שוב.
core-signer-connected-yet = המחתים שלך עדיין לא מחובר.
core-signer-invalid-bunker-url = כתובת bunker לא תקינה: { $error }

core-start-pinned = אי אפשר להצמיד את זה
core-start-pins-were-arranged-newer = ההצמדות שלך סודרו על ידי גרסה חדשה יותר של Vector; יש לעדכן כדי לשנות אותן
core-start-holds-up-pins = בתפריט הראשי אפשר להצמיד עד { $max } פריטים

core-sync-archive-full-chats = הארכיון מלא ({ $max } צ'אטים)
core-sync-still-syncing-settings-try = ההגדרות שלך עדיין מסתנכרנות, אפשר לנסות שוב עוד רגע
core-sync-list-full-would-no = הרשימה הזו מלאה: היא כבר לא תיכנס באירוע אחד

core-tor-exit-timed-out-reaching = ה-Exit של Tor חרג מהזמן בניסיון להגיע לשרת הזה.
core-tor-timed-out-building-path = Tor חרג מהזמן בבניית נתיב. יש לנסות שוב.
core-tor-server-refused-connection-from = השרת הזה סירב לחיבור מ-Tor.
core-tor-no-tor-exit-allows = אף Exit של Tor לא מאפשר את הפורט הזה.
core-tor-exit-find-server = ה-Exit של Tor לא הצליח למצוא את השרת הזה.
core-tor-exit-reach-server = ה-Exit של Tor לא הצליח להגיע לשרת הזה.
core-tor-server-closed-connection = השרת הזה סגר את החיבור.
core-tor-relays-busy-try-again = ממסרי Tor עסוקים. יש לנסות שוב.
core-tor-onion-service-found = שירות ה-Onion הזה לא נמצא.
core-tor-onion-service-online-right = שירות ה-Onion הזה לא מחובר כרגע.
core-tor-reach-onion-service = לא ניתן היה להגיע לשירות ה-Onion הזה.
core-tor-onion-service-answered-incorrectly = שירות ה-Onion הזה ענה בצורה שגויה.
core-tor-onion-service-needs-key = שירות ה-Onion הזה דורש מפתח שאין ל-Vector.
core-tor-onion-address-valid = כתובת ה-Onion הזו לא תקינה.
core-tor-reach-server = Tor לא הצליח להגיע לשרת הזה.
core-tor-needs-data-directories = Tor צריך את תיקיות הנתונים שלו.
core-tor-timed-out-after = Tor חרג מהזמן אחרי { $seconds } שנ׳.
core-tor-closed-connection = Tor סגר את החיבור.
core-tor-program-port-tor = התוכנה בפורט הזה היא לא Tor.
core-tor-refused-vector-connection = Tor סירב לחיבור של Vector.
core-tor-answered-incorrectly = Tor ענה בצורה שגויה.
core-tor-exit-policy-refused-connection = מדיניות ה-Exit של Tor סירבה לחיבור הזה.
core-tor-exit-reach-server-network = ה-Exit של Tor לא הצליח להגיע לרשת של השרת הזה.
core-tor-onion-service-descriptor-invalid = התיאור (descriptor) של שירות ה-Onion הזה לא תקין.
core-tor-waiting-tor-port-open = ממתינים ל-Tor בפורט { $port }. יש לפתוח את Tor Browser או להפעיל את tor.
core-tor-waiting-tor-open-tor = ממתינים ל-Tor. יש לפתוח את Tor Browser או להפעיל את tor.
core-tor-vector-built-without-tor = Vector נבנתה בלי התכונה `tor`.
core-tor-install-via-brew-install = יש להתקין באמצעות `brew install obfs4proxy`.
core-tor-install-via-apt-install = יש להתקין באמצעות `apt install obfs4proxy` (או מנהל החבילות של ההפצה שלך).
core-tor-download-obfs4proxy-exe-from = יש להוריד את `obfs4proxy.exe` מ-torproject.org ולהוסיף אותו ל-PATH.
core-tor-obfs4-supported-android-yet = Obfs4 עדיין לא נתמך באנדרואיד.
core-tor-install-obfs4proxy-platform-add = יש להתקין את `obfs4proxy` עבור הפלטפורמה שלך ולהוסיף אותו ל-PATH.
core-tor-obfs4-bridges-configured-but = הוגדרו גשרי Obfs4 אבל `obfs4proxy` (או `lyrebird`) לא נמצא. { $hint }
core-tor-not-running = Tor לא פועל

core-transfer-code-look-right-number = הקוד לא נראה תקין. הוא מספר ושלוש מילים, כמו 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" היא לא אחת ממילות הקוד. כדאי לבדוק את האיות.
core-transfer-account-no-key-device = לחשבון הזה אין מפתח במכשיר הזה להעברה
core-transfer-newer-transfer-replaced-one = העברה חדשה יותר החליפה את זו
core-transfer-no-transfer-running = אין העברה פעילה
core-transfer-codes-match-check-code = הקודים לא תאמו. כדאי לבדוק את הקוד ולנסות שוב.
core-transfer-another-device-tried-use = מכשיר אחר ניסה להשתמש בקוד הזה, ולכן ההעברה נעצרה. יש להתחיל מחדש עם קוד חדש.
core-transfer-both-devices-signed-new = שני המכשירים מחוברים. במכשיר החדש יש לבחור ״התחברות עם מכשיר אחר״ במסך ההתחברות.
core-transfer-neither-device-signed-signed = אף אחד מהמכשירים לא מחובר. במכשיר המחובר יש לפתוח את ההגדרות ולבחור ״התחברות במכשיר אחר״.
core-transfer-other-device-running-different = במכשיר השני פועלת גרסה אחרת של Vector. יש לעדכן את שניהם ולנסות שוב.
core-transfer-declined-other-device = ההעברה נדחתה במכשיר השני שלך.
core-transfer-account-arrive-intact-nothing = החשבון לא הגיע שלם, ולכן שום דבר לא נשמר. יש לנסות שוב.
core-transfer-number-entered-wrong-too = המספר הוזן באופן שגוי יותר מדי פעמים. יש להתחיל מחדש.
core-transfer-something-went-wrong-between = משהו השתבש בין המכשירים. יש לנסות שוב.
core-transfer-both-devices-same-side = שני המכשירים באותו צד של ההעברה. אחד צריך להיות מחובר והשני חדש.
core-transfer-the-number-was-entered-wrong-too = המספר הוזן באופן שגוי יותר מדי פעמים במכשיר השני שלך. יש להתחיל מחדש.
core-transfer-other-device-stopped-waiting = המכשיר השני שלך הפסיק להמתין. יש להתחיל מחדש.
core-transfer-cancelled-other-device = ההעברה בוטלה במכשיר השני שלך.
core-transfer-lost-connection-relays-check = החיבור לממסרים אבד. כדאי לבדוק את החיבור ואת השעון של המכשיר.
core-transfer-nothing-happened-while-transfer = לא קרה דבר במשך זמן מה, ולכן ההעברה נעצרה. אפשר להתחיל מחדש כשנוח.
core-transfer-code-expired-start-again = תוקף הקוד פג. יש להתחיל מחדש כדי לקבל קוד חדש.
core-transfer-reach-relays-check-connection = לא ניתן היה להגיע לממסרים. כדאי לבדוק את החיבור ולנסות שוב.

core-network-valid-server-address = זו לא כתובת שרת תקינה.
core-network-enter-b32-i2p-address = יש להזין כתובת .b32.i2p.
core-network-enter-onion-address = יש להזין כתובת .onion.
core-network-addresses-supported-yet = כתובות { $kind } עדיין לא נתמכות.
core-network-already-running = רשת כבר פועלת.
core-network-add-up-8-outproxies = אפשר להוסיף עד 8 Outproxies.
core-network-enter-name-up-32 = יש להזין שם של עד 32 תווים.
core-network-enter-b32-i2p-i2p = יש להזין כתובת .b32.i2p או .i2p.
core-network-outproxy-already-list = ה-Outproxy הזה כבר ברשימה.
core-network-keep-one-outproxy-turn = יש להשאיר Outproxy אחד פעיל, או להפעיל I2P בלבד.
core-network-save-applies-until-vector = לא ניתן היה לשמור את זה. זה חל עד ש-Vector תופעל מחדש.
core-network-vector-still-connecting = Vector עדיין מתחברת.
core-network-still-connecting = { $network } עדיין מתחבר.
core-network-cant-reach-tor = אי אפשר להגיע אל Tor ב-127.0.0.1:{ $port }.
core-network-i2p-name-router-address = שם ה-I2P הזה לא נמצא בפנקס הכתובות של הנתב שלך. יש להשתמש בכתובת ה-.b32.i2p שלו.
core-network-i2p-address-online-right = כתובת ה-I2P הזו לא מחוברת כרגע.
core-network-outproxy-reach-server = ה-Outproxy { $name } לא הצליח להגיע לשרת הזה.
core-network-no-outproxy-here-allows = אף Outproxy כאן לא מאפשר את פורט { $port }.
core-network-timed-out = חרג מהזמן.
core-network-use-wss-ws-i2p = יש להשתמש ב-wss://, או ב-ws:// עבור כתובת .i2p או .onion.
core-network-relay-url-must-include = כתובת הממסר חייבת לכלול מארח
core-network-server-only-reachable-over = אפשר להגיע לשרת הזה רק דרך { $network }.
core-network-vector-reach-addresses-yet = Vector עדיין לא יכולה להגיע לכתובות { $network }.
core-network-i2p-only-server-off = מצב I2P בלבד פעיל, ולכן השרת הזה כבוי.
core-network-i2p-reach-bare-ip = I2P לא יכול להגיע לכתובת IP גולמית.
core-network-local-addresses-reachable-over = אי אפשר להגיע לכתובות מקומיות דרך I2P.
core-network-blocked = חסום: { $detail }
core-network-inside = בתוך { $network }
core-network-through-onion-address = דרך כתובת ה-Onion שלו
core-network-through-i2p-address = דרך כתובת ה-I2P שלו
core-network-through-tor = דרך Tor
core-network-through-outproxy = דרך ה-Outproxy { $name }
core-network-through-an-outproxy = דרך Outproxy
core-network-build-include = הגרסה הזו לא כוללת את { $network }.
core-network-look-up-i2p-only = אי אפשר לחפש אותה במצב I2P בלבד.
core-network-relay-no-onion-address = הממסר הזה לא מפרסם כתובת Onion.
core-network-relay-no-i2p-address = הממסר הזה לא מפרסם כתובת I2P.
core-network-relay-onion-address = הממסר הזה מפרסם כתובת Onion.
core-network-relay-i2p-address = הממסר הזה מפרסם כתובת I2P.
core-network-checked-serves = נבדק. הוא משרת את { $host }.
core-network-address-serve-vector-use = הכתובת הזו לא משרתת את { $host }. Vector לא תשתמש בה.
core-network-connect-check-address = יש להתחבר ל-{ $network } כדי לבדוק את הכתובת הזו.
core-network-server-no-onion-address = לשרת הזה עדיין אין כתובת Onion.
core-network-server-no-i2p-address = לשרת הזה עדיין אין כתובת I2P.
core-network-cancelled = בוטל.

core-wallpaper-image-too-large-mb = התמונה גדולה מדי ({ $size } MB). הגודל המרבי של טפט הוא { $max } MB.
core-wallpaper-wallpapers-must-image-files = טפטים חייבים להיות קובצי תמונה.
core-wallpaper-svg-too-complex-use = קובץ ה-SVG הזה מורכב מדי לשימוש כטפט.
core-wallpaper-no-wallpaper-preview-publish = אין תצוגה מקדימה של טפט לפרסום. קודם יש לבחור תמונה.
core-wallpaper-upload-failed = העלאת הטפט נכשלה: { $error }
core-wallpaper-send-wallpaper-check-relays = לא ניתן היה לשלוח את הטפט. כדאי לבדוק שהממסרים שאת/ה ואיש הקשר חולקים נגישים, ולנסות שוב. ({ $error })
core-wallpaper-download-failed = הורדת הטפט נכשלה: { $error }
core-wallpaper-remove-wallpaper-check-relays = לא ניתן היה להסיר את הטפט. כדאי לבדוק שהממסרים שאת/ה ואיש הקשר חולקים נגישים, ולנסות שוב. ({ $error })

core-permission-read-clipboard = קריאת הלוח
core-permission-write-clipboard = כתיבה ללוח
core-permission-autoplay-media = ניגון אוטומטי של מדיה
core-permission-screen-capture = לכידת מסך
core-permission-midi-devices = התקני MIDI
core-permission-keep-screen = השארת המסך דלוק
core-permission-speaker-selection = בחירת רמקול
core-permission-light-sensor = חיישן אור
core-permission-access-microphone-voice-chat = גישה למיקרופון לשיחת קול או הקלטה
core-permission-access-camera-video-calls = גישה למצלמה לשיחות וידאו או תמונות
core-permission-access-device-location = גישה למיקום המכשיר
core-permission-read-text-from-clipboard = קריאת טקסט מהלוח
core-permission-copy-text-clipboard = העתקת טקסט ללוח
core-permission-enter-fullscreen-mode = מעבר למצב מסך מלא
core-permission-automatically-play-audio-video = ניגון אוטומטי של שמע ווידאו
core-permission-capture-screen-window = לכידת המסך או החלון
core-permission-connect-midi-instruments-controllers = התחברות לכלי נגינה ובקרים של MIDI
core-permission-play-video-floating-window = ניגון וידאו בחלון צף
core-permission-prevent-screen-from-sleeping = מניעת כיבוי של המסך
core-permission-choose-which-speaker-use = בחירת הרמקול לשמע
core-permission-detect-device-acceleration-movement = זיהוי תאוצה ותנועה של המכשיר
core-permission-detect-device-rotation-orientation = זיהוי סיבוב וכיוון של המכשיר
core-permission-access-compass-magnetic-field = גישה לנתוני מצפן ושדה מגנטי
core-permission-detect-ambient-light-levels = זיהוי רמות אור בסביבה
core-permission-connect-bluetooth-devices = התחברות להתקני Bluetooth
core-permission-camera = מצלמה
core-permission-location = מיקום
core-permission-fullscreen = מסך מלא
core-permission-accelerometer = מד תאוצה
core-permission-gyroscope = ג'ירוסקופ
core-permission-magnetometer = מגנטומטר
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = רישום שומר על מזהה האפליקציה שלו
core-miniapp-only-publisher-edit-listing = רק המפרסם שלו יכול לערוך את הרישום הזה
core-miniapp-realtime-unavailable = זמן אמת לא זמין: { $error }
core-miniapp-not-community-channel = זה לא ערוץ של קהילה
core-miniapp-invalid-mini-app = Mini App לא תקינה: { $error }
core-miniapp-invalid-manifest-too-large = מניפסט לא תקין: גדול מדי
core-miniapp-invalid-manifest = מניפסט לא תקין: { $error }
core-search-prepare-failed = הכנת שאילתת החיפוש נכשלה: { $error }
core-search-query-failed = הרצת שאילתת החיפוש נכשלה: { $error }
core-signer-not-answering = המחתים לא עונה. כדאי לוודא שהוא פתוח ומחובר.
core-signer-undecided = המחתים לא קיבל תשובה בזמן. יש לאשר שם את הבקשה ואז לנסות שוב.
core-signer-relays-unreachable = לא ניתן היה להגיע לאף ממסר של המחתים. כדאי לבדוק את החיבור.
core-signer-declined = המחתים דחה את זה.
core-signer-dismissed = המחתים נסגר לפני שהחזיר תשובה.
core-signer-needs-foreground = המחתים צריך אישור ממך. יש לפתוח את Vector ולנסות שוב.
core-signer-missing = אפליקציית המחתים כבר לא מותקנת. יש להתקין אותה מחדש ואז לנסות שוב.
