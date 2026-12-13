security-pin = PIN
security-password = סיסמה
security-pin-desc = קוד בן 6 ספרות. מהיר ונוח.
security-password-desc = סיסמת טקסט. מאובטחת יותר, אבל איטית יותר להקלדה.
security-continue = המשך

security-checking-pin = בודקים את קוד ה-PIN…
security-checking-password = בודקים את הסיסמה…
security-incorrect-pin = קוד PIN שגוי, אפשר לנסות שוב.
security-incorrect-password = סיסמה שגויה, אפשר לנסות שוב.
security-locked-minutes = יותר מדי ניסיונות שגויים. אפשר לנסות שוב בעוד { $count } ד׳.
security-locked-seconds = יותר מדי ניסיונות שגויים. אפשר לנסות שוב בעוד { $count } שנ׳.
security-verify-failed = לא ניתן היה לאמת

security-pin-rules = יש להזין קוד PIN בן 6 ספרות.
security-password-rules = יש להזין סיסמה (4 תווים לפחות).
security-password-short = קצרה מדי. יש להשתמש ב-4 תווים לפחות.
security-create-pin = יצירת PIN
security-create-password = יצירת סיסמה
security-confirm-pin = אימות PIN
security-confirm-password = אימות סיסמה
security-reenter-pin = יש להזין את קוד ה-PIN שוב.
security-reenter-password = יש להזין את הסיסמה שוב.
security-mismatch-pin = קודי ה-PIN לא תאמו. אפשר לנסות שוב.
security-mismatch-password = הסיסמאות לא תאמו. אפשר לנסות שוב.

security-enable-title = הגדרת הצפנה
security-enable-text = יש לבחור איך להגן על הנתונים המקומיים. אם שוכחים, אין דרך לשחזר!
security-enabling = מפעילים הצפנה
security-enabled = ההצפנה הופעלה
security-enable-failed = ההצפנה נכשלה
security-enable-failed-text = הפעלת ההצפנה נכשלה: { $error }

security-disable-title = לכבות את ההצפנה?
security-disable-text = הפעולה תפענח את כל הנתונים המקומיים שלך ותסיר את ההגנה בקוד PIN.<br><br><b>ההודעות והמפתחות שלך יישמרו כטקסט רגיל.</b><br><br>זה שימושי להפעלה מהירה יותר של האפליקציה במכשירים אישיים, אבל מפחית את האבטחה אם המכשיר הולך לאיבוד או נגנב.
security-disable-enter-pin = הזנת PIN
security-disable-enter-password = הזנת סיסמה
security-disable-lead-pin = יש להזין את קוד ה-PIN כדי לכבות את ההצפנה המקומית.
security-disable-lead-password = יש להזין את הסיסמה כדי לכבות את ההצפנה המקומית.
security-disabling = מכבים הצפנה
security-disabled = ההצפנה כובתה
security-disable-failed = הפענוח נכשל
security-disable-failed-text = כיבוי ההצפנה נכשל: { $error }

security-current-pin = הזנת ה-PIN הנוכחי
security-current-password = הזנת הסיסמה הנוכחית
security-current-lead-pin = כדי להמשיך יש להזין את קוד ה-PIN הנוכחי.
security-current-lead-password = כדי להמשיך יש להזין את הסיסמה הנוכחית.
security-change-pin = החלפת PIN
security-change-password = החלפת סיסמה
security-change-text = יש לבחור סוג אבטחה ואמצעי אימות חדשים.
security-changing = מחליפים אמצעי אימות
security-changed = שיטת ביטול הנעילה עודכנה
security-change-failed = ההצפנה מחדש נכשלה
security-change-failed-text = החלפת אמצעי האימות נכשלה: { $error }

security-preparing = מכינים...
security-phase-decrypting = מפענחים הודעות... { $done } / { $total }
security-phase-encrypting = מצפינים הודעות... { $done } / { $total }
security-phase-rekeying = מצפינים הודעות מחדש... { $done } / { $total }
security-phase-finalizing = מסיימים...
security-dont-close = אין לסגור את האפליקציה בזמן התהליך

security-keys-ask = להציג את המפתחות הפרטיים?
security-keys-title = המפתחות שלך
security-keys-enter = הצגת מפתחות פרטיים
security-keys-lead-pin = יש להזין את קוד ה-PIN כדי להציג את המפתחות.
security-keys-lead-password = יש להזין את הסיסמה כדי להציג את המפתחות.
security-keys-transfer = התחברות במכשיר אחר
security-keys-transfer-hint = כדי להשתמש ב-Vector במכשיר אחר, עדיף להשתמש ב-<b>{ $button }</b>. זה מהיר יותר, והמפתחות שלך לא יוצאים מהמכשיר הזה בצורה שמישהו אחר יוכל לקרוא.
security-keys-warning = כדאי להציג את המפתחות רק כדי לגבות אותם במצב לא מקוון או להשתמש בהם באפליקציית Nostr אחרת. כל מי שרואה אותם יכול לקרוא את ההודעות שלך ולפעול בשמך.
security-keys-proceed = הצגת המפתחות בכל זאת
security-keys-lead = המפתחות שלך הם החשבון שלך. כל מי שמחזיק בהם יכול לקרוא את ההודעות שלך ולדבר בשמך. <b>יש לרשום אותם במצב לא מקוון ולעולם לא לשתף אותם.</b>
security-keys-seed = ביטוי שחזור
security-keys-nsec = מפתח פרטי
security-keys-copy = העתקה
security-keys-reveal = לחיצה לחשיפה
security-keys-done = סיום
security-keys-moving = עוברים למכשיר אחר? עדיף להתחבר שם עם קוד
security-export-failed = הייצוא נכשל

security-migration-running = מעבר כבר מתבצע
security-wait-for-change = יש להמתין לסיום שינוי ההצפנה
security-not-enabled = ההצפנה המקומית לא מופעלת
security-already-enabled = ההצפנה כבר מופעלת
security-account-changed = החשבון השתנה, שום דבר לא שונה
security-export-external = זה חשבון עם מחתים חיצוני. מפתח הזהות שלך נמצא באפליקציית המחתים, אף פעם לא במכשיר הזה, ולכן אין כאן מה לייצא.
security-export-account-changed = החשבון השתנה, ולכן שום דבר לא יוצא

security-rekey-starting = מתחילים...
security-rekey-keep-open = אין לסגור את האפליקציה בזמן התהליך

security-biometric-offer-title = להגן באמצעות זיהוי ביומטרי?
security-biometric-offer-text = ביטול הנעילה של Vector בטביעת אצבע, בפנים או בקוד ה-PIN של המכשיר. בלי קוד PIN של Vector לזכור.<br><br>אפשר ללחוץ על ״ביטול״ כדי להגדיר PIN או סיסמה במקום.
security-use-biometrics = שימוש בזיהוי ביומטרי
security-biometric-warning-title = לפני שממשיכים
security-biometric-warning-text = Vector תהיה מוגנת בנעילת המסך של המכשיר: טביעת אצבע, פנים או קוד PIN של המכשיר.<br><br><b>אין להסיר את נעילת המסך של הטלפון בלי לכבות קודם את ההצפנה המקומית ב-Vector</b>, אחרת המכשיר יאבד גישה לנתונים המוצפנים שלו וצריך יהיה להתחבר שוב עם המפתחות.<br><br>החלפת קוד PIN או הוספת טביעות אצבע בטוחה תמיד.
security-biometric-rejected = חומרת הזיהוי הביומטרי דחתה את המפתח, אפשר לנסות שוב
security-biometric-failed = לא ניתן היה להפעיל זיהוי ביומטרי
security-switch-credential-title = מעבר ל-PIN או לסיסמה
security-switch-credential-text = יש לבחור את אמצעי האימות שיבטל מעתה את הנעילה של Vector. אם שוכחים, אין דרך לשחזר!
security-switch-biometric-lead-pin = יש להזין את קוד ה-PIN הנוכחי כדי לעבור לביטול נעילה ביומטרי.
security-switch-biometric-lead-password = יש להזין את הסיסמה הנוכחית כדי לעבור לביטול נעילה ביומטרי.
security-now-biometric = הנעילה מבוטלת עכשיו בזיהוי ביומטרי
security-switch-failed = לא ניתן היה לעבור
