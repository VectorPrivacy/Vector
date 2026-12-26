### fa: machine-drafted, awaiting review by native speakers.

security-pin = PIN
security-password = رمز عبور
security-pin-desc = یک کد ۶ رقمی. سریع و راحت.
security-password-desc = یک رمز متنی. امن‌تر است، ولی نوشتنش بیشتر طول می‌کشد.
security-continue = ادامه

security-checking-pin = در حال بررسی PIN…
security-checking-password = در حال بررسی رمز…
security-incorrect-pin = PIN اشتباه است، دوباره امتحان کنید.
security-incorrect-password = رمز اشتباه است، دوباره امتحان کنید.
security-locked-minutes = زیاد اشتباه زدید. { $count } دقیقه دیگر امتحان کنید.
security-locked-seconds = زیاد اشتباه زدید. { $count } ثانیه دیگر امتحان کنید.
security-verify-failed = تأیید نشد

security-pin-rules = یک PIN ۶ رقمی بزنید.
security-password-rules = یک رمز عبور بنویسید (حداقل ۴ کاراکتر).
security-password-short = کوتاه است. حداقل ۴ کاراکتر بنویسید.
security-create-pin = ساخت PIN
security-create-password = ساخت رمز عبور
security-confirm-pin = PIN را دوباره بزنید
security-confirm-password = رمز را دوباره بنویسید
security-reenter-pin = همان PIN را دوباره بزنید.
security-reenter-password = همان رمز را دوباره بنویسید.
security-mismatch-pin = PINها یکی نبودند. دوباره امتحان کنید.
security-mismatch-password = رمزها یکی نبودند. دوباره امتحان کنید.

security-enable-title = رمزگذاری دستگاه
security-enable-text = انتخاب کنید داده‌های روی این دستگاه چطور محافظت شوند. اگر یادتان برود، راه برگشتی نیست!
security-enabling = در حال روشن کردن رمزگذاری
security-enabled = رمزگذاری روشن شد
security-enable-failed = رمزگذاری نشد
security-enable-failed-text = رمزگذاری روشن نشد: { $error }

security-disable-title = رمزگذاری خاموش شود؟
security-disable-text = همه داده‌های روی این دستگاه از رمز درمی‌آیند و PIN برداشته می‌شود.<br><br><b>پیام‌ها و کلیدهایتان بدون رمز ذخیره می‌شوند.</b><br><br>روی دستگاه شخصی، برنامه را تندتر باز می‌کند، ولی اگر دستگاه گم یا دزدیده شود امنیتش کمتر است.
security-disable-enter-pin = PIN را بزنید
security-disable-enter-password = رمز عبور را بنویسید
security-disable-lead-pin = برای خاموش کردن رمزگذاری دستگاه، PIN را بزنید.
security-disable-lead-password = برای خاموش کردن رمزگذاری دستگاه، رمز عبور را بنویسید.
security-disabling = در حال خاموش کردن رمزگذاری
security-disabled = رمزگذاری خاموش شد
security-disable-failed = رمزگشایی نشد
security-disable-failed-text = رمزگذاری خاموش نشد: { $error }

security-current-pin = PIN فعلی
security-current-password = رمز عبور فعلی
security-current-lead-pin = برای ادامه، PIN فعلی را بزنید.
security-current-lead-password = برای ادامه، رمز فعلی را بنویسید.
security-change-pin = تغییر PIN
security-change-password = تغییر رمز عبور
security-change-text = بین PIN و رمز عبور یکی را انتخاب کنید و تازه‌اش را بگذارید.
security-changing = در حال عوض کردن قفل
security-changed = روش باز کردن قفل عوض شد
security-change-failed = قفل عوض نشد
security-change-failed-text = قفل عوض نشد: { $error }

security-preparing = در حال آماده‌سازی...
security-phase-decrypting = در حال رمزگشایی پیام‌ها... { $done } / { $total }
security-phase-encrypting = در حال رمزگذاری پیام‌ها... { $done } / { $total }
security-phase-rekeying = در حال رمزگذاری دوباره پیام‌ها... { $done } / { $total }
security-phase-finalizing = دارد تمام می‌شود...
security-dont-close = تا تمام نشده، برنامه را نبندید

security-keys-ask = کلیدهای خصوصی را ببینید؟
security-keys-title = کلیدهای شما
security-keys-enter = دیدن کلیدهای خصوصی
security-keys-lead-pin = برای دیدن کلیدها PIN را بزنید.
security-keys-lead-password = برای دیدن کلیدها رمز عبور را بنویسید.
security-keys-transfer = ورود در دستگاه دیگر
security-keys-transfer-hint = برای استفاده از Vector روی دستگاه دیگر، به‌جای این <b>{ $button }</b> را بزنید. سریع‌تر است و کلیدهایتان طوری از این دستگاه بیرون نمی‌رود که کسی بتواند بخواند.
security-keys-warning = کلیدها را فقط برای پشتیبان آفلاین یا استفاده در یک برنامه دیگر Nostr ببینید. هر کس آن‌ها را ببیند می‌تواند پیام‌هایتان را بخواند و خودش را جای شما بزند.
security-keys-proceed = باز هم نشان بده
security-keys-lead = کلیدها همان حساب شماست. هر کس آن‌ها را داشته باشد پیام‌هایتان را می‌خواند و به اسم شما حرف می‌زند. <b>جایی آفلاین بنویسیدشان و هیچ‌وقت به کسی ندهید.</b>
security-keys-seed = عبارت بازیابی
security-keys-nsec = کلید خصوصی
security-keys-copy = کپی
security-keys-reveal = بزنید تا دیده شود
security-keys-done = تمام
security-keys-moving = دستگاه دیگری دارید؟ آنجا با کد وارد شوید
security-export-failed = استخراج نشد

security-migration-running = یک تغییر دیگر هنوز در جریان است
security-wait-for-change = صبر کنید تا تغییر رمزگذاری تمام شود
security-not-enabled = رمزگذاری دستگاه روشن نیست
security-already-enabled = رمزگذاری از قبل روشن است
security-account-changed = حساب عوض شد، به چیزی دست نخورد
security-export-external = این حساب با برنامه امضا کار می‌کند. کلیدتان در همان برنامه است و هیچ‌وقت روی این دستگاه نبوده، پس اینجا چیزی برای دیدن نیست.
security-export-account-changed = حساب عوض شد، برای همین چیزی استخراج نشد

security-rekey-starting = در حال شروع...
security-rekey-keep-open = تا تمام نشده، برنامه را نبندید

security-biometric-offer-title = با اثر انگشت یا چهره قفل شود؟
security-biometric-offer-text = Vector را با اثر انگشت، چهره یا PIN خود دستگاه باز کنید. دیگر لازم نیست یک PIN جدا یادتان بماند.<br><br>اگر PIN یا رمز عبور می‌خواهید، «لغو» را بزنید.
security-use-biometrics = استفاده از اثر انگشت یا چهره
security-biometric-warning-title = قبل از ادامه
security-biometric-warning-text = Vector با قفل صفحه دستگاهتان قفل می‌شود: اثر انگشت، چهره یا PIN دستگاه.<br><br><b>قبل از برداشتن قفل صفحه گوشی، حتماً «رمزگذاری دستگاه» را در Vector خاموش کنید</b>، وگرنه داده‌های این دستگاه دیگر باز نمی‌شود و باید دوباره با کلیدهایتان وارد شوید.<br><br>عوض کردن PIN یا اضافه کردن اثر انگشت مشکلی ندارد.
security-biometric-rejected = سخت‌افزار اثر انگشت یا چهره کلید را قبول نکرد، دوباره امتحان کنید
security-biometric-failed = اثر انگشت یا چهره روشن نشد
security-switch-credential-title = رفتن به PIN یا رمز عبور
security-switch-credential-text = از این به بعد Vector با چه چیزی باز شود، PIN یا رمز عبور؟ اگر یادتان برود، راه برگشتی نیست!
security-switch-biometric-lead-pin = برای باز کردن با اثر انگشت یا چهره، اول PIN فعلی را بزنید.
security-switch-biometric-lead-password = برای باز کردن با اثر انگشت یا چهره، اول رمز فعلی را بنویسید.
security-now-biometric = از حالا با اثر انگشت یا چهره باز می‌شود
security-switch-failed = عوض نشد
