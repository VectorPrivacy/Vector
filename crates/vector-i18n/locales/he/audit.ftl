audit-family-all = כל הפעולות
audit-family-community = קהילה
audit-family-roles = תפקידים
audit-family-members = חברים
audit-family-channels = ערוצים
audit-family-messages = הודעות
audit-family-voice = קול

audit-someone = מישהו
audit-deleted-role = תפקיד שנמחק
audit-private-channel = ערוץ פרטי
audit-unknown-category = קטגוריה
audit-permission-unknown = הרשאה { $bit }

audit-community-create = הקהילה נוצרה על ידי { $actor }
audit-community-update = הקהילה עודכנה על ידי { $actor }
audit-roles-activate = מעבר הקהילה לתפקידים החדשים על ידי { $actor }
audit-everyone-update = שינוי ההרשאות של { $role } על ידי { $actor }
audit-role-create = יצירת התפקיד { $role } על ידי { $actor }
audit-role-update = עדכון התפקיד { $role } על ידי { $actor }
audit-role-delete = מחיקת התפקיד { $role } על ידי { $actor }
audit-member-role-give = מתן התפקיד { $role } ל-{ $member } על ידי { $actor }
audit-member-role-take = הסרת { $role } מ-{ $member } על ידי { $actor }
audit-member-roles-update = שינוי התפקידים של { $member } על ידי { $actor }
audit-member-ban = הרחקת { $member } על ידי { $actor }
audit-member-unban = ביטול הרחקה של { $member } על ידי { $actor }
audit-banlist-update = עדכון רשימת ההרחקות על ידי { $actor }
audit-member-kick = הוצאת { $member } על ידי { $actor }
audit-member-timeout = השהיית { $member } על ידי { $actor }
audit-member-timeout-until = השהיית { $member } עד { $until } על ידי { $actor }
audit-member-timeout-remove = ביטול ההשהיה של { $member } על ידי { $actor }
audit-nick-set-own = קביעת הכינוי { $nick } על ידי { $actor }
audit-nick-set = קביעת הכינוי של { $member } ל-{ $nick } על ידי { $actor }
audit-nick-remove-own = הסרת הכינוי על ידי { $actor }
audit-nick-remove = הסרת הכינוי של { $member } על ידי { $actor }
audit-channel-create = יצירת הערוץ { $channel } על ידי { $actor }
audit-channel-create-private = יצירת הערוץ הפרטי { $channel } על ידי { $actor }
audit-channel-create-voice = יצירת ערוץ הקול { $channel } על ידי { $actor }
audit-channel-create-private-voice = יצירת ערוץ הקול הפרטי { $channel } על ידי { $actor }
audit-channel-update = עדכון { $channel } על ידי { $actor }
audit-channel-delete = מחיקת הערוץ { $channel } על ידי { $actor }
audit-category-create = יצירת הקטגוריה { $category } על ידי { $actor }
audit-category-update = עדכון הקטגוריה { $category } על ידי { $actor }
audit-category-delete = מחיקת הקטגוריה { $category } על ידי { $actor }
audit-overwrite-create = קביעת הרשאות ל-{ $target } ב-{ $channel } על ידי { $actor }
audit-overwrite-update = שינוי הרשאות ל-{ $target } ב-{ $channel } על ידי { $actor }
audit-overwrite-delete = ניקוי ההרשאות של { $target } ב-{ $channel } על ידי { $actor }
audit-channel-sync = סנכרון { $channel } עם { $category } על ידי { $actor }
audit-channel-unsync = ביטול הסנכרון של { $channel } עם הקטגוריה שלו על ידי { $actor }
audit-message-pin = הצמדת הודעה של { $author } ב-{ $channel } על ידי { $actor }
audit-message-unpin = ביטול הצמדת הודעה של { $author } ב-{ $channel } על ידי { $actor }
audit-pins-update = שינוי ההודעות המוצמדות ב-{ $channel } על ידי { $actor }
audit-message-delete = מחיקת הודעה של { $author } ב-{ $channel } על ידי { $actor }
audit-invite-create = { $count ->
    [one] יצירת קישור הזמנה על ידי { $actor }
    [two] יצירת שני קישורי הזמנה על ידי { $actor }
   *[other] יצירת { $count } קישורי הזמנה על ידי { $actor }
}
audit-invite-delete = { $count ->
    [one] ביטול קישור הזמנה על ידי { $actor }
    [two] ביטול שני קישורי הזמנה על ידי { $actor }
   *[other] ביטול { $count } קישורי הזמנה על ידי { $actor }
}
audit-keys-lockdown = נעילת הקהילה והחלפת המפתחות שלה על ידי { $actor }
audit-keys-rotate = החלפת המפתחות של הקהילה על ידי { $actor }
audit-voice-mute = השתקת { $member } ב-{ $channel } על ידי { $actor }
audit-voice-unmute = ביטול השתקת { $member } ב-{ $channel } על ידי { $actor }
audit-voice-deafen = השתקת השמע של { $member } ב-{ $channel } על ידי { $actor }
audit-voice-undeafen = ביטול השתקת השמע של { $member } ב-{ $channel } על ידי { $actor }
audit-voice-move = העברת { $member } אל { $channel } על ידי { $actor }
audit-voice-disconnect = ניתוק { $member } מ-{ $channel } על ידי { $actor }
audit-unknown = שינוי בוצע על ידי { $actor }

audit-view-chat = טקסט
audit-view-voice = קול
audit-view-forum = פורום
audit-colour-none = ללא
audit-detail-rename = שם: { $old } → { $new }
audit-detail-name = שם: { $new }
audit-detail-description = התיאור שונה
audit-detail-description-removed = התיאור הוסר
audit-detail-topic = נושא: { $topic }
audit-detail-topic-removed = הנושא הוסר
audit-detail-icon-added = הסמל נוסף
audit-detail-icon-removed = הסמל הוסר
audit-detail-icon-changed = הסמל הוחלף
audit-detail-banner-added = הבאנר נוסף
audit-detail-banner-removed = הבאנר הוסר
audit-detail-banner-changed = הבאנר הוחלף
audit-detail-landing = חברים חדשים מתחילים ב-{ $channel }
audit-detail-landing-default = חברים חדשים מתחילים בערוץ ברירת המחדל
audit-detail-system-off = הודעות הצטרפות ועזיבה כובו
audit-detail-system = הודעות הצטרפות ועזיבה נשלחות אל { $channel }
audit-detail-system-default = הודעות הצטרפות ועזיבה נשלחות אל ערוץ ברירת המחדל
audit-detail-relay-added = הממסר { $relay } נוסף
audit-detail-relay-removed = הממסר { $relay } הוסר
audit-detail-voice-relay-added = ממסר הקול { $relay } נוסף
audit-detail-voice-relay-removed = ממסר הקול { $relay } הוסר
audit-detail-recolour = צבע: { $old } → { $new }
audit-detail-colour = צבע: { $new }
audit-detail-permissions = הרשאות: { $list }
audit-detail-granted = הוענקו: { $list }
audit-detail-revoked = נשללו: { $list }
audit-detail-allowed = מותר: { $list }
audit-detail-unallowed = כבר לא מותר: { $list }
audit-detail-denied = נאסר: { $list }
audit-detail-undenied = כבר לא נאסר: { $list }
audit-detail-position = המיקום ברשימה שונה
audit-detail-display = מוצג בנפרד ברשימת החברים
audit-detail-display-off = כבר לא מוצג בנפרד ברשימת החברים
audit-detail-mentionable = כולם יכולים לאזכר אותו
audit-detail-mentionable-off = כולם כבר לא יכולים לאזכר אותו
audit-detail-view = סוג: { $old } → { $new }
audit-detail-private = הפך לפרטי
audit-detail-moved = הועבר אל { $category }
audit-detail-uncategorised = הוצא מהקטגוריה שלו
audit-detail-role-added = { $role } נוסף
audit-detail-role-removed = { $role } הוסר
audit-detail-no-roles = ללא תפקידים
audit-detail-roles = בעל התפקידים { $roles }
audit-detail-renick = כינוי: { $old } → { $new }
audit-detail-nick-removed = היה { $old }
audit-detail-no-bans = אף אחד לא מורחק
audit-detail-bans = מורחקים: { $members }
audit-detail-partial = מה שקדם לזה דוחס בעת החלפת המפתחות של הקהילה, ולכן לא ידוע מה השתנה.

audit-just-now = הרגע
audit-minutes-ago = { $count ->
    [one] לפני דקה
    [two] לפני שתי דקות
   *[other] לפני { $count } דקות
}
audit-today-at = היום ב-{ $time }
audit-yesterday-at = אתמול ב-{ $time }
