moderation-title = פיקוח
moderation-unnamed = קהילה
moderation-epoch = תקופת מפתחות { $epoch }
moderation-close = סגירה
moderation-tab-members = חברים
moderation-tab-policies = מדיניות
moderation-search = חיפוש חברים...
moderation-ago-unknown = לא ידוע
moderation-ago-seconds = { $count } שנ׳
moderation-ago-minutes = { $count } ד׳
moderation-ago-hours = { $count } ש׳
moderation-ago-days = { $count } י׳
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } שנים
moderation-raid = { $count ->
    [one] פשיטה: חשבון אחד סומן.
    [two] פשיטה: שני חשבונות סומנו.
   *[other] פשיטה: { $count } חשבונות סומנו.
}
moderation-raid-cohort = { $count } פרסמו “{ $sample }”.
moderation-raid-burst = { $count } הצטרפו בטווח של { $span } זה מזה.
moderation-raid-unticked = הם מתחילים בלי סימון, כלומר הם אלה שיוסרו.
moderation-publishing = מפרסם. יש להשאיר את זה פתוח עד הסיום.
moderation-stat-members = חברים
moderation-stat-trusted = מהימנים
moderation-stat-staff = צוות
moderation-stat-flagged = מסומנים
moderation-filter-all = כולם
moderation-filter-removing = להסרה
moderation-filter-staying = נשארים
moderation-kept-note = כולם נשארים כברירת מחדל. ביטול הסימון של מישהו מנתק אותו בהחלפת המפתחות הבאה.
moderation-no-match = אין חברים תואמים.
moderation-protected = מוגן
moderation-badge-owner = בעלים
moderation-badge-you = את/ה
moderation-badge-staff = צוות
moderation-badge-regular = קבוע
moderation-badge-check = לבדיקה
moderation-meta-here = כאן <b>{ $age }</b>
moderation-meta-age-unknown = הוותק לא ידוע
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> הודעה
    [two] <b>{ $count }</b> הודעות
   *[other] <b>{ $count }</b> הודעות
}
moderation-meta-distinct = <b>{ $count }</b> שונות
moderation-meta-via = דרך { $label }
moderation-staying = <b>{ $count }</b> נשארים
moderation-removing = <b>{ $count }</b> להסרה
moderation-banlist = רשימת הרחקות { $count }/{ $max }
moderation-revoke = { $count ->
    [one] ביטול הזמנה אחת
    [two] ביטול שתי הזמנות
   *[other] ביטול { $count } הזמנות
}
moderation-no-invites = אין קישורי הזמנה
moderation-remove-rotate = הסרת { $count } והחלפת מפתחות
moderation-rotate = החלפת מפתחות
moderation-ban-rotate-count = הרחקת { $count } והחלפת מפתחות
moderation-ban-rotate = הרחקה והחלפת מפתחות
moderation-banlist-full = { $room ->
    [one] רשימת ההרחקות מכילה עד { $max }; נותר רק מקום אחד. עדיף להחליף מפתחות: אין לזה תקרה.
    [two] רשימת ההרחקות מכילה עד { $max }; נותרו רק שני מקומות. עדיף להחליף מפתחות: אין לזה תקרה.
   *[other] רשימת ההרחקות מכילה עד { $max }; נותרו רק { $room } מקומות. עדיף להחליף מפתחות: אין לזה תקרה.
}
moderation-revoke-title = ביטול כל קישורי ההזמנה
moderation-revoke-text = { $count ->
    [one] לבטל את קישור ההזמנה הציבורי? מי שמחזיק בו לא יוכל יותר להצטרף. חברים קיימים לא מושפעים.
    [two] לבטל את שני קישורי ההזמנה הציבוריים? מי שמחזיק באחד מהם לא יוכל יותר להצטרף. חברים קיימים לא מושפעים.
   *[other] לבטל את כל { $count } קישורי ההזמנה הציבוריים? מי שמחזיק באחד מהם לא יוכל יותר להצטרף. חברים קיימים לא מושפעים.
}
moderation-remove-title = הסרת חברים והחלפת מפתחות
moderation-remove-text = { $count ->
    [one] הסרת חבר/ה אחד/ת מהקהילה, ואז יצירת תקופת מפתחות חדשה שרק { $kept } הנותרים יכולים לעקוב אחריה. הם יוסרו מרשימת החברים של כולם ויאבדו גישה, בלי להיות מורחקים.
    [two] הסרת שני חברים מהקהילה, ואז יצירת תקופת מפתחות חדשה שרק { $kept } הנותרים יכולים לעקוב אחריה. הם יוסרו מרשימת החברים של כולם ויאבדו גישה, בלי להיות מורחקים.
   *[other] הסרת { $count } חברים מהקהילה, ואז יצירת תקופת מפתחות חדשה שרק { $kept } הנותרים יכולים לעקוב אחריה. הם יוסרו מרשימת החברים של כולם ויאבדו גישה, בלי להיות מורחקים.
}
moderation-remove-slow = זה מפרסם הסרה אחת לכל חבר, ולכן { $count } ייקחו זמן.
moderation-rotate-title = החלפת מפתחות
moderation-rotate-text = יצירת תקופת מפתחות חדשה לכל מי שנמצא כרגע בקהילה. מתאים כשקישור הזמנה דלף אבל כל החברים אמיתיים.
moderation-links-live = { $count ->
    [one] קישור הזמנה אחד עדיין פעיל. מי שמחזיק בו יכול להצטרף שוב מיד אחרי זה. כדאי לבטל אותו קודם.
    [two] שני קישורי הזמנה עדיין פעילים. מי שמחזיק באחד מהם יכול להצטרף שוב מיד אחרי זה. כדאי לבטל אותם קודם.
   *[other] { $count } קישורי הזמנה עדיין פעילים. מי שמחזיק באחד מהם יכול להצטרף שוב מיד אחרי זה. כדאי לבטל אותם קודם.
}
moderation-ban-title = הרחקה והחלפת מפתחות
moderation-ban-text = { $count ->
    [one] הרחקת חבר/ה אחד/ת והחלפת המפתחות סביבו/ה. יתווספו לרשימת ההרחקות, יאבדו כל תפקיד, ולא יוכלו להצטרף שוב עד ביטול ההרחקה.
    [two] הרחקת שני חברים והחלפת המפתחות סביבם. הם יתווספו לרשימת ההרחקות, יאבדו כל תפקיד, ולא יוכלו להצטרף שוב עד ביטול ההרחקה.
   *[other] הרחקת { $count } חברים והחלפת המפתחות סביבם. הם יתווספו לרשימת ההרחקות, יאבדו כל תפקיד, ולא יוכלו להצטרף שוב עד ביטול ההרחקה.
}
moderation-revoking = מבטל קישורי הזמנה…
moderation-revoked = { $count ->
    [one] קישור הזמנה אחד בוטל
    [two] שני קישורי הזמנה בוטלו
   *[other] { $count } קישורי הזמנה בוטלו
}
moderation-revoked-some = בוטלו { $count }, { $failed } נכשלו
moderation-revoke-failed = לא ניתן היה לבטל
moderation-banning = מרחיקים { $count }…
moderation-removing-progress = מסירים { $done }/{ $total }
moderation-removing-percent = { $percent }% — יש להשאיר את זה פתוח עד הסיום.
moderation-rotating = מחליפים מפתחות…
moderation-banned = הורחקו { $count } והמפתחות הוחלפו.
moderation-removed = הוסרו { $count } והמפתחות הוחלפו.
moderation-removed-refused = הוסרו { $count } והמפתחות הוחלפו. { $refused } סירבו.
moderation-rotated = המפתחות הוחלפו.
moderation-ban-failed = ההרחקה נכשלה
moderation-ban-unrotated = ההרחקה בוצעה, אבל המפתחות לא הוחלפו
moderation-ban-unrotated-text = { $count ->
    [one] החשבון הורחק ולא יכול לפרסם. הוא עדיין מחזיק במפתח הנוכחי ויכול לקרוא עד שתתבצע החלפה. כדי לסיים יש להשתמש ב״החלפת מפתחות״.
    [two] שני החשבונות הורחקו ולא יכולים לפרסם. הם עדיין מחזיקים במפתח הנוכחי ויכולים לקרוא עד שתתבצע החלפה. כדי לסיים יש להשתמש ב״החלפת מפתחות״.
   *[other] { $count } החשבונות הורחקו ולא יכולים לפרסם. הם עדיין מחזיקים במפתח הנוכחי ויכולים לקרוא עד שתתבצע החלפה. כדי לסיים יש להשתמש ב״החלפת מפתחות״.
}
moderation-remove-failed = לא ניתן היה להשלים את ההסרה
moderation-no-data = אין נתוני פיקוח.
