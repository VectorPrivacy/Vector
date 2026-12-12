### fa: machine-drafted, awaiting review by native speakers.

routing-standard = استاندارد
routing-in-use = در حال استفاده
routing-choose = انتخاب کنید Vector چگونه وصل شود.
routing-missing = این نسخه شامل { $network } نیست.
routing-direct-note = مستقیم به رله‌ها و سرورها وصل می‌شود.
routing-connected = متصل.
routing-bootstrapping-at = در حال راه‌اندازی اولیه { $percent }٪…
routing-bootstrapping = در حال راه‌اندازی اولیه…
routing-failed = شروع نشد.
routing-starting = در حال شروع…
routing-connected-inside = فقط درون I2P متصل است.
routing-finding-router = در حال جستجوی مسیریاب شما…
routing-building-tunnels = در حال ساختن تونل‌ها…
routing-not-in-use = در حال استفاده نیست.
routing-held-call = برای تغییر شبکه، تماس را پایان دهید.
routing-held-tor = صبر کنید تا Tor اتصال را کامل کند.
routing-retrying-in = تلاش دوباره تا { $seconds } ثانیه دیگر.
routing-retry-now = اکنون تلاش کنید
routing-retry = تلاش دوباره
routing-choose-title = انتخاب شبکه
routing-tor-title = عبور ترافیک از Tor
routing-direct-title = اتصال مستقیم
routing-route-through = عبور ترافیک از { $network }
routing-spoken-connected = { $network } متصل شد.
routing-spoken-failed = { $network } شروع نشد.
routing-spoken-connecting = { $network } در حال اتصال.
routing-visit-tor = بازدید از torproject.org
routing-use = استفاده از { $network }

## Tor

routing-tor-external = استفاده از Tor در حال اجرا
routing-save = ذخیره
routing-find = یافتن
routing-port = درگاه
routing-found-tor-browser = Tor Browser روی درگاه { $port } پیدا شد.
routing-found-tor = Tor روی درگاه { $port } پیدا شد.
routing-no-tor = Torی پیدا نشد. Tor Browser را باز کنید یا tor را اجرا کنید.
routing-bridges = استفاده از پل‌ها
routing-multi-circuit = چندمداره
routing-bridges-none = هیچ پلی پیکربندی نشده است.
routing-bridges-count = { $count ->
    [one] { $count } پل پیکربندی شده
   *[other] { $count } پل پیکربندی شده
}
routing-obfs4-missing = پل‌های obfs4 به نصب obfs4proxy نیاز دارند. تا زمانی که در دسترس نباشد ذخیره شکست می‌خورد.
routing-bridges-hint = هر خط یک پل. obfs4 توصیه می‌شود (DPI را دور می‌زند). IP:port همراه اثر انگشت ساده هم برای پل‌های خصوصی کار می‌کند.
routing-bridges-get = پل‌ها را از bridges.torproject.org بگیرید.
routing-apply-reconnect = اعمال و اتصال دوباره
routing-circuit-new-tip = ساختن مدار جدید
routing-circuit-new = جدید
routing-circuits = مدارها
routing-circuit-active = مدار فعال
routing-circuits-external = آن Tor مدارها را می‌سازد. «جدید» برای هر سرور یک مدار تازه می‌دهد.
routing-circuits-active = { $count ->
    [one] مدار فعال
   *[other] مدار فعال
}
routing-circuits-across = { $hosts ->
    [one] روی { $hosts } میزبان. مدار هر کدام در اطلاعات آن است.
   *[other] روی { $hosts } رله و سرور. مدار هر کدام در اطلاعات آن است.
}
routing-circuit-building = در حال ساختن مدار…
routing-circuit-failed = ناموفق: { $error }
routing-circuit-none = مدار فعالی نیست.
routing-hop-guard = نگهبان
routing-hop-middle = میانی
routing-hop-exit = خروجی
routing-hop-onion = Onion
routing-hop-rendezvous = نقطه ملاقات
routing-hop-bridge = { $position } · پل

## I2P

routing-connection = اتصال
routing-test = آزمایش
routing-router = مسیریاب
routing-signs-in-as = با نام { $user } وارد می‌شود.
routing-remove = حذف
routing-sam-password = گذرواژه SAM
routing-username = نام کاربری
routing-password = گذرواژه
routing-add-sam-password = افزودن گذرواژه SAM
routing-address = نشانی
routing-address-account = رله‌های شما
routing-address-shared = سرورهای دیگر
routing-new-address = نشانی جدید
routing-renew = تازه‌سازی
routing-i2p-only = فقط I2P
routing-stranded = هیچ‌یک از رله‌های شما روی I2P نیست.
routing-open-network = شبکه باز
routing-only-note = فقط سرورهای I2P و نشانی‌های I2P که اضافه کرده‌اید.
routing-outproxies = پراکسی‌های خروجی
routing-reset = بازنشانی
routing-move-up = انتقال به بالا
routing-move-down = انتقال به پایین
routing-stale = آخرین وضعیت شناخته‌شده. I2P متصل نیست.
routing-on = روشن
routing-off = خاموش
routing-name = نام
routing-add-outproxy = افزودن پراکسی خروجی
routing-outproxies-max = می‌توانید تا { $count } پراکسی خروجی اضافه کنید.
routing-foot = با i2pd یا Java I2P با SAM روشن کار می‌کند.
routing-health-untried = آزمایش‌نشده
routing-health-resting = استراحت { $minutes } دقیقه
routing-health-failing = ناموفق
routing-health-ok = خوب
routing-health-ok-except = خوب، به‌جز درگاه { $ports }
routing-health-refuses = درگاه { $ports } را رد می‌کند
routing-health-unreached = هنوز به آن نرسیده

## The line over the chat list while the network holds traffic back.

routing-notice-router-unreachable = مسیریاب I2P پاسخ نمی‌دهد.
routing-notice-sam-refused = آن درگاه مسیریاب I2P نیست.
routing-notice-sam-too-old = مسیریاب I2P برای Vector خیلی قدیمی است.
routing-notice-sam-auth-required = مسیریاب I2P گذرواژه می‌خواهد.
routing-notice-sam-auth-failed = مسیریاب I2P گذرواژه را نپذیرفت.
routing-notice-session-failed = مسیریاب I2P نتوانست نشست باز کند.
routing-notice-session-lost = در حال اتصال دوباره به I2P.
routing-notice-tor-failed = Tor وصل نشد.
routing-notice-not-starting = { $network } شروع نمی‌شود.
routing-notice-unnamed-not-starting = شبکه شروع نمی‌شود.
routing-notice-stranded = «فقط I2P» روشن است و هیچ‌یک از رله‌های شما روی I2P نیست.
routing-notice-no-outproxy = هم‌اکنون هیچ پراکسی خروجی در دسترس نیست.

## Routing's popups, toasts and notes

routing-new-address-toast = نشانی جدید I2P در حال استفاده است.
routing-port-auto = خودکار
routing-i2p-only-ask = «فقط I2P» روشن شود؟
routing-i2p-only-ask-text = هیچ‌یک از رله‌های شما روی I2P نیست. با این حال «فقط I2P» روشن شود؟
routing-i2p-only-ask-confirm = روشن کن
routing-outproxy-remove-ask = { $name } حذف شود؟
routing-outproxy-remove-text = Vector دیگر از این پراکسی خروجی استفاده نمی‌کند.
routing-outproxies-reset-ask = از پراکسی‌های خروجی پیش‌فرض استفاده شود؟
routing-outproxies-reset-own = پراکسی‌های خروجی خودتان حذف می‌شوند.
routing-outproxies-reset-order = ترتیب پیش‌فرض برمی‌گردد.
routing-address-copied = نشانی کپی شد
routing-no-router = هیچ مسیریاب I2P روی درگاه { $port } پاسخ نداد.
routing-switch-i2p-ask = به I2P تغییر کند؟
routing-switch-i2p-text = { $reason } با این حال تغییر کند؟
routing-switch = تغییر
routing-keep-realtime-ask = نشست مینی‌اپ شما نگه داشته شود؟
routing-keep-realtime-text = مستقیم و بیرون از { $network } وصل می‌شود.
routing-keep-realtime-end = برای نگه داشتن همه‌چیز روی { $network }، آن را پایان دهید.
routing-keep = نگه داشتن
routing-end = پایان
routing-bridges-add-apply = خطوط پل را اضافه کنید، سپس اعمال کنید.
routing-bridges-add-save = خطوط پل را اضافه کنید، سپس ذخیره کنید.
routing-bridges-enabling = در حال فعال کردن پل‌ها، اتصال دوباره…
routing-bridges-disabling = در حال غیرفعال کردن پل‌ها، اتصال دوباره…
routing-bridges-applying = در حال اعمال و اتصال دوباره…
routing-bridges-saving = در حال ذخیره…
routing-bridges-enabled = پل‌ها فعال شدند. Tor دوباره وصل شد.
routing-bridges-disabled = پل‌ها غیرفعال شدند. Tor مستقیم دوباره وصل شد.
routing-bridges-on = پل‌ها روشن شدند. Tor از طریق آن‌ها وصل می‌شود.
routing-bridges-off = پل‌ها خاموش شدند. Tor مستقیم وصل می‌شود.
routing-bridges-saved = پل‌ها ذخیره شدند. Tor از آن‌ها استفاده می‌کند.
routing-bridges-applied = پل‌ها اعمال شدند. Tor دوباره وصل شد.
routing-port-range = درگاهی از ۱ تا ۶۵۵۳۵ وارد کنید.

## Why a network change was refused

routing-pref-not-loaded = ترجیح شبکه بارگیری نشده است.
routing-change-before-login = شبکه را فقط پیش از ورود می‌توان اینجا تغییر داد.
routing-finish-signer = ابتدا اتصال امضاکننده را تمام یا لغو کنید.
routing-end-call = برای تغییر شبکه، تماس را پایان دهید.
routing-save-failed = انتخاب شبکه ذخیره نشد. تا راه‌اندازی دوباره Vector اعمال می‌شود.
routing-alias-needs-network = برای بررسی این نشانی از Tor یا I2P استفاده کنید.
routing-alias-own-relays = Vector این‌ها را فقط برای رله‌های خودتان بررسی می‌کند.
routing-tor-before-login = Tor را فقط پیش از ورود می‌توان اینجا تغییر داد.
routing-circuit-timeout = Timed out building/reading circuit (20s)
