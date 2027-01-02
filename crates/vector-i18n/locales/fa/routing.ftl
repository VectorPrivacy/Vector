### fa: machine-drafted, awaiting review by native speakers.

routing-standard = معمولی
routing-in-use = در حال استفاده
routing-choose = Vector چطور وصل شود؟
routing-missing = این نسخه Vector شبکه { $network } را ندارد.
routing-direct-note = مستقیم به رله‌ها و سرورها وصل می‌شود.
routing-connected = وصل است.
routing-bootstrapping-at = در حال راه افتادن { $percent }٪…
routing-bootstrapping = در حال راه افتادن…
routing-failed = راه نیفتاد.
routing-starting = در حال شروع…
routing-connected-inside = فقط داخل I2P وصل است.
routing-finding-router = دنبال روترتان…
routing-building-tunnels = در حال ساخت تونل‌ها…
routing-not-in-use = استفاده نمی‌شود.
routing-held-call = برای عوض کردن شبکه، اول تماس را تمام کنید.
routing-held-tor = صبر کنید تا Tor کامل وصل شود.
routing-retrying-in = { $seconds } ثانیه دیگر دوباره امتحان می‌شود.
routing-retry-now = همین الان
routing-retry = دوباره
routing-choose-title = انتخاب شبکه
routing-tor-title = عبور از Tor
routing-direct-title = اتصال مستقیم
routing-route-through = عبور از { $network }
routing-spoken-connected = { $network } وصل شد.
routing-spoken-failed = { $network } راه نیفتاد.
routing-spoken-connecting = { $network } دارد وصل می‌شود.
routing-visit-tor = رفتن به torproject.org
routing-use = استفاده از { $network }

## Tor

routing-tor-external = Tor روشن روی دستگاه
routing-save = ذخیره
routing-find = پیدا کن
routing-port = پورت
routing-found-tor-browser = Tor Browser روی پورت { $port } پیدا شد.
routing-found-tor = Tor روی پورت { $port } پیدا شد.
routing-no-tor = Tor پیدا نشد. Tor Browser را باز کنید یا tor را اجرا کنید.
routing-bridges = استفاده از پل‌ها
routing-multi-circuit = مدار جدا برای هر سرور
routing-bridges-none = هنوز پلی اضافه نکرده‌اید.
routing-bridges-count = { $count ->
    [one] { $count } پل دارید
   *[other] { $count } پل دارید
}
routing-obfs4-missing = پل‌های obfs4 باید obfs4proxy نصب باشد. تا نصب نشود ذخیره نمی‌شود.
routing-bridges-hint = هر خط یک پل. پیشنهاد ما obfs4 است (از DPI رد می‌شود). برای پل خصوصی، IP:port همراه fingerprint هم کار می‌کند.
routing-bridges-get = پل‌ها را از bridges.torproject.org بگیرید.
routing-apply-reconnect = اعمال و وصل شدن دوباره
routing-circuit-new-tip = ساخت مدار جدید
routing-circuit-new = جدید
routing-circuits = مدارها
routing-circuit-active = مدار فعال
routing-circuits-external = مدارها را همان Tor می‌سازد. «جدید» برای هر سرور یک مدار تازه می‌گیرد.
routing-circuits-active = { $count ->
    [one] مدار فعال
   *[other] مدار فعال
}
routing-circuits-across = { $hosts ->
    [one] برای { $hosts } سرور. مدار هر کدام در اطلاعاتش هست.
   *[other] برای { $hosts } رله و سرور. مدار هر کدام در اطلاعاتش هست.
}
routing-circuit-building = در حال ساختن مدار…
routing-circuit-failed = نشد: { $error }
routing-circuit-none = مدار فعالی نیست.
routing-hop-guard = ورودی
routing-hop-middle = وسط
routing-hop-exit = خروجی
routing-hop-onion = Onion
routing-hop-rendezvous = نقطه ملاقات
routing-hop-bridge = { $position } · پل

## I2P

routing-connection = اتصال
routing-test = آزمایش
routing-router = روتر
routing-signs-in-as = با نام { $user } وارد می‌شود.
routing-remove = حذف
routing-sam-password = رمز SAM
routing-username = نام کاربری
routing-password = رمز عبور
routing-add-sam-password = افزودن رمز SAM
routing-address = آدرس
routing-address-account = رله‌های شما
routing-address-shared = سرورهای دیگر
routing-new-address = آدرس جدید
routing-renew = تازه کن
routing-i2p-only = فقط I2P
routing-stranded = هیچ‌کدام از رله‌های شما روی I2P نیست.
routing-open-network = اینترنت باز
routing-only-note = فقط سرورهای I2P و آدرس‌های I2P‏ که خودتان اضافه کرده‌اید.
routing-outproxies = outproxyها
routing-reset = بازنشانی
routing-move-up = بالا بردن
routing-move-down = پایین بردن
routing-stale = آخرین وضعیتی که می‌دانیم. I2P وصل نیست.
routing-on = روشن
routing-off = خاموش
routing-name = نام
routing-add-outproxy = افزودن outproxy
routing-outproxies-max = تا { $count } outproxy می‌شود اضافه کرد.
routing-foot = با i2pd یا Java I2P کار می‌کند، به شرطی که SAM روشن باشد.
routing-health-untried = امتحان نشده
routing-health-resting = { $minutes } دقیقه استراحت
routing-health-failing = جواب نمی‌دهد
routing-health-ok = خوب
routing-health-ok-except = خوب، به‌جز پورت { $ports }
routing-health-refuses = پورت { $ports } را قبول نمی‌کند
routing-health-unreached = هنوز امتحان نشده

## The line over the chat list while the network holds traffic back.

routing-notice-router-unreachable = روتر I2P جواب نمی‌دهد.
routing-notice-sam-refused = این پورت روتر I2P نیست.
routing-notice-sam-too-old = روتر I2P برای Vector زیادی قدیمی است.
routing-notice-sam-auth-required = روتر I2P رمز می‌خواهد.
routing-notice-sam-auth-failed = روتر I2P رمز را قبول نکرد.
routing-notice-session-failed = روتر I2P نتوانست نشست باز کند.
routing-notice-session-lost = در حال وصل شدن دوباره به I2P.
routing-notice-tor-failed = Tor وصل نشد.
routing-notice-not-starting = { $network } راه نمی‌افتد.
routing-notice-unnamed-not-starting = شبکه راه نمی‌افتد.
routing-notice-stranded = «فقط I2P» روشن است و هیچ‌کدام از رله‌های شما روی I2P نیست.
routing-notice-no-outproxy = الان هیچ outproxy در دسترس نیست.

## Routing's popups, toasts and notes

routing-new-address-toast = از آدرس I2P جدید استفاده می‌شود.
routing-port-auto = خودکار
routing-i2p-only-ask = «فقط I2P» روشن شود؟
routing-i2p-only-ask-text = هیچ‌کدام از رله‌های شما روی I2P نیست. باز هم «فقط I2P» روشن شود؟
routing-i2p-only-ask-confirm = روشن کن
routing-outproxy-remove-ask = { $name } حذف شود؟
routing-outproxy-remove-text = Vector دیگر از این outproxy استفاده نمی‌کند.
routing-outproxies-reset-ask = outproxyهای خود Vector استفاده شوند؟
routing-outproxies-reset-own = outproxyهایی که خودتان گذاشته‌اید حذف می‌شوند.
routing-outproxies-reset-order = ترتیب پیش‌فرض برمی‌گردد.
routing-address-copied = آدرس کپی شد
routing-no-router = روی پورت { $port } روتر I2P جواب نداد.
routing-switch-i2p-ask = برویم روی I2P؟
routing-switch-i2p-text = { $reason } باز هم عوض شود؟
routing-switch = عوض کن
routing-keep-realtime-ask = مینی‌اپ باز بماند؟
routing-keep-realtime-text = مستقیم و بیرون از { $network } وصل می‌شود.
routing-keep-realtime-end = اگر می‌خواهید همه چیز روی { $network } بماند، ببندیدش.
routing-keep = بماند
routing-end = ببند
routing-bridges-add-apply = خط‌های پل را بنویسید، بعد «اعمال» را بزنید.
routing-bridges-add-save = خط‌های پل را بنویسید، بعد «ذخیره» را بزنید.
routing-bridges-enabling = در حال روشن کردن پل‌ها و وصل شدن دوباره…
routing-bridges-disabling = در حال خاموش کردن پل‌ها و وصل شدن دوباره…
routing-bridges-applying = در حال اعمال و وصل شدن دوباره…
routing-bridges-saving = در حال ذخیره…
routing-bridges-enabled = پل‌ها روشن شد. Tor دوباره وصل شد.
routing-bridges-disabled = پل‌ها خاموش شد. Tor دوباره مستقیم وصل شد.
routing-bridges-on = پل‌ها روشن است. Tor از آن‌ها رد می‌شود.
routing-bridges-off = پل‌ها خاموش است. Tor مستقیم وصل می‌شود.
routing-bridges-saved = پل‌ها ذخیره شد. Tor از آن‌ها استفاده می‌کند.
routing-bridges-applied = پل‌ها اعمال شد. Tor دوباره وصل شد.
routing-port-range = یک پورت بین 1 و 65535 بنویسید.

## Why a network change was refused

routing-pref-not-loaded = تنظیم شبکه هنوز بار نشده.
routing-change-before-login = شبکه را فقط قبل از ورود به حساب می‌شود اینجا عوض کرد.
routing-finish-signer = اول اتصال برنامه امضا را تمام یا لغو کنید.
routing-end-call = برای عوض کردن شبکه، اول تماس را تمام کنید.
routing-save-failed = انتخاب شبکه ذخیره نشد. تا وقتی Vector را ببندید همین می‌ماند.
routing-alias-needs-network = برای بررسی این آدرس Tor یا I2P را روشن کنید.
routing-alias-own-relays = Vector این‌ها را فقط برای رله‌های خودتان پیدا می‌کند.
routing-tor-before-login = Tor را فقط قبل از ورود به حساب می‌شود اینجا روشن و خاموش کرد.
routing-circuit-timeout = ساخت یا خواندن مدار در ۲۰ ثانیه تمام نشد
