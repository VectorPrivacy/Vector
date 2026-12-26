policies-relaxed = מקל
    .desc = שתי התאמות בהודעה אחת לפני שהוא מגיב, ברמת ודאות נמוכה יותר.
policies-balanced = מאוזן
    .desc = התאמה אחת מספיקה, ברמת הוודאות של התבנית עצמה.
policies-strict = מחמיר
    .desc = התאמה אחת מספיקה, ברמת ודאות גבוהה יותר.
policies-sensitivity = רגישות
policies-sensitivity-intro = הרגישות קובעת כמה צריך כדי להפעיל כלל, ואיזו ודאות יש בתוצאה.
policies-sensitivity-relaxed = מקל: שתי התאמות בהודעה אחת, ברמת ודאות נמוכה יותר.
policies-sensitivity-balanced = מאוזן: התאמה אחת, ברמת הוודאות של התבנית עצמה.
policies-sensitivity-strict = מחמיר: התאמה אחת, ברמת ודאות גבוהה יותר.
policies-not-ready = המדיניות הזו עדיין לא מוכנה.
policies-no-rules = צריך להוסיף לפחות כלל אחד לפני התצוגה המקדימה.
policies-no-domains = באחד הכללים שלך אין דומיינים.
policies-no-words = באחד הכללים שלך אין מילים.
policies-invalid = המדיניות הזו לא תקינה.
policies-save-failed = לא ניתן היה לשמור את המדיניות
policies-builtin = ברירות המחדל של Vector
policies-builtin-running = מזהה גלי פשיטה · פועל
policies-builtin-replaced = הוחלף בגרסה שלך שלמטה.
policies-inspect = הצגת הכללים
policies-active = { $count ->
    [one] כלל אחד · פעיל
    [two] שני כללים · פעילים
   *[other] { $count } כללים · פעילים
}
policies-paused = { $count ->
    [one] כלל אחד · מושהה
    [two] שני כללים · מושהים
   *[other] { $count } כללים · מושהים
}
policies-not-running = לא פועל: { $reason }
policies-not-running-invalid = לא פועל: לא תקין
policies-templates = התחלה מתבנית
policies-catches = תופס: { $example }
policies-after-another = רק אחרי שכלל אחר מופעל
policies-no-channels = בקהילה הזו אין ערוצים.
policies-loading-channels = טוען ערוצים…
policies-words-placeholder = מילה אחת בכל שורה
policies-spoiler-placeholder = מסנן ספוילרים
policies-preview-failed = לא מוכן: { $reason }
policies-preview-head = ב-7 הימים האחרונים זה היה מסמן { $count ->
    [one] <b>{ $count }</b> חבר/ה
    [two] <b>{ $count }</b> חברים
   *[other] <b>{ $count }</b> חברים
} ומצטט { $cited ->
    [one] <b>{ $cited }</b> הודעה
    [two] <b>{ $cited }</b> הודעות
   *[other] <b>{ $cited }</b> הודעות
}.
policies-preview-nothing = { $count ->
    [one] נבדקה הודעה אחת, ושום דבר לא הפעיל את הכלל הזה. בדרך כלל זו חדשה טובה, אבל זה גם אומר שהתצוגה המקדימה לא יכולה להגיד אם הכלל עובד. כדאי לנסות מילה שידוע שמישהו השתמש בה.
    [two] נבדקו שתי הודעות, ושום דבר לא הפעיל את הכלל הזה. בדרך כלל זו חדשה טובה, אבל זה גם אומר שהתצוגה המקדימה לא יכולה להגיד אם הכלל עובד. כדאי לנסות מילה שידוע שמישהו השתמש בה.
   *[other] נבדקו { $count } הודעות, ושום דבר לא הפעיל את הכלל הזה. בדרך כלל זו חדשה טובה, אבל זה גם אומר שהתצוגה המקדימה לא יכולה להגיד אם הכלל עובד. כדאי לנסות מילה שידוע שמישהו השתמש בה.
}
policies-shielded-name = { $count ->
    [one] { $name } (הודעה אחת)
    [two] { $name } (שתי הודעות)
   *[other] { $name } ({ $count } הודעות)
}
policies-shielded = { $count ->
    [one] חבר/ה מהימן/ה אחד/ת גם התאימו לכלל הזה ונחסכו רק בגלל המעמד שלהם: { $names }. אם הכלל נועד לפורעים, הוא תופס שיחה רגילה.
    [two] שני חברים מהימנים גם התאימו לכלל הזה ונחסכו רק בגלל המעמד שלהם: { $names }. אם הכלל נועד לפורעים, הוא תופס שיחה רגילה.
   *[other] { $count } חברים מהימנים גם התאימו לכלל הזה ונחסכו רק בגלל המעמד שלהם: { $names }. אם הכלל נועד לפורעים, הוא תופס שיחה רגילה.
}
policies-unchecked = לא נבדק כאן: { $rules }
policies-suspected = { $score } · חשוד
policies-provable = { $score } · ניתן להוכחה
policies-checking = בודק היסטוריה אמיתית…
policies-preview = תצוגה מקדימה על היסטוריה אמיתית
policies-enable = הפעלת המדיניות הזו
policies-preview-first = תצוגה מקדימה לפני ההפעלה
