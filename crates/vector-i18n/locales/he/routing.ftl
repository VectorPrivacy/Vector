routing-standard = רגיל
routing-in-use = בשימוש
routing-choose = אפשר לבחור איך Vector מתחברת.
routing-missing = הגרסה הזו לא כוללת את { $network }.
routing-direct-note = מתחבר ישירות לממסרים ולשרתים.
routing-connected = מחובר.
routing-bootstrapping-at = מאתחלים { $percent }%…
routing-bootstrapping = מאתחלים…
routing-failed = ההפעלה נכשלה.
routing-starting = מתחילים…
routing-connected-inside = מחובר בתוך I2P בלבד.
routing-finding-router = מחפשים את הנתב שלך…
routing-building-tunnels = בונים מנהרות…
routing-not-in-use = לא בשימוש.
routing-held-call = כדי להחליף רשת יש לסיים את השיחה.
routing-held-tor = יש להמתין ש-Tor יסיים להתחבר.
routing-retrying-in = ניסיון חוזר בעוד { $seconds } שנ׳.
routing-retry-now = ניסיון חוזר עכשיו
routing-retry = ניסיון חוזר
routing-choose-title = בחירת רשת
routing-tor-title = ניתוב התעבורה דרך Tor
routing-direct-title = חיבור ישיר
routing-route-through = ניתוב התעבורה דרך { $network }
routing-spoken-connected = { $network } מחובר.
routing-spoken-failed = ההפעלה של { $network } נכשלה.
routing-spoken-connecting = { $network } מתחבר.
routing-visit-tor = מעבר ל-torproject.org
routing-use = שימוש ב-{ $network }

routing-tor-external = שימוש ב-Tor שכבר רץ
routing-save = שמירה
routing-find = חיפוש
routing-port = פורט
routing-found-tor-browser = נמצא Tor Browser בפורט { $port }.
routing-found-tor = נמצא Tor בפורט { $port }.
routing-no-tor = לא נמצא Tor. יש לפתוח את Tor Browser או להפעיל את tor.
routing-bridges = שימוש בגשרים
routing-multi-circuit = ריבוי מעגלים
routing-bridges-none = לא הוגדרו גשרים.
routing-bridges-count = { $count ->
    [one] גשר אחד הוגדר
    [two] שני גשרים הוגדרו
   *[other] { $count } גשרים הוגדרו
}
routing-obfs4-missing = גשרי obfs4 דורשים התקנה של obfs4proxy. השמירה תיכשל עד שהוא יהיה זמין.
routing-bridges-hint = גשר אחד בכל שורה. מומלץ obfs4 (עוקף DPI). גם IP:port עם טביעת אצבע רגילה עובד עבור גשרים פרטיים.
routing-bridges-get = אפשר להשיג גשרים ב-bridges.torproject.org.
routing-apply-reconnect = החלה והתחברות מחדש
routing-circuit-new-tip = בניית מעגל חדש
routing-circuit-new = חדש
routing-circuits = מעגלים
routing-circuit-active = מעגל פעיל
routing-circuits-external = Tor הזה בונה את המעגלים. “חדש” נותן לכל שרת מעגל חדש.
routing-circuits-active = { $count ->
    [one] מעגל פעיל
    [two] מעגלים פעילים
   *[other] מעגלים פעילים
}
routing-circuits-across = { $hosts ->
    [one] על פני מארח אחד. המעגל של כל אחד מופיע בפרטים שלו.
    [two] על פני שני מארחים. המעגל של כל אחד מופיע בפרטים שלו.
   *[other] על פני { $hosts } ממסרים ושרתים. המעגל של כל אחד מופיע בפרטים שלו.
}
routing-circuit-building = בונים מעגל…
routing-circuit-failed = נכשל: { $error }
routing-circuit-none = אין מעגל פעיל.
routing-hop-guard = Guard
routing-hop-middle = Middle
routing-hop-exit = Exit
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
routing-hop-bridge = { $position } · גשר

routing-connection = חיבור
routing-test = בדיקה
routing-router = נתב
routing-signs-in-as = מתחבר בשם { $user }.
routing-remove = הסרה
routing-sam-password = סיסמת SAM
routing-username = שם משתמש
routing-password = סיסמה
routing-add-sam-password = הוספת סיסמת SAM
routing-address = כתובת
routing-address-account = הממסרים שלך
routing-address-shared = שרתים אחרים
routing-new-address = כתובת חדשה
routing-renew = חידוש
routing-i2p-only = I2P בלבד
routing-stranded = אף אחד מהממסרים שלך לא ב-I2P.
routing-open-network = רשת פתוחה
routing-only-note = רק שרתי I2P וכתובות I2P שהוספת.
routing-outproxies = Outproxies
routing-reset = איפוס
routing-move-up = הזזה למעלה
routing-move-down = הזזה למטה
routing-stale = הנתון הידוע האחרון. I2P לא מחובר.
routing-on = פועל
routing-off = כבוי
routing-name = שם
routing-add-outproxy = הוספת Outproxy
routing-outproxies-max = אפשר להוסיף עד { $count } Outproxies.
routing-foot = עובד עם i2pd או Java I2P כשה-SAM מופעל.
routing-health-untried = לא נוסה
routing-health-resting = במנוחה { $minutes } ד׳
routing-health-failing = נכשל
routing-health-ok = תקין
routing-health-ok-except = תקין, חוץ מפורט { $ports }
routing-health-refuses = דוחה פורט { $ports }
routing-health-unreached = עוד לא הושג

routing-notice-router-unreachable = נתב I2P לא עונה.
routing-notice-sam-refused = הפורט הזה הוא לא נתב I2P.
routing-notice-sam-too-old = נתב I2P ישן מדי עבור Vector.
routing-notice-sam-auth-required = נתב I2P מבקש סיסמה.
routing-notice-sam-auth-failed = נתב I2P דחה את הסיסמה.
routing-notice-session-failed = נתב I2P לא הצליח לפתוח סשן.
routing-notice-session-lost = מתחברים מחדש ל-I2P.
routing-notice-tor-failed = Tor לא הצליח להתחבר.
routing-notice-not-starting = { $network } לא עולה.
routing-notice-unnamed-not-starting = הרשת לא עולה.
routing-notice-stranded = I2P בלבד פעיל ואף אחד מהממסרים שלך לא ב-I2P.
routing-notice-no-outproxy = אין כרגע Outproxy זמין.

routing-new-address-toast = כתובת I2P חדשה בשימוש.
routing-port-auto = אוטומטי
routing-i2p-only-ask = להפעיל I2P בלבד?
routing-i2p-only-ask-text = אף אחד מהממסרים שלך לא ב-I2P. להפעיל I2P בלבד בכל זאת?
routing-i2p-only-ask-confirm = הפעלה
routing-outproxy-remove-ask = להסיר את { $name }?
routing-outproxy-remove-text = Vector תפסיק להשתמש ב-Outproxy הזה.
routing-outproxies-reset-ask = להשתמש ב-Outproxies המובנים?
routing-outproxies-reset-own = ה-Outproxies שהוספת יוסרו.
routing-outproxies-reset-order = הסדר המובנה יחזור.
routing-address-copied = הכתובת הועתקה
routing-no-router = אף נתב I2P לא ענה בפורט { $port }.
routing-switch-i2p-ask = לעבור ל-I2P?
routing-switch-i2p-text = { $reason } לעבור בכל זאת?
routing-switch = מעבר
routing-keep-realtime-ask = לשמור על סשן ה-Mini App?
routing-keep-realtime-text = הוא מתחבר ישירות, מחוץ ל-{ $network }.
routing-keep-realtime-end = אפשר לסיים אותו כדי שהכול יישאר ב-{ $network }.
routing-keep = שמירה
routing-end = סיום
routing-bridges-add-apply = יש להוסיף שורות גשר ואז ללחוץ על “החלה”.
routing-bridges-add-save = יש להוסיף שורות גשר ואז ללחוץ על “שמירה”.
routing-bridges-enabling = מפעילים גשרים, מתחברים מחדש…
routing-bridges-disabling = מכבים גשרים, מתחברים מחדש…
routing-bridges-applying = מחילים ומתחברים מחדש…
routing-bridges-saving = שומרים…
routing-bridges-enabled = הגשרים הופעלו. Tor התחבר מחדש.
routing-bridges-disabled = הגשרים כובו. Tor התחבר מחדש ישירות.
routing-bridges-on = הגשרים פועלים. Tor יתחבר דרכם.
routing-bridges-off = הגשרים כבויים. Tor יתחבר ישירות.
routing-bridges-saved = הגשרים נשמרו. Tor ישתמש בהם.
routing-bridges-applied = הגשרים הוחלו. Tor התחבר מחדש.
routing-port-range = יש להזין פורט מ-1 עד 65535.

routing-pref-not-loaded = העדפת הרשת לא נטענה.
routing-change-before-login = אפשר לשנות את הרשת כאן רק לפני ההתחברות.
routing-finish-signer = קודם יש לסיים או לבטל את החיבור למחתים.
routing-end-call = כדי להחליף רשת יש לסיים את השיחה.
routing-save-failed = לא ניתן היה לשמור את בחירת הרשת. היא תקפה עד שהאפליקציה תופעל מחדש.
routing-alias-needs-network = כדי לבדוק את הכתובת הזו יש להשתמש ב-Tor או ב-I2P.
routing-alias-own-relays = Vector מחפשת את אלה רק עבור הממסרים שלך.
routing-tor-before-login = אפשר להחליף ל-Tor כאן רק לפני ההתחברות.
routing-circuit-timeout = הזמן הקצוב לבניית/קריאת המעגל עבר (20 שנ׳)
