community-settings-page-overview = סקירה
community-settings-page-relays = ממסרים
community-settings-page-roles = תפקידים
community-settings-page-bans = הרחקות
community-settings-page-audit = יומן ביקורת

community-settings-section-identity = סמל ושם
    .keys = סמל אווטאר לוגו תמונה שם כותרת שינוי שם icon avatar logo picture image name title rename
community-settings-section-banner = באנר
    .keys = באנר כרטיס כותרת עיצוב רקע תמונה banner cover header art background picture image
community-settings-section-description = תיאור
    .keys = תיאור אודות ביו סיכום description about bio summary
community-settings-section-system-messages = הודעות מערכת
    .keys = הודעות מערכת הצטרפות עזיבה הצטרף עזב ברוכים הבאים ערוץ system messages join leave joined left welcome channel
community-settings-section-landing-channel = ערוץ פתיחה
    .keys = ערוץ פתיחה ראשון התחלה חברים חדשים כללים ברוכים הבאים אימות captcha קליטה landing channel first start new members rules welcome verify onboarding
community-settings-section-relay-list = ממסרי אחסון
    .keys = ממסרים שרתים אחסון רשת nostr relays servers hosting network
community-settings-section-voice-relays = ממסרי קול
    .keys = ממסרי קול iroh שיחות שמע voice relays calls audio
community-settings-section-ban-list = חברים מורחקים
    .keys = הרחקות מורחקים ביטול הרחקה חסומים הוסרו bans banned unban blocked removed
community-settings-section-audit-list = יומן ביקורת
    .keys = ביקורת יומן היסטוריה שינויים פעולות מי מתי רישום audit log history changes actions who when record

community-settings-relay-invalid = זו לא כתובת של ממסר.
community-settings-relay-scheme = יש להשתמש ב-wss://, או ב-ws:// עבור כתובת .onion או .i2p.
community-settings-relay-listed = הממסר הזה כבר ברשימה.
community-settings-voice-relay-scheme = ממסר קול הוא כתובת https://.
community-settings-voice-relays-max = { $count ->
    [one] ממסר קול אחד לכל היותר.
    [two] שני ממסרי קול לכל היותר.
   *[other] עד { $count } ממסרי קול.
}

community-settings-new = חדש
community-settings-add-banner = הוספת באנר
community-settings-no-banner = אין באנר
community-settings-change-icon = החלפת סמל
community-settings-change-banner = החלפת באנר
community-settings-remove = הסרה
community-settings-remove-banner = הסרת באנר
community-settings-name = שם הקהילה
community-settings-icon-hint = הסמל מופיע בסרגל הצד ולצד כל הזמנה. תמונות מרובעות נחתכות הכי טוב.
community-settings-description-hint = על מה הקהילה הזו
community-settings-system-messages = הודעות הצטרפות ועזיבה
community-settings-system-messages-hint = בערוץ פרטי, רק חברים שיכולים לקרוא בו רואים אותן.
community-settings-landing = איפה חברים חדשים מתחילים
community-settings-landing-hint = הוא נפתח ראשון אחרי ההצטרפות, עד שבוחרים ערוץ אחר.
community-settings-landing-first = הערוץ הראשון שאפשר לקרוא בו
community-settings-system-messages-off = כבוי

community-settings-auth-tip = מה זה AUTH
community-settings-add = הוספה
community-settings-no-relays = לא נרשמו ממסרים לקהילה הזו.
community-settings-iroh-relays = משתמשים בממסרים הציבוריים של iroh, שמופעלים על ידי n0.
community-settings-learn-more = מידע נוסף
community-settings-relays-lede = כל הודעה, ערוץ ורשימת חברים בקהילה הזו נמצאים על הממסרים האלה, מוצפנים מקצה לקצה.
community-settings-relays-hint = ממסר חדש נבדק ומקבל את כל ההיסטוריה של הקהילה לפני שמישהו עובר אליו, והממסרים הישנים מספרים לחברים לאן כולם עברו.
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = ערוצי קול מתחברים דרך הממסרים האלה, מוצפנים מקצה לקצה. כל ממסר רואה מאיפה המשתתפים מתחברים.

community-settings-no-matches = אין תוצאות.
community-settings-no-bans = אף אחד לא מורחק מהקהילה הזו.
community-settings-select-all = בחירת הכול ({ $count })
community-settings-deselect-all = ביטול בחירת הכול ({ $count })
community-settings-select-matches = בחירת התוצאות ({ $count })
community-settings-deselect-matches = ביטול בחירת התוצאות ({ $count })
community-settings-bans-lede = חבר/ה מורחק/ת מושתק/ת בכל הקהילה ולא יכול/ה להצטרף שוב עד שההרחקה תבוטל.
community-settings-bans-count = { $count } מתוך { $max }
community-settings-unban-all = ביטול כל ההרחקות
community-settings-unban = ביטול הרחקה ({ $count })
community-settings-unbanning = מבטלים הרחקה ({ $count })...
community-settings-selected = { $count ->
    [one] חבר/ה אחד/ת נבחר/ה
    [two] שני חברים נבחרו
   *[other] { $count } חברים נבחרו
}
community-settings-clear = ניקוי

community-settings-audit-reading = קוראים את ההיסטוריה של הקהילה…
community-settings-audit-empty = עוד לא קרה כאן כלום.
community-settings-show-more = הצגת עוד
community-settings-audit-compacted = חלק מההיסטוריה שלפני החלפת מפתחות שהמכשיר הזה לא היה בה אי אפשר לקרוא.
community-settings-sync-report = דוח סנכרון
community-settings-refresh = רענון
community-settings-audit-lede = כל שינוי בקהילה הזו, חתום על ידי מי שביצע אותו.

community-settings-saving-progress = שומרים { $percent }%
community-settings-saving = שומרים...
community-settings-save-before-closing = יש לשמור או לאפס את השינויים לפני הסגירה
community-settings-unsaved = יש שינויים שלא נשמרו
community-settings-reset = איפוס
community-settings-save = שמירת שינויים

community-settings-unnamed = קהילה

community-settings-report-reading = קוראים את מישור הבקרה…
community-settings-report-flagged = שווה בדיקה
community-settings-report-full = הדוח המלא
community-settings-report-lede = איך המכשיר הזה קורא את הקהילה. רק גרסאות ומזהים קצרים, בטוח לשתף.
community-settings-report-close = סגירה
community-settings-report-copy = העתקת הדוח

community-settings-not-deleted = לא נמחק
community-settings-not-deleted-text = השם לא תאם, ולכן לא השתנה כלום.
community-settings-delete-failed = המחיקה נכשלה
community-settings-leave-failed = העזיבה נכשלה

community-settings-auth-title = הממסר הזה משתמש ב-AUTH
community-settings-auth-text = ממסרי AUTH מבקשים מכל אפליקציה להתחבר עם מפתח ה-Nostr שלה. Vector מתחברת בשמך, ולכן הממסר יכול לקשר את ה-npub שלך לקהילה הזו בכל פעם שאתם מתחברים. בלי AUTH, הממסר רואה את הקהילה הזו רק דרך המפתחות האנונימיים של Concord.

    לחיבורים מהירים יותר ולפרטיות רבה יותר, כדאי להשתמש בממסרים בלי AUTH.
community-settings-relays-max = עד { $max } ממסרים.
community-settings-relays-checking = בודקים את הממסרים החדשים
community-settings-relay-refused = הממסר הזה לא יכול לארח את הקהילה
community-settings-relay-cant-hold = { $relay } לא יכול להכיל את הקהילה הזו.
community-settings-move-title = לפני שהקהילה עוברת
community-settings-move-text = { $cautions }<br><br>לעבור בכל זאת?
community-settings-move-anyway = מעבר בכל זאת
community-settings-moving = עוברים לממסרים חדשים
community-settings-moved = כולם יעקבו אחרי הקהילה אל הממסרים החדשים
community-settings-moved-gaps = הקהילה עברה, עם כמה פערים
community-settings-unban-failed = ביטול ההרחקה נכשל
community-settings-report-copied = דוח הסנכרון הועתק
community-settings-report-unread = לא ניתן היה לקרוא את הדוח.
community-settings-audit-unread = לא ניתן היה לקרוא את יומן הביקורת.

community-settings-caution-throttled = { $relays } האטו פרץ קצר של אירועי בדיקה. קהילה על ממסר עם הגבלת קצב עלולה לאבד פרסומים ולצאת מסנכרון כשהעומס גבוה.
community-settings-caution-tor = { $count ->
    [one] אפשר להגיע אל { $relays } רק דרך Tor. חברים שמשתמשים ב-Vector דרך רשת רגילה או I2P לא יגיעו אליו.
   *[other] אפשר להגיע אל { $relays } רק דרך Tor. חברים שמשתמשים ב-Vector דרך רשת רגילה או I2P לא יגיעו אליהם.
}
community-settings-caution-tor-last = { $count ->
    [one] אפשר להגיע אל { $relays } רק דרך Tor. חברים שמשתמשים ב-Vector דרך רשת רגילה או I2P לא יגיעו אליו, ובלי ממסר אחר הם יאבדו את הקהילה הזו.
   *[other] אפשר להגיע אל { $relays } רק דרך Tor. חברים שמשתמשים ב-Vector דרך רשת רגילה או I2P לא יגיעו אליהם, ובלי ממסר אחר הם יאבדו את הקהילה הזו.
}
community-settings-caution-i2p = { $count ->
    [one] אפשר להגיע אל { $relays } רק דרך I2P. חברים שמשתמשים ב-Vector דרך רשת רגילה או Tor לא יגיעו אליו.
   *[other] אפשר להגיע אל { $relays } רק דרך I2P. חברים שמשתמשים ב-Vector דרך רשת רגילה או Tor לא יגיעו אליהם.
}
community-settings-caution-i2p-last = { $count ->
    [one] אפשר להגיע אל { $relays } רק דרך I2P. חברים שמשתמשים ב-Vector דרך רשת רגילה או Tor לא יגיעו אליו, ובלי ממסר אחר הם יאבדו את הקהילה הזו.
   *[other] אפשר להגיע אל { $relays } רק דרך I2P. חברים שמשתמשים ב-Vector דרך רשת רגילה או Tor לא יגיעו אליהם, ובלי ממסר אחר הם יאבדו את הקהילה הזו.
}

community-art-upload-stopped = ההעלאה הופסקה
community-art-icon-failed = לא ניתן היה לעדכן את הסמל
community-art-pick-icon = בחירת סמל לקהילה
community-art-pick-image = בחירת תמונה
community-art-unreadable = לא ניתן היה לקרוא את התמונה הזו
