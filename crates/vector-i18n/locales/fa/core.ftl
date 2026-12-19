### fa: machine-drafted, awaiting review by native speakers.
core-upload-stalled-accepted-nothing-bytes = آپلود متوقف شد: { $server } به مدت { $seconds } ثانیه چیزی نپذیرفت ({ $sent } از { $total } بایت ارسال شد)
core-upload-stalled-received-all-bytes = آپلود متوقف شد: { $server } هر { $total } بایت را دریافت کرد اما در { $seconds } ثانیه پاسخی نداد
core-upload-request-failed = درخواست آپلود ناموفق بود: { $error }
core-upload-no-upload-attempts-were = هیچ تلاشی برای آپلود انجام نشد
core-upload-accepted-upload-but-blob = { $server } آپلود را پذیرفت اما فایل قابل بازیابی نیست
core-upload-no-media-server-configured = هیچ سرور رسانه‌ای تنظیم نشده است.
core-upload-accept-files = { $host } فایل‌های { $kind } را نمی‌پذیرد.
core-upload-refused-files-before = { $host } پیش‌تر فایل‌های { $size } را رد کرده است.
core-upload-today-upload-allowance-used = سهمیهٔ آپلود امروز ({ $limit }) در { $host } تمام شده است ({ $used } تاکنون آپلود شده). نیمه‌شب UTC از نو شروع می‌شود.
core-upload-today-s-upload-allowance-on-is = سهمیهٔ آپلود امروز در { $host } تمام شده است. نیمه‌شب UTC از نو شروع می‌شود.
core-upload-storage-full-delete-some = فضای شما در { $host } پر است ({ $used } از { $limit }). چند فایل را از آنجا حذف کنید یا از سرور دیگری استفاده کنید.
core-upload-storage-full = فضای شما در { $host } پر است.
core-upload-allows-files-up-account = { $host } فایل‌هایی تا { $limit } را برای حساب شما مجاز می‌داند.
core-upload-accept-file-large = { $host } فایلی به این بزرگی را نمی‌پذیرد.
core-upload-accept-kind-file = { $host } این نوع فایل را نمی‌پذیرد.
core-upload-only-takes-uploads-from = { $host } فقط از حساب‌های Vector که می‌شناسد آپلود می‌پذیرد. { $detail }
core-upload-rate-limiting-try-again = { $host } شما را محدود کرده است؛ { $seconds } ثانیهٔ دیگر دوباره تلاش کنید.
core-upload-is-rate-limiting-you-try-again = { $host } شما را محدود کرده است؛ کمی بعد دوباره تلاش کنید.
core-upload-out-space = فضای { $host } تمام شده است.
core-upload-blocked-file = { $host } این فایل را مسدود کرده است.
core-upload-vector-checking-time-relays = Vector در حال بررسی زمان با رله‌های شماست؛ لحظه‌ای دیگر دوباره تلاش کنید.
core-upload-turn-decentralised-clock-settings = ساعت غیرمتمرکز را در تنظیمات روشن کنید، یا ساعت این دستگاه را روی به‌روزرسانی خودکار بگذارید.
core-upload-rejected-upload-signature-timestamp = { $host } مهر زمانی امضای آپلود را رد کرد — ممکن است ساعت این دستگاه درست نباشد.
core-upload-rejected-upload-authorization = { $host } مجوز آپلود را رد کرد ({ $detail }).
core-upload-hit-internal-error = { $host } با خطای داخلی روبه‌رو شد.
core-upload-refused-vector-upload-signature = { $host } امضای آپلود Vector را نپذیرفت ({ $detail }).
core-upload-having-trouble-http = { $host } مشکل دارد (HTTP { $status }).
core-upload-request-failed-short = درخواست آپلود ناموفق بود
core-upload-cancelled = آپلود لغو شد
core-upload-stalled = آپلود متوقف شد
core-upload-stopped-accepting-file-mid = { $host } در میانهٔ کار دریافت فایل را متوقف کرد.
core-upload-could-not-reached = دسترسی به { $host } ممکن نبود.
core-upload-altered-file-instead-storing = { $host } به‌جای ذخیرهٔ فایل، آن را تغییر داد.
core-upload-no-media-server-is-configured-add = هیچ سرور رسانه‌ای تنظیم نشده است. یکی را در تنظیمات ← شبکه اضافه کنید.
core-upload-no-media-server-accepted = هیچ سرور رسانه‌ای فایل را نپذیرفت:
core-upload-i2p-only-media-servers = حالت فقط I2P روشن است، پس سرورهای رسانهٔ شما خاموش‌اند.
core-upload-take-uploads-from-account = { $host } از این حساب آپلود نمی‌پذیرد.
core-upload-allows-files-up = { $host } فایل‌هایی تا { $bytes } را مجاز می‌داند.
core-upload-invalid-server-url = نشانی سرور نامعتبر است: { $error }
core-upload-clock-slow = { $host } می‌گوید ساعت این دستگاه حدود { $span } عقب است. { $hint }
core-upload-clock-fast = { $host } می‌گوید ساعت این دستگاه حدود { $span } جلو است. { $hint }
core-span-seconds = { $count ->
    [one] { $count } ثانیه
   *[other] { $count } ثانیه
}
core-span-minutes = { $count ->
    [one] { $count } دقیقه
   *[other] { $count } دقیقه
}
core-span-hours = { $count ->
    [one] { $count } ساعت
   *[other] { $count } ساعت
}
core-span-days = { $count ->
    [one] { $count } روز
   *[other] { $count } روز
}
core-media-server-url-cannot-empty = نشانی نمی‌تواند خالی باشد
core-media-server-url-must-use-https = نشانی باید با https:// یا http:// شروع شود
core-media-server-url-must-include-host = نشانی باید شامل میزبان باشد
core-media-server-invalid-url = نشانی نامعتبر: { $error }
core-reaction-message-reached-reaction-limit = این پیام به سقف واکنش‌ها رسیده است
core-reaction-used-all-new-reactions = همهٔ واکنش‌های جدید خود را روی این پیام استفاده کرده‌اید
core-call-calls-not-available = تماس در دسترس نیست
core-call-voice-available-platform-yet = صدا هنوز روی این پلتفرم در دسترس نیست
core-call-not-available-platform = روی این پلتفرم در دسترس نیست
core-call-not-valid-npub = npub معتبر نیست
core-call-leave-voice-channel-first = ابتدا کانال صوتی را ترک کنید
core-call-already-call = از قبل در تماس هستید
core-call-no-incoming-call-accept = تماس ورودی‌ای برای پذیرفتن نیست
core-call-no-call = تماسی در جریان نیست
core-call-they-cannot-receive-video = آن‌ها نمی‌توانند ویدیو دریافت کنند
core-call-screen-recording-off-vector = ضبط صفحه برای Vector در تنظیمات سیستم خاموش است
core-voice-not-call = در این تماس نیستید
core-voice-unavailable = صدا در دسترس نیست: { $error }
core-voice-end-call-first = ابتدا تماس خود را پایان دهید
core-voice-channel = این یک کانال صوتی نیست
core-voice-channel-key-hasn-arrived = کلید این کانال هنوز نرسیده است
core-voice-connect-channel = نمی‌توانید به این کانال وصل شوید
core-voice-share-video-channel = نمی‌توانید در این کانال ویدیو به اشتراک بگذارید
core-voice-not-in-that-call = در آن تماس نیستید
core-voice-moderator-muted-call = یک ناظر شما را در این تماس بی‌صدا کرد
core-voice-moderator-deafened-call = یک ناظر شنیدن را برای شما در این تماس قطع کرد
core-voice-video-ready-call-yet = ویدیو در این تماس هنوز آماده نیست
core-voice-they-share-video-here = آن‌ها نمی‌توانند اینجا ویدیو به اشتراک بگذارند
core-voice-no-such-channel = چنین کانالی وجود ندارد
core-preset-one-message = { $count ->
    [one] { $count } مورد
   *[other] { $count } مورد
} در یک پیام
core-preset-window = { $count ->
    [one] { $count } مورد
   *[other] { $count } مورد
} در بازهٔ زمانی
core-preset-trips = در { $thresholds } فعال می‌شود.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } واژه
   *[other] { $count } واژه
} در فهرست، که به‌صورت واژهٔ کامل تطبیق داده می‌شوند مگر آن‌که دورشان * بگذارید.
core-preset-link-domains = دامنه‌های پیوند
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } دامنه
   *[other] { $count } دامنه
} مسدود شده، همراه با زیردامنه‌ها.
core-preset-same-message-repeated = تکرار یک پیام
core-preset-one-account-posting-same = یک حساب که در { $minutes ->
    [one] { $minutes } دقیقه
   *[other] { $minutes } دقیقه
} بارها یک چیز را می‌فرستد. حروف بزرگ و کوچک، نشانه‌گذاری و ارقام نادیده گرفته می‌شوند، پس تغییر آن‌ها فایده‌ای ندارد.
core-preset-one-account-posting-the-same-thing = یک حساب که بارها یک چیز را می‌فرستد. حروف بزرگ و کوچک، نشانه‌گذاری و ارقام نادیده گرفته می‌شوند، پس تغییر آن‌ها فایده‌ای ندارد.
core-preset-posting-too-fast = ارسال بیش‌ازحد سریع
core-preset-one-account-messages-counted = پیام‌های یک حساب در هر بازهٔ { $seconds ->
    [one] { $seconds } ثانیه
   *[other] { $seconds } ثانیه
}، فارغ از محتوا.
core-preset-mass-tagging = منشن گروهی
core-preset-how-many-distinct-people = یک پیام چند نفر متفاوت را نام می‌برد. منشن مکرر یک نفر یک بار شمرده می‌شود.
core-preset-many-accounts-one-line = حساب‌های بسیار، یک جمله
core-preset-more-separate-accounts-posting = { $count } حساب مجزا یا بیشتر که همزمان یک جمله را می‌فرستند. شکل یک هجوم.
core-preset-join-flood = هجوم عضویت
core-preset-more-joins-within-minutes = { $count } عضویت یا بیشتر در { $minutes ->
    [one] { $minutes } دقیقه
   *[other] { $minutes } دقیقه
}.
core-preset-new-account = حساب جدید
core-preset-joined-less-than-hours = کمتر از { $hours ->
    [one] { $hours } ساعت
   *[other] { $hours } ساعت
} پیش پیوسته است.
core-preset-barely-posted = تقریباً چیزی نفرستاده
core-preset-posted-most = حداکثر { $count ->
    [one] { $count } پیام
   *[other] { $count } پیام
} فرستاده است.
core-preset-someone-posts-word-from = کسی واژه‌ای از فهرست شما را می‌فرستد.
core-preset-words-catch = واژه‌های مورد نظر
core-preset-one-per-line-use = هر خط یک مورد. برای تطبیق درون واژه‌های بلندتر از *واژه* استفاده کنید.
core-preset-someone-posts-link-domain = کسی پیوندی به یک دامنهٔ فهرست شما می‌فرستد.
core-preset-domains-block = دامنه‌های مسدودشونده
core-preset-one-per-line-matches = هر خط یک مورد. دامنه و زیردامنه‌هایش را تطبیق می‌دهد.
core-preset-one-account-posting-same-thing-over-over = یک حساب که در نیم ساعت بارها یک چیز را می‌فرستد. حروف بزرگ و کوچک، نشانه‌گذاری و ارقام نادیده گرفته می‌شوند، پس تغییر آن‌ها فایده‌ای ندارد.
core-preset-one-message-naming-crowd = یک پیام که جمعی را نام می‌برد. افراد متفاوت را می‌شمارد، پس بیست بار منشن یک نفر یک نفر است — آزاردهنده، اما هجوم نیست.
core-preset-one-account-posting-faster = یک حساب که سریع‌تر از تایپ معقول یک انسان پیام می‌فرستد، فارغ از محتوا. اسپمری را که متنش را فقط به‌اندازه‌ای تغییر می‌دهد که هر بار متفاوت به نظر برسد شناسایی می‌کند.
core-preset-over-how-many-seconds = در چند ثانیه
core-preset-span-counts-within-10 = بازه‌ای که شمارش در آن انجام می‌شود. ۱۰ یک انفجار کوتاه را می‌گیرد؛ ۶۰ سیلی پایدار را.
core-preset-separate-accounts-posting-same = حساب‌های مجزا که همزمان یک جمله را می‌فرستند. شکل یک هجوم.
core-preset-vector-defaults = پیش‌فرض‌های Vector
core-preset-raid-detection-running-here = تشخیص هجوم، که همین حالا اینجا فعال است. برای خواندن همهٔ قوانین آن را باز کنید یا نسخهٔ خودتان را ذخیره کنید.
core-preset-swarm-fresh-accounts-posting = انبوهی از حساب‌های تازه که یک جمله می‌فرستند
core-preset-built-anti-raid-policy = یک سیاست ضدهجوم داخلی: هجوم‌ها را پیشاپیش تشخیص می‌دهد و با فهرستی از مظنونان برای رسیدگی سریع به شما هشدار می‌دهد.
core-preset-what-these-rules-do = این قوانین چه می‌کنند
core-preset-every-rule-runs-here = همهٔ قوانینی که اینجا اجرا می‌شوند، به ترتیب.
core-preset-how-much-takes-trip = برای فعال شدن یک قانون چه مقدار لازم است، و نتیجه چقدر قطعی است.
core-preset-scam-links = پیوندهای کلاهبرداری
core-preset-blocks-link-shorteners-redirectors = کوتاه‌کننده‌های پیوند و تغییرمسیردهنده‌هایی را که کلاهبرداری‌ها پشتشان پنهان می‌شوند مسدود می‌کند.
core-preset-claim-airdrop-bit-ly = ایردراپ خود را از bit.ly/… دریافت کنید
core-preset-only-catches-shorteners-bundled = فقط کوتاه‌کننده‌های فهرست داخلی را می‌گیرد، به‌علاوهٔ هر دامنه‌ای که اضافه کنید.
core-preset-also-block-these-domains = این دامنه‌ها را هم مسدود کن
core-preset-one-per-line-bundled = هر خط یک مورد. فهرست داخلی کوتاه‌کننده‌ها همیشه شامل است.
core-preset-never-flag-these-domains = این دامنه‌ها را هرگز علامت نزن
core-preset-own-links-docs-anything = پیوندها، اسناد و هر چیز مورد اعتماد خودتان.
core-preset-no-spam = بدون اسپم
core-preset-same-message-over-over = یک پیام بارها و بارها، از یک حساب یا چند حساب.
core-preset-same-pitch-twelve-times = یک تبلیغ، دوازده بار
core-preset-counts-shapes-not-words = شکل را می‌شمارد، نه واژه را: تغییر حروف بزرگ و کوچک، نشانه‌گذاری یا ارقام به اسپمر کمکی نمی‌کند.
core-preset-word-filter = فیلتر واژه
core-preset-any-list-words-choose = هر فهرستی از واژه‌ها که انتخاب کنید، با استثنا برای هر کانال.
core-preset-spoilers-slurs-scam-phrase = لو دادن داستان، توهین، یا یک عبارت کلاهبرداری
core-preset-whole-words-default-filtering = به‌طور پیش‌فرض واژهٔ کامل، پس فیلتر کردن «art» به «start» کاری ندارد.
core-preset-allowed-these-channels = مجاز در این کانال‌ها
core-preset-filter-ignores-these-channels = فیلتر این کانال‌ها را کاملاً نادیده می‌گیرد.
core-preset-mass-tagging-name = منشن گروهی
core-preset-one-message-names-crowd = یک پیام که به‌جای یک فرد، جمعی را نام می‌برد.
core-preset-post-tagging-twelve-people = پستی که دوازده نفر را همزمان منشن می‌کند
core-preset-counts-distinct-people-per = افراد متفاوت را در هر پیام می‌شمارد: بیست بار منشن یک نفر یک نفر حساب می‌شود، چون همین است.
core-preset-announcement-channels-where-tagging = کانال‌های اطلاعیه که منشن همه در آن‌ها هدف است.
core-preset-rate-limit = محدودیت نرخ
core-preset-too-many-messages-too = پیام‌های بیش‌ازحد سریع از یک حساب، فارغ از محتوا.
core-preset-twelve-messages-ten-seconds = دوازده پیام در ده ثانیه
core-preset-counts-messages-not-content = پیام را می‌شمارد، نه محتوا را: یک تایپیست سریع در کانالی پرجنب‌وجوش ممکن است آن را فعال کند، پس پیش از روشن کردن پیش‌نمایش ببینید.
core-preset-start-from-scratch = شروع از صفر
core-preset-empty-policy-name-add = یک سیاست خالی. نامی بدهید، قوانین دلخواه را اضافه کنید و پیش از اجرای هر چیز پیش‌نمایش ببینید.
core-preset-whatever-community-actually-needs = هر آنچه این انجمن واقعاً نیاز دارد
core-preset-policy-no-rules-catches = سیاستی بدون قانون چیزی را نمی‌گیرد، و پیش‌نمایش هم همین را به شما می‌گوید.
core-preset-policy-name = نام سیاست
core-preset-what-will-see-list = آنچه در فهرست می‌بینید.
core-preset-add-many-like-any = هرچقدر می‌خواهید اضافه کنید. هر یک به‌تنهایی می‌تواند محکوم کند.
core-preset-these-channels-ignored-entirely = این کانال‌ها کاملاً نادیده گرفته می‌شوند.
core-preset-new-policy = سیاست جدید
core-preset-words = واژه‌ها
core-preset-patterns = الگوها
core-preset-rules = قوانین
core-preset-expressions = { $count ->
    [one] { $count } عبارت
   *[other] { $count } عبارت
} که با هر پیام تطبیق داده می‌شود.
core-preset-hits = { $count ->
    [one] { $count } مورد
   *[other] { $count } مورد
}
core-preset-then = { $first }، سپس { $next }
core-policy-posted-same-message-other = همان پیام را که { $count } عضو دیگر فرستاده‌اند فرستاد — «{ $quoted }»
core-policy-joined-burst = در یک موج { $count } نفره پیوست
core-policy-barely-posted = تقریباً چیزی نفرستاده است
core-policy-repeated-one-message-times = یک پیام را { $count ->
    [one] یک بار
   *[other] { $count } بار
} تکرار کرد
core-policy-posted-flagged-link = { $count ->
    [one] { $count } پیوند علامت‌خورده
   *[other] { $count } پیوند علامت‌خورده
} فرستاد
core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } پیوند علامت‌خورده
   *[other] { $count } پیوند علامت‌خورده
} فرستاد: { $domains }
core-policy-used-time = { $name } را { $count ->
    [one] (یک بار)
   *[other] ({ $count } بار)
} استفاده کرد
core-policy-matched-rule = با قانون { $rule } تطبیق یافت
core-policy-long-standing-member = عضو قدیمی
core-policy-sent-messages = در { $seconds } ثانیه { $count ->
    [one] { $count } پیام
   *[other] { $count } پیام
} فرستاد
core-raid-community-owner = مالک انجمن
core-raid-holds-role = دارای نقش
core-raid-posted-same-message-other = همان پیام را که { $count } عضو دیگر فرستاده‌اند فرستاد
core-raid-joined-last-24h = در ۲۴ ساعت گذشته پیوسته است
core-raid-never-posted = هرگز پیامی نفرستاده است
core-raid-only-message = فقط { $count ->
    [one] { $count } پیام
   *[other] { $count } پیام
}
core-raid-repeats-one-message = یک پیام را تکرار می‌کند
core-raid-long-standing-active-member = عضو قدیمی و فعال
core-raid-varied-conversation-history = تاریخچهٔ گفتگوی متنوع
core-community-svg-supported-community-icons = SVG برای نماد یا بنر انجمن پشتیبانی نمی‌شود
core-community-relay-stopped-answering = رله دیگر پاسخ نمی‌دهد
core-community-still-connecting-wait-moment = { $network } هنوز در حال اتصال است. لحظه‌ای صبر کنید و دوباره تلاش کنید.
core-community-none-community-relays-reachable = هیچ‌یک از رله‌های این انجمن روی { $network } در دسترس نیست.
core-community-no-relay-accepted-event = هیچ رله‌ای رویداد را نپذیرفت
core-community-no-relay-accepted-the-event-within = هیچ رله‌ای رویداد را در { $seconds } ثانیه نپذیرفت
core-community-only-community-staff-hold = فقط کارکنان انجمن کلید نوشتن این انجمن را دارند؛ از یک ادمین بخواهید ارتقای شما را دوباره بفرستد
core-community-already-invite-link-labeled = از قبل یک پیوند دعوت با برچسب «{ $label }» دارید. برچسب دیگری انتخاب کنید.
core-community-needs-permission = { $action } به مجوز { $permission } نیاز دارد
core-community-category-needs-name = دسته‌بندی به نام نیاز دارد
core-community-holds-most-categories = یک انجمن حداکثر { $max } دسته‌بندی دارد
core-community-no-room-another-category = جایی برای دسته‌بندی دیگر نیست
core-community-no-room-between-those = بین آن دسته‌بندی‌ها جایی نیست
core-community-no-room-between-those-channels = بین آن کانال‌ها جایی نیست
core-community-category-sets-own-permissions = این دسته‌بندی مجوزهای خودش را تعیین می‌کند، پس کانالی درون آن برای تغییر آن‌ها به مجوز مدیریت نقش‌ها نیاز دارد
core-community-duplicate-private-channel-read = نمی‌توانید کانال خصوصی‌ای را که نمی‌توانید بخوانید تکثیر کنید
core-community-channel-permissions-set-above = مجوزهای این کانال بالاتر از نقش‌های شما تنظیم شده‌اند، پس فقط کسی بالاتر از شما می‌تواند آن را تکثیر کند
core-community-channel-made-but-not = کانال ساخته شد، اما همهٔ موارد روی آن کپی نشد: { $error }
core-community-no-room-order-these = جایی برای ترتیب‌دادن این‌ها نیست
core-community-making-channel-private-needs = خصوصی کردن کانال به نقش‌های جدید در انجمن نیاز دارد
core-community-only-edit-private-channel = فقط می‌توانید کانال خصوصی‌ای را ویرایش کنید که می‌توانید بخوانید
core-community-channel-public-every-member = کانال عمومی است: همهٔ اعضا از قبل آن را می‌خوانند
core-community-channel-is-public-every-member-already = کانال عمومی است — همهٔ اعضا از قبل آن را می‌خوانند
core-community-not-authorized-manage-channel = مجاز به مدیریت دسترسی این کانال نیستید
core-community-channel-no-permission-less = کانال نقش دسترسی بدون مجوزی برای اعطا ندارد
core-community-channel-public-there-no = کانال عمومی است — دسترسی‌ای برای لغو وجود ندارد
core-community-owner-supreme-cannot-removed = مالک برتر است و حذف نمی‌شود
core-community-channel-access-role-not = نقش دسترسی این کانال هنوز تثبیت نشده است — پس از آن‌که صفحهٔ کنترل آن را ارائه کرد دوباره تلاش کنید
core-community-we-hold-no-key = کلیدی برای این کانال نداریم، پس نمی‌توانیم آن را بچرخانیم
core-community-roster-read-whole-no = فهرست اعضا کامل خوانده نشد، پس هنوز هیچ کانالی چرخانده نشد
core-community-the-roster-couldn-t-be-read = فهرست اعضا کامل خوانده نشد، پس هنوز هیچ کانالی چرخانده نشد؛ در پیگیری بعدی دوباره تلاش می‌شود
core-community-too-many-invite-links = پیوندهای دعوت برای همگام‌سازی بسیار زیادند: ابتدا چند تا را لغو کنید یا بگذارید منقضی شوند
core-community-private-channel-key-not = کلید این کانال خصوصی هنوز نرسیده است
core-community-copy-invite-list-read = نسخه‌ای از فهرست دعوت‌های شما خوانده نشد، پس رویش نوشته نمی‌شود: { $error }
core-community-channel-pins-sealed-under = سنجاق‌های این کانال با کلیدی که ندارید مهروموم شده‌اند؛ سنجاق کردن آن‌ها را پاک می‌کند
core-community-channel-already-holds-pins = این کانال از قبل { $max } سنجاق دارد؛ ابتدا یکی را بردارید
core-community-message-not-found-device = پیام در تاریخچهٔ این دستگاه پیدا نشد
core-community-message-wrap-no-longer = بستهٔ این پیام دیگر از رله‌های این انجمن ارائه نمی‌شود
core-community-message-from-key-epoch = آن پیام از دورهٔ کلیدی است که این دستگاه دیگر ندارد
core-community-message-seal-form-cannot = شکل مهروموم این پیام قابل سنجاق شدن نیست
core-community-message-proof-did-not = اثبات این پیام تأیید نشد
core-community-message-from-root-epoch = آن پیام از دورهٔ ریشه‌ای است که این دستگاه دیگر ندارد
core-community-no-invite-list-found = فهرست دعوتی برای لغو پیدا نشد
core-community-control-plane-read-whole = صفحهٔ کنترل کامل خوانده نشد
core-community-invite-expired = این دعوت منقضی شده است
core-community-invite-link-been-revoked = این پیوند دعوت لغو شده است
core-community-invite-bundle-not-found = بستهٔ دعوت روی رله‌ها پیدا نشد
core-community-timed-out-here-until = تا { $time } در اینجا محدودیت موقت دارید
core-community-not-authorized-kick-member = مجاز به اخراج این عضو نیستید
core-community-only-time-out-members = فقط می‌توانید برای اعضای پایین‌تر از خود با مجوز محدودیت موقت اعضا، محدودیت موقت بگذارید
core-community-nickname-hold-line-breaks = نام مستعار نمی‌تواند شامل شکست خط یا نویسهٔ کنترلی باشد
core-community-nickname-most-characters = نام مستعار حداکثر { $max } نویسه است
core-community-change-nickname-here = نمی‌توانید نام مستعار خود را اینجا تغییر دهید
core-community-only-change-nicknames-members = فقط می‌توانید نام مستعار اعضای پایین‌تر از خود را با مجوز مدیریت نام‌های مستعار تغییر دهید
core-community-do-not-outrank-member = جایگاه شما از این عضو بالاتر نیست
core-community-rescuing-stranded-members-requires = نجات اعضای گرفتار به اختیار چرخش کلید نیاز دارد (مالک یا مجوز مسدود کردن اعضا)
core-community-rescue-requires-split-community = نجات به انجمن تفکیک‌شده نیاز دارد (کلید کنترل در دست نیست)
core-community-dissolved-accepts-no-new = این انجمن منحل شده است — اقدام نظارتی جدیدی نمی‌پذیرد
core-community-hide-message-channel = نمی‌توانید آن پیام را در این کانال پنهان کنید
core-community-only-owner-dissolve-community = فقط مالک می‌تواند انجمن را منحل کند
core-community-been-dissolved-cannot-founded = این انجمن منحل شده است؛ دوباره بنیان‌گذاری نمی‌شود
core-community-founding-requires-ban-permission = بنیان‌گذاری دوباره به مجوز مسدود کردن اعضا و بالاتر بودن از همهٔ اعضای حذف‌شده نیاز دارد
core-community-control-plane-too-deep = صفحهٔ کنترل انجمن اکنون برای خواندن کامل بسیار عمیق است؛ بنیان‌گذاری دوباره متوقف شد تا عضوی جا نماند.
core-community-do-member = نمی‌توانید این کار را با این عضو انجام دهید
core-community-move-them-voice-channel = آن‌ها را به یک کانال صوتی ببرید
core-community-banned-from-community = شما از این انجمن مسدود شده‌اید
core-community-fragment-would-not-open = یک قطعه باز نشد و ممکن است تازه‌ترین نسخه باشد — از نوشتن خودداری می‌شود
core-community-no-relay-we-write = هیچ‌یک از رله‌هایی که در آن‌ها می‌نویسیم به خواندن پاسخ نداد
core-community-hold-fragments-refusing-rewrite = { $count } از { $total } قطعه در دست است — از بازنویسی مجموعه‌ای که کامل نخوانده‌ایم خودداری می‌شود
core-community-tombstone-published-but-relays = سنگ‌قبر منتشر شد اما روی رله‌ها نیست
core-community-admin-rights-synced-device = اختیارات ادمین شما هنوز روی این دستگاه همگام نشده است — انجمن را دوباره باز کنید و دوباره تلاش کنید
core-community-founded-mid-action-epoch = انجمن در میانهٔ عملیات دوباره بنیان‌گذاری شد (دورهٔ { $old } ← { $new })؛ دوباره تلاش کنید
core-community-hold-community-staff-write = کلید نوشتن کارکنان این انجمن را ندارید، پس هنوز نمی‌توانید کسی را به کارکنان ارتقا دهید
core-community-held-staff-write-key = کلید نوشتن کارکنان این انجمن خراب است؛ پیش از ارتقا دوباره همگام کنید
core-community-only-community-owner-grant = فقط مالک انجمن می‌تواند @admin اعطا کند
core-community-only-community-owner-revoke = فقط مالک انجمن می‌تواند @admin را لغو کند
core-community-managing-roles-needs-manage = مدیریت نقش‌ها به مجوز مدیریت نقش‌ها نیاز دارد
core-community-role-current-state-could = وضعیت فعلی این نقش دریافت نشد؛ پس از آن‌که رله‌ها صفحهٔ کنترل را ارائه کردند دوباره تلاش کنید
core-community-holds-most-roles = یک انجمن حداکثر { $max } نقش دارد
core-community-there-no-room-beneath = زیر نقش شما جایی برای نقش جدید نیست؛ ابتدا ترتیب نقش‌ها را تغییر دهید
core-community-give-role-permissions-hold = نمی‌توانید به نقش مجوزهایی بدهید که خودتان ندارید
core-community-only-edit-roles-beneath = فقط می‌توانید نقش‌های پایین‌تر از نقش خود را ویرایش کنید
core-community-role-channel-changed-once = کانال یک نقش پس از ساخته شدن قابل تغییر نیست
core-community-move-permissions-hold = نمی‌توانید «{ $role }» را جابه‌جا کنید: مجوزهایی دارد که شما ندارید
core-community-still-uses-legacy-roster = این انجمن هنوز از فهرست قدیمی استفاده می‌کند
core-community-roles-read-try-again = نقش‌های انجمن خوانده نشد؛ دوباره تلاش کنید
core-community-no-room-left-bottom = پایین جایی نمانده است؛ ابتدا ترتیب نقش‌ها را تغییر دهید
core-community-only-move-roles-beneath = فقط می‌توانید نقش‌های پایین‌تر از نقش خود را، به جایی پایین‌تر از نقش خود، جابه‌جا کنید
core-community-no-room-between-those-roles-move = بین آن نقش‌ها جایی نیست؛ ابتدا یکی از همسایه‌ها را جابه‌جا کنید
core-community-moving-there-would-take = جابه‌جایی «{ $role }» به آنجا آن را از اعضایی می‌گیرد که شما نمی‌توانید به آن‌ها بدهید
core-community-only-delete-roles-beneath = فقط می‌توانید نقش‌های پایین‌تر از نقش خود را حذف کنید
core-community-give-everyone-permissions-hold = نمی‌توانید به همه مجوزهایی بدهید که خودتان ندارید
core-community-only-channel-permissions-set = فقط مجوزهای کانال را می‌توان برای هر کانال تعیین کرد
core-community-no-such-channel-category = چنین کانال یا دسته‌بندی‌ای وجود ندارد
core-community-owner-holds-every-permission = مالک همه‌جا همهٔ مجوزها را دارد
core-community-only-set-permissions-hold = فقط می‌توانید مجوزهایی را تعیین کنید که خودتان دارید، برای نقش‌ها و اعضای پایین‌تر از خود
core-community-syncing-swaps-permissions-set = همگام‌سازی مجوزهایی را عوض می‌کند که نمی‌توانید تعیین کنید؛ از کسی که می‌تواند بخواهید
core-community-change-who-see-private = نمی‌توانید تغییر دهید چه کسی این کانال خصوصی را می‌بیند: خودتان به آن دسترسی ندارید.
core-community-device-hold-channel-key = این دستگاه کلید آن کانال را ندارد
core-community-active-signer-account = امضاکنندهٔ فعال این حساب نیست
core-community-roster-read-whole-no-key-delivered = فهرست اعضا کامل خوانده نشد؛ کلیدی تحویل داده نشد
core-community-only-owner-moves-community = فقط مالک می‌تواند انجمن را به نقش‌های جدید ببرد
core-community-already-uses-new-roles = این انجمن از قبل از نقش‌های جدید استفاده می‌کند
core-community-moves-new-roles-most = انجمن حداکثر با { $max } کانال به نقش‌های جدید منتقل می‌شود
core-community-too-many-roles-carry = نقش‌ها برای انتقال بسیار زیادند
core-community-the-control-plane-couldn-t-be = صفحهٔ کنترل کامل خوانده نشد؛ چیزی تغییر نکرد
core-community-member-holds-permissions-their = این عضو مجوزهایی دارد که شما ندارید، پس تصمیم‌هایش قابل نگهداری نیست؛ از کسی که دارد بخواهید
core-community-member-decided-more-than = این عضو بیش از آنچه یک رکورد نگه می‌دارد تصمیم گرفته است؛ چیزی تغییر نکرد
core-community-member-earlier-record-being = رکورد قبلی این عضو ارائه نمی‌شود؛ چیزی تغییر نکرد، کمی بعد دوباره تلاش کنید
core-community-only-owner-sets-owner = فقط مالک می‌تواند نقش‌های مالک را تعیین کند
core-community-owner-holds-roles-only = مالک نقش‌ها را فقط در نقش‌های جدید دارد
core-community-only-change-roles-members = فقط می‌توانید نقش‌های اعضای پایین‌تر از خود را تغییر دهید
core-community-grant-beneath-own-role = نمی‌توانید «{ $role }» را اعطا کنید: پایین‌تر از نقش شما نیست
core-community-remove-beneath-own-role = نمی‌توانید «{ $role }» را بردارید: پایین‌تر از نقش شما نیست
core-community-member-holds-most-roles = یک عضو حداکثر { $max } نقش دارد
core-community-give-opens-access-someone = نمی‌توانید { $what } را بدهید: به { $channels } دسترسی می‌دهد که خودتان ندارید. کسی که دسترسی دارد باید این کار را بکند، یا ابتدا خودتان دسترسی بگیرید.
core-community-member-current-grant-could = اعطای فعلی این عضو دریافت نشد؛ پس از آن‌که رله‌ها صفحهٔ کنترل را ارائه کردند دوباره تلاش کنید
core-community-editing-banlist-needs-ban = ویرایش فهرست مسدودشدگان به مجوز مسدود کردن اعضا نیاز دارد
core-community-you-do-not-outrank-a-member = جایگاه شما از عضوی که این مسدودسازی هدف می‌گیرد بالاتر نیست
core-community-private-channel-details-sealed = جزئیات این کانال خصوصی با کلیدی مهروموم شده که این دستگاه ندارد
core-community-history-read-full-try = تاریخچهٔ این انجمن کامل خوانده نشد؛ لحظه‌ای دیگر دوباره تلاش کنید
core-move-relay-address = { $address } نشانی رله نیست
core-move-community-needs-least-one = انجمن دست‌کم به یک رله نیاز دارد
core-move-community-lists-most-relays = یک انجمن حداکثر { $max } رله فهرست می‌کند
core-move-answer = { $relay } پاسخ نداد
core-move-account-changed-during-move = حساب در حین انتقال تغییر کرد
core-move-accept-which-concord-community = { $relay } مورد { $what } را که انجمن Concord به آن نیاز دارد نمی‌پذیرد، پس چیزی تغییر نکرد. پاسخ آن: { $error }
core-move-rate-limiting-check-relay = بررسی را محدود می‌کرد، و رله‌ای که زیر بار آنچه را پذیرفته رها می‌کند، هنگام شلوغی پست‌های این انجمن را از دست می‌دهد.
core-move-said-saved-test-but = { $relay } گفت یک { $what } آزمایشی را ذخیره کرده اما آن را پس نمی‌دهد، پس چیزی تغییر نکرد.{ $load }
core-move-only-reached-over-device = { $relay } فقط از طریق { $kind } در دسترس است و این دستگاه اکنون از { $kind } استفاده نمی‌کند، پس بررسی نشد و چیزی تغییر نکرد.
core-move-checking = در حال بررسی { $relay }
core-move-checking-relays = در حال بررسی { $count ->
    [one] { $count } رله
   *[other] { $count } رله
}
core-move-copying-message-history-far = در حال کپی تاریخچهٔ پیام‌ها ({ $count } تاکنون)
core-move-refused-some-message-history = { $relay } بخشی از تاریخچهٔ پیام‌ها را رد کرد ({ $error })
core-move-catching-up-anything-posted = در حال رسیدن به آنچه در این میان فرستاده شده
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } تاریخچهٔ کانال
   *[other] { $count } تاریخچهٔ کانال
} از رله‌های قدیمی کامل خوانده نشد، پس ممکن است برخی پست‌های قدیمی روی رله‌های جدید نباشند
core-move-reading-community-from-relays = در حال خواندن انجمن از رله‌هایش
core-move-none-relays-could-read = هیچ‌یک از رله‌هایش خوانده نشد
core-move-read-end = { $relay } تا انتها خوانده نشد
core-move-read-whole = کامل خوانده نشد
core-move-community-rules-read-full = قوانین این انجمن کامل خوانده نشد ({ $error })، پس چیزی تغییر نکرد.
core-move-parts-community-history-read = { $count ->
    [one] { $count } بخش
   *[other] { $count } بخش
} از تاریخچهٔ انجمن از رله‌های قدیمی کامل خوانده نشد
core-move-copying-community-structure = در حال کپی ساختار انجمن
core-move-accept-all-community-events = { $relay } همهٔ رویدادهای انجمن را نپذیرفت، پس چیزی تغییر نکرد. پاسخ آن: { $error }
core-move-confirming-holds = در حال تأیید این‌که { $relay } آن را دارد
core-move-accepted-community-events-but = { $relay } رویدادهای انجمن را پذیرفت اما همه را پس نمی‌دهد، پس چیزی تغییر نکرد.
core-move-announcing-move = در حال اعلام انتقال
core-move-community-no-longer-held = این انجمن دیگر در دست نیست
core-move-community-relays-changed-while = رله‌های انجمن در حین این انتقال تغییر کردند، پس چیزی اعلام نشد؛ دوباره تلاش کنید
core-move-none-current-relays-took = هیچ‌یک از رله‌های فعلی اعلان را نپذیرفت، پس اعضا نمی‌توانستند از انتقال باخبر شوند و چیزی تغییر نکرد ({ $error })
core-move-take-announcement = { $relay } اعلان را نپذیرفت ({ $error })
core-move-updating-community-list = در حال به‌روزرسانی فهرست انجمن‌های شما
core-channel-join-calls-channel = نمی‌توانید به تماس‌های این کانال بپیوندید
core-channel-only-channel-writers-post = فقط نویسندگان این کانال می‌توانند اینجا پیام بفرستند
core-crypto-account-changed-before-write = حساب پیش از این نوشتن تغییر کرد؛ کلید آن دیگر باز نیست
core-crypto-decryption-failed-wrong-key = رمزگشایی ناموفق بود (کلید نادرست یا داده خراب)
core-crypto-account-key-derivation-from = اشتقاق کلید این حساب از Vectorی جدیدتر است؛ برای باز کردن آن به‌روزرسانی کنید
core-crypto-account-key-derivation-record = رکورد اشتقاق کلید این حساب آسیب دیده است
core-crypto-account-encryption-changed-while = رمزگذاری این حساب هنگام باز کردن قفل تغییر کرد؛ PIN را دوباره وارد کنید
core-crypto-incorrect-password = گذرواژه نادرست است
core-crypto-encryption-failed = رمزگذاری ناموفق بود: { $error }
core-crypto-file-too-large-encrypt = فایل برای رمزگذاری به‌عنوان یک پیوست بیش‌ازحد بزرگ است (بیش از ۶۴ گیبی‌بایت)
core-crypto-refusing-download-name-outside = از پذیرفتن نام دانلودی که بیرون از پوشهٔ دانلود است خودداری می‌شود
core-crypto-file-changed-while-being = فایل هنگام ارسال تغییر کرد. برای ارسال، دوباره آن را پیوست کنید.
core-delete-account-changed-before-deletion = حساب پیش از امضای حذف تغییر کرد
core-emoji-pack-not-found-any = بسته روی هیچ رله‌ای پیدا نشد
core-emoji-equip-most-packs-remove = حداکثر { $max } بسته می‌توانید فعال کنید. برای افزودن بستهٔ دیگر یکی را بردارید.
core-emoji-pack-hold-most-emojis = یک بسته حداکثر { $max } ایموجی دارد.
core-emoji-cannot-delete-pack-own = بسته‌ای را که مال شما نیست نمی‌توانید حذف کنید
core-emoji-account-swapped-during-reorder = حساب در حین تغییر ترتیب عوض شد — لغو شد
core-send-too-large-send-once = برای ارسال بیش‌ازحد بزرگ است: { $size } پس از رمزگذاری، رله‌ها حداکثر ۶۴ کیلوبایت می‌پذیرند
core-send-read-file = فایل خوانده نشد: { $error }
core-send-upload-failed = آپلود ناموفق بود:
core-send-upload-failed-error = آپلود ناموفق بود: { $error }
core-send-no-relay-accepted-message = هیچ رله‌ای پیام را نپذیرفت.
core-send-failed-send-dm-after = ارسال پیام مستقیم پس از { $max } تلاش ناموفق بود (هیچ رله‌ای بستهٔ هدیه را نپذیرفت)
core-send-invalid-npub = npub نامعتبر: { $error }
core-i2p-service-port-i2p-sam = سرویس روی درگاه { $port } پل SAM مربوط به I2P نیست.
core-i2p-sam-port = SAM { $version } روی درگاه { $port }
core-i2p-not-answering = پاسخ نمی‌دهد
core-i2p-building = در حال ساخت… { $seconds } ثانیه
core-i2p-off-i2p-only = خاموش (فقط I2P)
core-i2p-no-outproxy-answering = هیچ outproxy‌ای پاسخ نمی‌دهد
core-i2p-through = از طریق { $name }
core-i2p-not-used-yet = هنوز استفاده نشده
core-i2p-reach-i2p-router-127 = دسترسی به مسیریاب I2P شما در 127.0.0.1:{ $port } ممکن نیست.
core-i2p-router-open-session = مسیریاب شما نتوانست نشستی باز کند: { $error }
core-i2p-lost-i2p-session-reconnecting = نشست I2P قطع شد. در حال اتصال دوباره.
core-i2p-refused-port = درگاه { $port } را رد کرد ({ $code })
core-i2p-busy = مشغول ({ $code })
core-i2p-router-closed-session = مسیریاب نشست را بست
core-i2p-router-closed-connection = مسیریاب اتصال را بست
core-i2p-no-router-answered-port = هیچ مسیریابی روی درگاه { $port } پاسخ نداد
core-i2p-found-router-sam = یک مسیریاب پیدا شد. SAM { $version }.
core-i2p-no-router-answered-on-this-port = هیچ مسیریابی روی این درگاه پاسخ نداد.
core-i2p-port-sam-bridge = این درگاه پل SAM نیست.
core-i2p-router-asks-sam-username = مسیریاب شما نام کاربری و گذرواژهٔ SAM می‌خواهد.
core-i2p-router-turned-down-sam = مسیریاب شما نام کاربری یا گذرواژهٔ SAM را نپذیرفت.
core-i2p-router-sam-too-old = SAM مسیریاب شما بسیار قدیمی است. Vector به ۳٫۲ یا جدیدتر نیاز دارد.
core-i2p-router-speaks-sam-vector = مسیریاب شما SAM { $version } را پشتیبانی می‌کند. Vector به ۳٫۲ یا جدیدتر نیاز دارد.
core-i2p-looking = در حال جست‌وجو…
core-i2p-tunnels = تونل‌ها
core-i2p-ready = آماده
core-i2p-waiting = در انتظار…
core-image-svg-images-supported-use = تصاویر SVG پشتیبانی نمی‌شوند؛ از PNG، JPEG، GIF یا WebP استفاده کنید
core-image-not-image-vector-read = تصویری نیست که Vector بتواند بخواند (PNG، JPEG، GIF یا WebP)
core-image-read-strip-metadata = این { $format } برای حذف فراداده‌اش خوانده نشد
core-image-x-too-many-pixels = این تصویر { $width }x{ $height } است: برای کدگذاری دوباره پیکسل‌های بیش‌ازحد دارد
core-image-brought-under-kb = این تصویر را نمی‌توان به زیر { $size } کیلوبایت رساند
core-image-gif-declares-x-canvas = این GIF بوم { $width }x{ $height } اعلام می‌کند؛ حداکثر 4096x4096
core-inbox-i2p-only-their-inbox = حالت فقط I2P روشن است، پس رله‌های صندوق ورودی آن‌ها خاموش‌اند.
core-inbox-their-inbox-relays-only = رله‌های صندوق ورودی آن‌ها فقط از طریق { $network } در دسترس‌اند.
core-inbox-none-their-inbox-relays = هیچ‌یک از رله‌های صندوق ورودی آن‌ها روی این شبکه در دسترس نیست.
core-inbox-i2p-only-vector-find = حالت فقط I2P روشن است، پس Vector نمی‌تواند رله‌های صندوق ورودی آن‌ها را پیدا کند.
core-inbox-vector-find-their-inbox = Vector نمی‌تواند رله‌های صندوق ورودی آن‌ها را روی این شبکه پیدا کند.
core-app-dms-no-per-message = پیام‌های مستقیم انقضای جداگانه برای هر پیام ندارند
core-app-only-own-author-withdraw = فقط نویسندهٔ واکنش می‌تواند آن را پس بگیرد
core-app-empty-image-file = فایل تصویر خالی است
core-app-no-blossom-servers-configured = هیچ سرور Blossom تنظیم نشده است
core-app-not-vector-invite-link = پیوند دعوت Vector نیست
core-app-community-been-dissolved-invite = این انجمن منحل شده است — دعوت حذف شد
core-app-npub-hex-pubkey = { $bot } npub یا کلید عمومی هگزادسیمال نیست
core-app-empty-file = فایل خالی است
core-app-community-been-dissolved = این انجمن منحل شده است
core-app-reacted-message-not-found = پیامی که به آن واکنش داده شده پیدا نشد
core-app-message-not-found-already = پیام پیدا نشد (شاید قبلاً حذف شده؟)
core-app-no-such-channel-community = چنین کانالی در این انجمن نیست
core-app-private-channel-no-key = این کانال خصوصی هنوز کلیدی ندارد (در انتظار تحویل کلید جدید)
core-app-moderation-tools-require-concord = ابزارهای نظارت به انجمن Concord v2 نیاز دارند
core-app-policies-require-concord-v2 = سیاست‌ها به انجمن Concord v2 نیاز دارند
core-app-policy-exceeds-maximum-document = سیاست از حداکثر اندازهٔ سند بیشتر است
core-app-none-relays-answered = هیچ‌یک از رله‌های شما پاسخ نداد
core-app-founding-requires-concord-v2 = بنیان‌گذاری دوباره به انجمن Concord v2 نیاز دارد
core-app-kicking-requires-concord-v2 = اخراج به انجمن Concord v2 نیاز دارد
core-app-pins-only-available-concord = سنجاق‌ها فقط در انجمن‌های Concord v2 در دسترس‌اند
core-app-message-not-pinned = آن پیام سنجاق نشده است
core-app-pin-carries-no-attachment = این سنجاق پیوستی ندارد
core-app-roles-need-concord-v2 = نقش‌ها به انجمن Concord v2 نیاز دارند
core-app-new-roles-channel-access = در نقش‌های جدید، دسترسی کانال روی خود کانال تعیین می‌شود
core-app-needs-concord-v2-community = این به انجمن Concord v2 نیاز دارد
core-app-rescuing-requires-concord-v2 = نجات به انجمن Concord v2 نیاز دارد
core-app-community-image-url-refused = نشانی تصویر انجمن رد شد: { $error }
core-app-community-image-too-large = تصویر انجمن بیش‌ازحد بزرگ است
core-app-community-image-failed-integrity = تصویر انجمن در بررسی یکپارچگی ناموفق بود
core-app-relay-address = { $relay } نشانی رله نیست
core-app-voice-relay-https-address = { $relay }: رلهٔ صوتی یک نشانی https:// است
core-app-most-voice-relays = حداکثر { $max } رلهٔ صوتی
core-app-join-leave-messages-go = پیام‌های پیوستن و ترک به یک کانال گفتگو می‌روند
core-app-new-members-start-public = اعضای جدید در یک کانال متنی یا تالار عمومی شروع می‌کنند
core-app-send-uncompressed-share = { $error }؛ آن را فشرده‌نشده بفرستید تا همان‌طور که هست به اشتراک گذاشته شود
core-app-invalid-nsec = nsec نامعتبر: { $error }
core-media-file-changed-while-being = فایل هنگام انتقال به داخل تغییر کرد
core-media-keep-file = فایل نگه داشته نشد: { $error }
core-net-only-http-urls-allowed = فقط نشانی‌های HTTP(S) مجاز است
core-net-private-internal-ip-addresses = نشانی‌های IP خصوصی یا داخلی مجاز نیستند
core-net-local-hostnames-not-allowed = نام‌های میزبان محلی مجاز نیستند
core-net-vector-open-local-proxy = Vector نتوانست پروکسی محلی خود را باز کند.
core-net-network-changed = شبکه تغییر کرد.
core-embed-not-post-article-video = ارجاع به پست، مقاله یا ویدیو نیست
core-embed-not-found-any-relay = روی هیچ رله‌ای پیدا نشد
core-embed-repost-say-what-reposted = این بازنشر نمی‌گوید چه چیزی را بازنشر کرده است
core-embed-reposted-post-wasn-found = پست بازنشرشده پیدا نشد
core-embed-unsupported-nostr-event-kind = رویداد Nostr پشتیبانی‌نشده (نوع { $kind })
core-notify-sent-message = پیامی فرستاد
core-notify-sent-you-a-message = برای شما پیامی فرستاد
core-notify-new-message = پیام جدید
core-notify-received-message = پیامی دریافت کردید
core-pins-pin-up-chats-unpin = حداکثر { $max } گفتگو را می‌توانید سنجاق کنید — ابتدا سنجاق یکی را بردارید
core-pins-chat-not-pinned = آن گفتگو سنجاق نشده است
core-profile-relays-one-vector-read = پروفایل شما روی رله‌ها از نوعی نیست که Vector بتواند بخواند، پس به همان حال رها شد
core-profile-find-profile-relays = پروفایل شما روی رله‌هایتان پیدا نشد
core-profile-read-profile-from-relays = پروفایل شما از رله‌هایتان خوانده نشد
core-rail-arranged-newer-version-vector = این نوار با نسخه‌ای جدیدتر از Vector چیده شده است
core-rail-holds-most-folders = یک نوار حداکثر { $max } پوشه دارد
core-rail-no-such-folder = چنین پوشه‌ای وجود ندارد
core-rail-no-such-row = چنین ردیفی وجود ندارد
core-rail-no-such-community = چنین انجمنی وجود ندارد
core-download-file-exceeds-maximum-download = فایل از حداکثر اندازهٔ دانلود بیشتر است
core-download-cancelled = دانلود لغو شد
core-download-failed-prepare-download = آماده‌سازی دانلود ناموفق بود
core-download-failed-save-download = ذخیرهٔ دانلود ناموفق بود
core-expiry-message-already-expired = آن پیام قبلاً منقضی شده است
core-signer-network-changed-try-again = شبکه تغییر کرد. دوباره تلاش کنید.
core-signer-connected-yet = امضاکنندهٔ شما هنوز متصل نیست.
core-signer-invalid-bunker-url = نشانی bunker نامعتبر: { $error }
core-start-pinned = آن را نمی‌توان سنجاق کرد
core-start-pins-were-arranged-newer = سنجاق‌های شما با Vectorی جدیدتر چیده شده‌اند؛ برای تغییر آن‌ها به‌روزرسانی کنید
core-start-holds-up-pins = منوی شروع حداکثر { $max } سنجاق دارد
core-sync-archive-full-chats = بایگانی پر است ({ $max } گفتگو)
core-sync-still-syncing-settings-try = هنوز تنظیمات شما در حال همگام‌سازی است، لحظه‌ای دیگر دوباره تلاش کنید
core-sync-list-full-would-no = این فهرست پر است: دیگر در یک رویداد جا نمی‌شود
core-tor-exit-timed-out-reaching = خروجی Tor در رسیدن به این سرور از زمان گذشت.
core-tor-timed-out-building-path = Tor در ساخت مسیر از زمان گذشت. دوباره تلاش کنید.
core-tor-server-refused-connection-from = این سرور اتصال از Tor را رد کرد.
core-tor-no-tor-exit-allows = هیچ خروجی Tor این درگاه را مجاز نمی‌داند.
core-tor-exit-find-server = خروجی Tor نتوانست این سرور را پیدا کند.
core-tor-exit-reach-server = خروجی Tor نتوانست به این سرور برسد.
core-tor-server-closed-connection = این سرور اتصال را بست.
core-tor-relays-busy-try-again = رله‌های Tor مشغول‌اند. دوباره تلاش کنید.
core-tor-onion-service-found = این سرویس onion پیدا نمی‌شود.
core-tor-onion-service-online-right = این سرویس onion اکنون آنلاین نیست.
core-tor-reach-onion-service = به این سرویس onion دسترسی پیدا نشد.
core-tor-onion-service-answered-incorrectly = این سرویس onion پاسخ نادرست داد.
core-tor-onion-service-needs-key = این سرویس onion به کلیدی نیاز دارد که Vector ندارد.
core-tor-onion-address-valid = آن نشانی onion معتبر نیست.
core-tor-reach-server = Tor نتوانست به این سرور برسد.
core-tor-needs-data-directories = Tor به پوشه‌های داده‌اش نیاز دارد.
core-tor-timed-out-after = Tor پس از { $seconds } ثانیه از زمان گذشت.
core-tor-closed-connection = Tor اتصال را بست.
core-tor-program-port-tor = برنامه‌ای که روی این درگاه است Tor نیست.
core-tor-refused-vector-connection = Tor اتصال Vector را رد کرد.
core-tor-answered-incorrectly = Tor پاسخ نادرست داد.
core-tor-exit-policy-refused-connection = سیاست خروجی Tor این اتصال را رد کرد.
core-tor-exit-reach-server-network = خروجی Tor نتوانست به شبکهٔ این سرور برسد.
core-tor-onion-service-descriptor-invalid = توصیفگر این سرویس onion نامعتبر است.
core-tor-waiting-tor-port-open = در انتظار Tor روی درگاه { $port }. Tor Browser را باز کنید یا tor را اجرا کنید.
core-tor-waiting-tor-open-tor = در انتظار Tor. Tor Browser را باز کنید یا tor را اجرا کنید.
core-tor-vector-built-without-tor = Vector بدون ویژگی `tor` ساخته شده است.
core-tor-install-via-brew-install = با `brew install obfs4proxy` نصب کنید.
core-tor-install-via-apt-install = با `apt install obfs4proxy` (یا مدیر بستهٔ توزیع خود) نصب کنید.
core-tor-download-obfs4proxy-exe-from = `obfs4proxy.exe` را از torproject.org دانلود کنید و به PATH اضافه کنید.
core-tor-obfs4-supported-android-yet = Obfs4 هنوز روی اندروید پشتیبانی نمی‌شود.
core-tor-install-obfs4proxy-platform-add = `obfs4proxy` را برای پلتفرم خود نصب کنید و به PATH اضافه کنید.
core-tor-obfs4-bridges-configured-but = پل‌های Obfs4 تنظیم شده‌اند اما `obfs4proxy` (یا `lyrebird`) پیدا نشد. { $hint }
core-tor-not-running = Tor اجرا نمی‌شود
core-transfer-code-look-right-number = این کد درست به نظر نمی‌رسد. یک عدد و سه واژه است، مثل 7-orbit-lemon-stage.
core-transfer-one-code-words-check = «{ $word }» یکی از واژه‌های کد نیست. املا را بررسی کنید.
core-transfer-account-no-key-device = این حساب کلیدی روی این دستگاه ندارد که منتقل شود
core-transfer-newer-transfer-replaced-one = انتقالی جدیدتر جای این را گرفت
core-transfer-no-transfer-running = هیچ انتقالی در جریان نیست
core-transfer-codes-match-check-code = کدها یکسان نبودند. کد را بررسی کنید و دوباره تلاش کنید.
core-transfer-another-device-tried-use = دستگاه دیگری سعی کرد از این کد استفاده کند، پس انتقال متوقف شد. با کد جدید دوباره شروع کنید.
core-transfer-both-devices-signed-new = هر دو دستگاه وارد شده‌اند. در دستگاه جدید، در صفحهٔ ورود «ورود با دستگاه دیگر» را انتخاب کنید.
core-transfer-neither-device-signed-signed = هیچ‌یک از دستگاه‌ها وارد نشده‌اند. در دستگاهی که وارد شده، تنظیمات را باز کنید و «ورود در دستگاه دیگر» را انتخاب کنید.
core-transfer-other-device-running-different = دستگاه دیگر نسخهٔ متفاوتی از Vector دارد. هر دو را به‌روزرسانی کنید و دوباره تلاش کنید.
core-transfer-declined-other-device = انتقال در دستگاه دیگر شما رد شد.
core-transfer-account-arrive-intact-nothing = حساب سالم نرسید، پس چیزی ذخیره نشد. دوباره تلاش کنید.
core-transfer-number-entered-wrong-too = عدد بیش از حد مجاز اشتباه وارد شد. دوباره شروع کنید.
core-transfer-something-went-wrong-between = مشکلی بین دستگاه‌ها پیش آمد. دوباره تلاش کنید.
core-transfer-both-devices-same-side = هر دو دستگاه در یک سوی انتقال‌اند. یکی باید وارد شده و دیگری جدید باشد.
core-transfer-the-number-was-entered-wrong-too = عدد در دستگاه دیگر شما بیش از حد مجاز اشتباه وارد شد. دوباره شروع کنید.
core-transfer-other-device-stopped-waiting = دستگاه دیگر شما دیگر منتظر نیست. دوباره شروع کنید.
core-transfer-cancelled-other-device = انتقال در دستگاه دیگر شما لغو شد.
core-transfer-lost-connection-relays-check = اتصال به رله‌ها قطع شد. اتصال خود و درست بودن ساعت دستگاه را بررسی کنید.
core-transfer-nothing-happened-while-transfer = مدتی هیچ اتفاقی نیفتاد، پس انتقال متوقف شد. هر وقت آماده بودید دوباره شروع کنید.
core-transfer-code-expired-start-again = کد منقضی شد. برای کد جدید دوباره شروع کنید.
core-transfer-reach-relays-check-connection = دسترسی به رله‌ها ممکن نبود. اتصال خود را بررسی کنید و دوباره تلاش کنید.
core-network-valid-server-address = این نشانی سرور معتبر نیست.
core-network-enter-b32-i2p-address = یک نشانی .b32.i2p وارد کنید.
core-network-enter-onion-address = یک نشانی .onion وارد کنید.
core-network-addresses-supported-yet = نشانی‌های { $kind } هنوز پشتیبانی نمی‌شوند.
core-network-already-running = یک شبکه از قبل در حال اجراست.
core-network-add-up-8-outproxies = حداکثر ۸ outproxy می‌توانید اضافه کنید.
core-network-enter-name-up-32 = نامی تا ۳۲ نویسه وارد کنید.
core-network-enter-b32-i2p-i2p = یک نشانی .b32.i2p یا .i2p وارد کنید.
core-network-outproxy-already-list = این outproxy از قبل در فهرست است.
core-network-keep-one-outproxy-turn = یک outproxy را روشن نگه دارید، یا حالت فقط I2P را روشن کنید.
core-network-save-applies-until-vector = ذخیره نشد. تا راه‌اندازی دوبارهٔ Vector اعمال می‌شود.
core-network-i2p-address = نشانی I2P
core-network-vector-still-connecting = Vector هنوز در حال اتصال است.
core-network-still-connecting = { $network } هنوز در حال اتصال است.
core-network-cant-reach-tor = دسترسی به Tor در 127.0.0.1:{ $port } ممکن نیست.
core-network-i2p-name-router-address = این نام I2P در دفترچهٔ نشانی مسیریاب شما نیست. از نشانی .b32.i2p آن استفاده کنید.
core-network-i2p-address-online-right = این نشانی I2P اکنون آنلاین نیست.
core-network-outproxy-reach-server = outproxy با نام { $name } نتوانست به این سرور برسد.
core-network-no-outproxy-here-allows = هیچ outproxy‌ای در اینجا درگاه { $port } را مجاز نمی‌داند.
core-network-timed-out = زمان به پایان رسید.
core-network-use-wss-ws-i2p = از wss:// استفاده کنید، یا برای نشانی .i2p یا .onion از ws://.
core-network-relay-url-must-include = نشانی رله باید شامل میزبان باشد
core-network-server-only-reachable-over = این سرور فقط از طریق { $network } در دسترس است.
core-network-vector-reach-addresses-yet = Vector هنوز نمی‌تواند به نشانی‌های { $network } برسد.
core-network-i2p-only-server-off = حالت فقط I2P روشن است، پس این سرور خاموش است.
core-network-i2p-reach-bare-ip = I2P نمی‌تواند به نشانی IP خام برسد.
core-network-local-addresses-reachable-over = نشانی‌های محلی از طریق I2P در دسترس نیستند.
core-network-blocked = مسدود: { $detail }
core-network-inside = درون { $network }
core-network-through = از طریق { $address } آن
core-network-through-tor = از طریق Tor
core-network-through-outproxy = از طریق outproxy با نام { $name }
core-network-through-an-outproxy = از طریق یک outproxy
core-network-build-include = این نسخه شامل { $network } نیست.
core-network-look-up-i2p-only = در حالت فقط I2P نمی‌توان آن را جست‌وجو کرد.
core-network-relay-list = این رله { $noun } فهرست نکرده است.
core-network-relay-lists = این رله { $noun } فهرست کرده است.
core-network-checked-serves = بررسی شد. { $host } را ارائه می‌کند.
core-network-address-serve-vector-use = این نشانی { $host } را ارائه نمی‌کند. Vector از آن استفاده نمی‌کند.
core-network-connect-check-address = برای بررسی این نشانی به { $network } وصل شوید.
core-network-server-no-yet = این سرور هنوز { $address } ندارد.
core-network-cancelled = لغو شد.
core-wallpaper-image-too-large-mb = تصویر بیش‌ازحد بزرگ است ({ $size } مگابایت). تصویر زمینه حداکثر { $max } مگابایت می‌تواند باشد.
core-wallpaper-wallpapers-must-image-files = تصویر زمینه باید فایل تصویر باشد.
core-wallpaper-svg-too-complex-use = این SVG برای استفاده به‌عنوان تصویر زمینه بیش‌ازحد پیچیده است.
core-wallpaper-no-wallpaper-preview-publish = پیش‌نمایشی از تصویر زمینه برای انتشار نیست. ابتدا یک تصویر انتخاب کنید.
core-wallpaper-upload-failed = آپلود تصویر زمینه ناموفق بود: { $error }
core-wallpaper-send-wallpaper-check-relays = تصویر زمینه ارسال نشد. بررسی کنید رله‌هایی که شما و مخاطبتان مشترک دارید در دسترس باشند، سپس دوباره تلاش کنید. ({ $error })
core-wallpaper-download-failed = دانلود تصویر زمینه ناموفق بود: { $error }
core-wallpaper-remove-wallpaper-check-relays = تصویر زمینه برداشته نشد. بررسی کنید رله‌هایی که شما و مخاطبتان مشترک دارید در دسترس باشند، سپس دوباره تلاش کنید. ({ $error })
core-permission-read-clipboard = خواندن کلیپ‌بورد
core-permission-write-clipboard = نوشتن در کلیپ‌بورد
core-permission-autoplay-media = پخش خودکار رسانه
core-permission-screen-capture = ضبط صفحه
core-permission-midi-devices = دستگاه‌های MIDI
core-permission-keep-screen = روشن نگه داشتن صفحه
core-permission-speaker-selection = انتخاب بلندگو
core-permission-light-sensor = حسگر نور
core-permission-access-microphone-voice-chat = دسترسی به میکروفون برای گپ صوتی یا ضبط
core-permission-access-camera-video-calls = دسترسی به دوربین برای تماس تصویری یا عکس
core-permission-access-device-location = دسترسی به موقعیت دستگاه
core-permission-read-text-from-clipboard = خواندن متن از کلیپ‌بورد
core-permission-copy-text-clipboard = کپی متن در کلیپ‌بورد
core-permission-enter-fullscreen-mode = ورود به حالت تمام‌صفحه
core-permission-automatically-play-audio-video = پخش خودکار صدا و ویدیو
core-permission-capture-screen-window = ضبط صفحه یا پنجرهٔ شما
core-permission-connect-midi-instruments-controllers = اتصال به ابزارها و کنترلرهای MIDI
core-permission-play-video-floating-window = پخش ویدیو در پنجرهٔ شناور
core-permission-prevent-screen-from-sleeping = جلوگیری از خاموش شدن صفحه
core-permission-choose-which-speaker-use = انتخاب بلندگو برای پخش صدا
core-permission-detect-device-acceleration-movement = تشخیص شتاب و حرکت دستگاه
core-permission-detect-device-rotation-orientation = تشخیص چرخش و جهت دستگاه
core-permission-access-compass-magnetic-field = دسترسی به داده‌های قطب‌نما و میدان مغناطیسی
core-permission-detect-ambient-light-levels = تشخیص سطح نور محیط
core-permission-connect-bluetooth-devices = اتصال به دستگاه‌های بلوتوث
core-permission-camera = دوربین
core-permission-location = موقعیت مکانی
core-permission-fullscreen = تمام‌صفحه
core-permission-accelerometer = شتاب‌سنج
core-permission-gyroscope = ژیروسکوپ
core-permission-magnetometer = مغناطیس‌سنج
core-permission-bluetooth = بلوتوث
core-miniapp-listing-keeps-app-id = یک فهرست شناسهٔ برنامهٔ خود را نگه می‌دارد
core-miniapp-only-publisher-edit-listing = فقط ناشر می‌تواند این فهرست را ویرایش کند
core-miniapp-realtime-unavailable = زمان واقعی در دسترس نیست: { $error }
core-miniapp-not-community-channel = کانال انجمن نیست
core-miniapp-invalid-mini-app = مینی‌اپ نامعتبر: { $error }
core-miniapp-invalid-manifest-too-large = مانیفست نامعتبر: بیش‌ازحد بزرگ
core-miniapp-invalid-manifest = مانیفست نامعتبر: { $error }
core-search-prepare-failed = آماده‌سازی پرس‌وجوی جست‌وجو ناموفق بود: { $error }
core-search-query-failed = اجرای پرس‌وجوی جست‌وجو ناموفق بود: { $error }
