### fa: machine-drafted, awaiting review by native speakers.
core-upload-stalled-accepted-nothing-bytes = آپلود گیر کرد: { $server } در { $seconds } ثانیه چیزی نگرفت ({ $sent } از { $total } بایت فرستاده شد)
core-upload-stalled-received-all-bytes = آپلود گیر کرد: { $server } هر { $total } بایت را گرفت ولی در { $seconds } ثانیه جوابی نداد
core-upload-request-failed = درخواست آپلود نرسید: { $error }
core-upload-no-upload-attempts-were = اصلاً آپلودی شروع نشد
core-upload-accepted-upload-but-blob = { $server } آپلود را گرفت ولی فایل از آن پس گرفته نمی‌شود
core-upload-no-media-server-configured = هیچ سرور رسانه‌ای اضافه نکرده‌اید.
core-upload-accept-files = { $host } فایل { $kind } قبول نمی‌کند.
core-upload-refused-files-before = { $host } قبلاً فایل { $size } را رد کرده است.
core-upload-today-upload-allowance-used = سهمیه آپلود امروزتان در { $host } تمام شده ({ $used } از { $limit }). نیمه‌شب به وقت UTC دوباره پر می‌شود.
core-upload-today-s-upload-allowance-on-is = سهمیه آپلود امروزتان در { $host } تمام شده. نیمه‌شب به وقت UTC دوباره پر می‌شود.
core-upload-storage-full-delete-some = فضای شما در { $host } پر است ({ $used } از { $limit }). چند فایل را آنجا پاک کنید یا از سرور دیگری استفاده کنید.
core-upload-storage-full = فضای شما در { $host } پر است.
core-upload-allows-files-up-account = حساب شما در { $host } فقط تا { $limit } فایل می‌پذیرد.
core-upload-accept-file-large = این فایل برای { $host } خیلی بزرگ است.
core-upload-accept-kind-file = { $host } این نوع فایل را قبول نمی‌کند.
core-upload-only-takes-uploads-from = { $host } فقط از حساب‌های Vector که می‌شناسد آپلود قبول می‌کند. { $detail }
core-upload-rate-limiting-try-again = { $host } فعلاً جلوی آپلودهای شما را گرفته؛ { $seconds } ثانیه دیگر امتحان کنید.
core-upload-is-rate-limiting-you-try-again = { $host } فعلاً جلوی آپلودهای شما را گرفته؛ کمی بعد امتحان کنید.
core-upload-out-space = { $host } دیگر جا ندارد.
core-upload-blocked-file = { $host } این فایل را مسدود کرده است.
core-upload-vector-checking-time-relays = Vector دارد ساعت را با رله‌هایتان تطبیق می‌دهد؛ کمی بعد دوباره امتحان کنید.
core-upload-turn-decentralised-clock-settings = «ساعت غیرمتمرکز» را در تنظیمات روشن کنید، یا ساعت این دستگاه را روی تنظیم خودکار بگذارید.
core-upload-rejected-upload-signature-timestamp = { $host } آپلود را به‌خاطر ساعتش رد کرد. شاید ساعت این دستگاه درست نباشد.
core-upload-rejected-upload-authorization = { $host } اجازه آپلود را رد کرد ({ $detail }).
core-upload-hit-internal-error = { $host } خطای داخلی داد.
core-upload-refused-vector-upload-signature = { $host } امضای آپلود Vector را قبول نکرد ({ $detail }).
core-upload-having-trouble-http = { $host } مشکل دارد (HTTP { $status }).
core-upload-request-failed-short = درخواست آپلود نرسید
core-upload-cancelled = آپلود لغو شد
core-upload-stalled = آپلود گیر کرد
core-upload-stopped-accepting-file-mid = { $host } وسط کار، گرفتن فایل را قطع کرد.
core-upload-could-not-reached = { $host } جواب نداد.
core-upload-altered-file-instead-storing = { $host } به‌جای نگه داشتن فایل، آن را تغییر داد.
core-upload-no-media-server-is-configured-add = هیچ سرور رسانه‌ای اضافه نکرده‌اید. از تنظیمات ← شبکه یکی اضافه کنید.
core-upload-no-media-server-accepted = هیچ سرور رسانه‌ای فایل را قبول نکرد:
core-upload-i2p-only-media-servers = حالت «فقط I2P» روشن است، پس سرورهای رسانه‌تان خاموش‌اند.
core-upload-take-uploads-from-account = { $host } از این حساب آپلود قبول نمی‌کند.
core-upload-allows-files-up = { $host } فقط تا { $bytes } فایل می‌پذیرد.
core-upload-invalid-server-url = آدرس سرور درست نیست: { $error }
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
core-media-server-url-cannot-empty = آدرس را خالی نگذارید
core-media-server-url-must-use-https = آدرس باید با https:// یا http:// شروع شود
core-media-server-url-must-include-host = آدرس باید اسم سرور داشته باشد
core-media-server-invalid-url = آدرس درست نیست: { $error }
core-reaction-message-reached-reaction-limit = دیگر نمی‌شود به این پیام واکنش اضافه کرد
core-reaction-used-all-new-reactions = دیگر نمی‌توانید واکنش جدیدی به این پیام بدهید
core-call-calls-not-available = تماس در دسترس نیست
core-call-voice-available-platform-yet = صدا هنوز روی این سیستم کار نمی‌کند
core-call-not-available-platform = روی این سیستم کار نمی‌کند
core-call-not-valid-npub = این npub درست نیست
core-call-leave-voice-channel-first = اول از کانال صوتی بیرون بیایید
core-call-already-call = همین الان در تماس هستید
core-call-no-incoming-call-accept = کسی زنگ نزده که جواب بدهید
core-call-no-call = تماسی در کار نیست
core-call-they-cannot-receive-video = طرف مقابل نمی‌تواند ویدیو بگیرد
core-call-their-vector-cannot-play = Vector طرف مقابل نمی‌تواند ویدیوی شما را پخش کند. نسخه جدیدتر می‌تواند.
core-call-screen-recording-off-vector = ضبط صفحه برای Vector در System Settings خاموش است
core-voice-not-call = در این تماس نیستید
core-voice-unavailable = صدا کار نمی‌کند: { $error }
core-voice-end-call-first = اول تماستان را تمام کنید
core-voice-channel = این یک کانال صوتی نیست
core-voice-channel-key-hasn-arrived = کلید این کانال هنوز نرسیده است
core-voice-connect-channel = نمی‌توانید وارد این کانال شوید
core-voice-share-video-channel = در این کانال نمی‌توانید ویدیو بفرستید
core-voice-not-in-that-call = در آن تماس نیستید
core-voice-moderator-muted-call = یک ناظر میکروفون شما را در این تماس بست
core-voice-moderator-deafened-call = یک ناظر صدای این تماس را برای شما قطع کرد
core-voice-video-ready-call-yet = ویدیوی این تماس هنوز آماده نیست
core-voice-they-share-video-here = اینجا نمی‌تواند ویدیو بفرستد
core-voice-no-such-channel = چنین کانالی وجود ندارد
core-preset-one-message = { $count ->
    [one] { $count } مورد
   *[other] { $count } مورد
} در یک پیام
core-preset-window = { $count ->
    [one] { $count } مورد
   *[other] { $count } مورد
} در این بازه
core-preset-trips = با { $thresholds } فعال می‌شود.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } کلمه
   *[other] { $count } کلمه
} در فهرست. فقط کلمه کامل حساب می‌شود، مگر دورش * بگذارید.
core-preset-link-domains = دامنه‌های لینک
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } دامنه
   *[other] { $count } دامنه
} مسدود است، با زیردامنه‌هایشان.
core-preset-same-message-repeated = تکرار یک پیام
core-preset-one-account-posting-same = یک حساب در { $minutes ->
    [one] { $minutes } دقیقه
   *[other] { $minutes } دقیقه
} یک چیز را پشت سر هم می‌فرستد. بزرگی و کوچکی حروف، علائم و عددها حساب نمی‌شوند، پس عوض کردنشان فایده‌ای ندارد.
core-preset-one-account-posting-the-same-thing = یک حساب یک چیز را پشت سر هم می‌فرستد. بزرگی و کوچکی حروف، علائم و عددها حساب نمی‌شوند، پس عوض کردنشان فایده‌ای ندارد.
core-preset-posting-too-fast = پیام پشت سر هم
core-preset-one-account-messages-counted = تعداد پیام‌های یک حساب در هر { $seconds ->
    [one] { $seconds } ثانیه
   *[other] { $seconds } ثانیه
}، هر چه نوشته باشد.
core-preset-mass-tagging = منشن دسته‌جمعی
core-preset-how-many-distinct-people = در یک پیام چند نفر مختلف منشن شده‌اند. اگر یک نفر چند بار منشن شود، یکی حساب می‌شود.
core-preset-many-accounts-one-line = چند حساب، یک جمله
core-preset-more-separate-accounts-posting = { $count } حساب یا بیشتر که هم‌زمان یک جمله را می‌فرستند. همان چیزی که در هجوم می‌بینید.
core-preset-join-flood = ورود دسته‌جمعی
core-preset-more-joins-within-minutes = { $count } ورود یا بیشتر در { $minutes ->
    [one] { $minutes } دقیقه
   *[other] { $minutes } دقیقه
}.
core-preset-new-account = حساب جدید
core-preset-joined-less-than-hours = کمتر از { $hours ->
    [one] { $hours } ساعت
   *[other] { $hours } ساعت
} پیش آمده است.
core-preset-barely-posted = تقریباً چیزی ننوشته
core-preset-posted-most = حداکثر { $count ->
    [one] { $count } پیام
   *[other] { $count } پیام
} نوشته است.
core-preset-someone-posts-word-from = کسی یکی از کلمه‌های فهرست شما را بنویسد.
core-preset-words-catch = کلمه‌های ممنوع
core-preset-one-per-line-use = هر خط یکی. برای پیدا کردن کلمه داخل کلمه‌های بلندتر، این‌طور بنویسید: *کلمه*.
core-preset-someone-posts-link-domain = کسی به یکی از دامنه‌های فهرست شما لینک بدهد.
core-preset-domains-block = دامنه‌های ممنوع
core-preset-one-per-line-matches = هر خط یکی. زیردامنه‌ها هم حساب می‌شوند.
core-preset-one-account-posting-same-thing-over-over = یک حساب در نیم ساعت یک چیز را پشت سر هم می‌فرستد. بزرگی و کوچکی حروف، علائم و عددها حساب نمی‌شوند، پس عوض کردنشان فایده‌ای ندارد.
core-preset-one-message-naming-crowd = یک پیام که کلی آدم را منشن کرده. آدم‌های مختلف شمرده می‌شوند، پس بیست بار منشن یک نفر، یک نفر حساب می‌شود: آزاردهنده است، ولی هجوم نیست.
core-preset-one-account-posting-faster = یک حساب تندتر از آن پیام می‌دهد که آدم بتواند تایپ کند، هر چه بنویسد. اسپمری را می‌گیرد که هر بار متنش را کمی عوض می‌کند تا فرق داشته باشد.
core-preset-over-how-many-seconds = در چند ثانیه
core-preset-span-counts-within-10 = بازه‌ای که پیام‌ها در آن شمرده می‌شوند. ۱۰ موج‌های کوتاه را می‌گیرد و ۶۰ سیل‌های طولانی را.
core-preset-separate-accounts-posting-same = حساب‌های مختلف که هم‌زمان یک جمله را می‌فرستند. همان چیزی که در هجوم می‌بینید.
core-preset-vector-defaults = قانون‌های خود Vector
core-preset-raid-detection-running-here = تشخیص هجوم، که همین حالا اینجا روشن است. بازش کنید تا همه قانون‌ها را بخوانید، یا نسخه خودتان را ذخیره کنید.
core-preset-swarm-fresh-accounts-posting = یک دسته حساب تازه که یک جمله را می‌فرستند
core-preset-built-anti-raid-policy = سیاست ضدهجوم آماده: هجوم را زود می‌فهمد و با فهرست مظنون‌ها خبرتان می‌کند تا سریع رسیدگی کنید.
core-preset-what-these-rules-do = این قانون‌ها چه کار می‌کنند
core-preset-every-rule-runs-here = همه قانون‌هایی که اینجا اجرا می‌شوند، به ترتیب.
core-preset-how-much-takes-trip = چه چیزی قانون را فعال می‌کند و چقدر می‌شود به نتیجه اطمینان کرد.
core-preset-scam-links = لینک‌های کلاهبرداری
core-preset-blocks-link-shorteners-redirectors = لینک‌های کوتاه‌شده و واسطه‌ای را می‌گیرد که کلاهبردارها پشتشان پنهان می‌شوند.
core-preset-claim-airdrop-bit-ly = ایردراپت رو از bit.ly/… بگیر
core-preset-only-catches-shorteners-bundled = فقط کوتاه‌کننده‌های فهرست آماده و دامنه‌هایی را می‌گیرد که خودتان اضافه کنید.
core-preset-also-block-these-domains = این دامنه‌ها هم مسدود شوند
core-preset-one-per-line-bundled = هر خط یکی. فهرست آماده کوتاه‌کننده‌ها همیشه حساب می‌شود.
core-preset-never-flag-these-domains = با این دامنه‌ها کاری نداشته باش
core-preset-own-links-docs-anything = لینک‌ها و سندهای خودتان، و هر چه به آن اعتماد دارید.
core-preset-no-spam = بدون اسپم
core-preset-same-message-over-over = یک پیام پشت سر هم، از یک حساب یا چند حساب.
core-preset-same-pitch-twelve-times = یک تبلیغ، دوازده بار
core-preset-counts-shapes-not-words = شکل پیام را می‌شمارد، نه کلمه‌ها را: عوض کردن حروف، علائم یا عددها به درد اسپمر نمی‌خورد.
core-preset-word-filter = فیلتر کلمات
core-preset-any-list-words-choose = هر فهرستی از کلمه‌ها که بخواهید، با استثنا برای هر کانال.
core-preset-spoilers-slurs-scam-phrase = اسپویل، توهین، یا یک جمله کلاهبرداری
core-preset-whole-words-default-filtering = در حالت عادی فقط کلمه کامل حساب می‌شود، پس فیلتر کردن «art» کاری به «start» ندارد.
core-preset-allowed-these-channels = آزاد در این کانال‌ها
core-preset-filter-ignores-these-channels = فیلتر کلاً کاری به این کانال‌ها ندارد.
core-preset-mass-tagging-name = منشن دسته‌جمعی
core-preset-one-message-names-crowd = یک پیام که به‌جای یک نفر، کلی آدم را منشن می‌کند.
core-preset-post-tagging-twelve-people = پیامی که یکجا دوازده نفر را منشن کرده
core-preset-counts-distinct-people-per = در هر پیام آدم‌های مختلف را می‌شمارد: بیست بار منشن یک نفر، یک نفر حساب می‌شود.
core-preset-announcement-channels-where-tagging = کانال‌های اطلاعیه که منشن همه در آن‌ها عادی است.
core-preset-rate-limit = محدودیت سرعت
core-preset-too-many-messages-too = پیام‌های زیاد و تند از یک حساب، هر چه بنویسد.
core-preset-twelve-messages-ten-seconds = دوازده پیام در ده ثانیه
core-preset-counts-messages-not-content = تعداد پیام‌ها را می‌شمارد، نه متنشان را: در یک کانال شلوغ ممکن است آدم تندنویس را هم بگیرد، پس قبل از روشن کردن پیش‌نمایش را ببینید.
core-preset-start-from-scratch = شروع از صفر
core-preset-empty-policy-name-add = یک سیاست خالی. اسم بگذارید، قانون‌های خودتان را اضافه کنید و قبل از اجرا پیش‌نمایش را ببینید.
core-preset-whatever-community-actually-needs = هر چه این انجمن واقعاً لازم دارد
core-preset-policy-no-rules-catches = سیاست بدون قانون چیزی را نمی‌گیرد؛ پیش‌نمایش هم همین را می‌گوید.
core-preset-policy-name = نام سیاست
core-preset-what-will-see-list = اسمی که در فهرست می‌بینید.
core-preset-add-many-like-any = هر چند تا خواستید اضافه کنید. هر کدام به‌تنهایی کافی است.
core-preset-these-channels-ignored-entirely = کلاً کاری به این کانال‌ها ندارد.
core-preset-new-policy = سیاست جدید
core-preset-words = کلمه‌ها
core-preset-patterns = الگوها
core-preset-rules = قانون‌ها
core-preset-expressions = { $count ->
    [one] { $count } الگو
   *[other] { $count } الگو
} روی هر پیام امتحان می‌شود.
core-preset-hits = { $count ->
    [one] { $count } مورد
   *[other] { $count } مورد
}
core-preset-then = { $first }، بعد { $next }
core-policy-posted-same-message-other = { $count } عضو دیگر هم همین پیام را فرستاده‌اند: «{ $quoted }»
core-policy-joined-burst = در یک موج { $count } نفره آمده
core-policy-barely-posted = تقریباً چیزی ننوشته
core-policy-repeated-one-message-times = یک پیام را { $count ->
    [one] یک بار
   *[other] { $count } بار
} تکرار کرد
core-policy-posted-flagged-link = { $count ->
    [one] { $count } لینک مشکوک
   *[other] { $count } لینک مشکوک
} فرستاد
core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } لینک مشکوک
   *[other] { $count } لینک مشکوک
} فرستاد: { $domains }
core-policy-used-time = از { $name } استفاده کرد { $count ->
    [one] (یک بار)
   *[other] ({ $count } بار)
}
core-policy-matched-rule = به قانون { $rule } خورد
core-policy-long-standing-member = عضو قدیمی
core-policy-sent-messages = در { $seconds } ثانیه { $count ->
    [one] { $count } پیام
   *[other] { $count } پیام
} فرستاد
core-raid-community-owner = مالک انجمن
core-raid-holds-role = نقش دارد
core-raid-posted-same-message-other = { $count } عضو دیگر هم همین پیام را فرستاده‌اند
core-raid-joined-last-24h = در ۲۴ ساعت گذشته آمده
core-raid-never-posted = تا حالا چیزی ننوشته
core-raid-only-message = فقط { $count ->
    [one] { $count } پیام
   *[other] { $count } پیام
}
core-raid-repeats-one-message = یک پیام را تکرار می‌کند
core-raid-long-standing-active-member = عضو قدیمی و فعال
core-raid-varied-conversation-history = پیام‌های متنوع دارد
core-community-svg-supported-community-icons = SVG برای آیکون یا بنر انجمن قبول نمی‌شود
core-community-relay-stopped-answering = رله دیگر پاسخ نمی‌دهد
core-community-still-connecting-wait-moment = { $network } هنوز دارد وصل می‌شود. کمی صبر کنید و دوباره امتحان کنید.
core-community-none-community-relays-reachable = هیچ‌کدام از رله‌های این انجمن از { $network } در دسترس نیست.
core-community-no-relay-accepted-event = هیچ رله‌ای این را قبول نکرد
core-community-no-relay-accepted-the-event-within = هیچ رله‌ای در { $seconds } ثانیه این را قبول نکرد
core-community-only-community-staff-hold = کلید نوشتن این انجمن فقط دست تیم مدیریت است؛ از یک ادمین بخواهید نقش شما را دوباره بفرستد
core-community-already-invite-link-labeled = یک لینک دعوت با اسم «{ $label }» دارید. اسم دیگری انتخاب کنید.
core-community-needs-permission = برای این کار دسترسی «{ $permission }» لازم است: { $action }
core-community-category-needs-name = دسته باید اسم داشته باشد
core-community-holds-most-categories = هر انجمن حداکثر { $max } دسته دارد
core-community-no-room-another-category = جا برای دسته دیگری نیست
core-community-no-room-between-those = بین آن دسته‌ها جایی نیست
core-community-no-room-between-those-channels = بین آن کانال‌ها جایی نیست
core-community-category-sets-own-permissions = این دسته دسترسی‌های خودش را دارد، پس برای کانال‌های داخلش باید «مدیریت نقش‌ها» را داشته باشید
core-community-duplicate-private-channel-read = از کانال خصوصی‌ای که نمی‌توانید بخوانید، نمی‌شود کپی ساخت
core-community-channel-permissions-set-above = دسترسی‌های این کانال بالاتر از نقش شما تنظیم شده، پس فقط کسی بالاتر از شما می‌تواند از آن کپی بسازد
core-community-channel-made-but-not = کانال ساخته شد، ولی همه چیز رویش کپی نشد: { $error }
core-community-no-room-order-these = جایی برای چیدن این‌ها نیست
core-community-making-channel-private-needs = برای خصوصی کردن کانال، انجمن باید روی نقش‌های جدید باشد
core-community-only-edit-private-channel = فقط کانال خصوصی‌ای را می‌توانید ویرایش کنید که خودتان می‌خوانید
core-community-turn-view-channel-back = پیش از عمومی کردن این کانال، «دیدن کانال» را دوباره برای همه روشن کنید
core-community-channel-public-every-member = کانال عمومی است: همه اعضا می‌خوانندش
core-community-channel-is-public-every-member-already = کانال عمومی است: همه اعضا می‌خوانندش
core-community-not-authorized-manage-channel = اجازه تغییر دسترسی این کانال را ندارید
core-community-channel-no-permission-less = این کانال نقشی ندارد که فقط اجازه دیدنش را بدهد
core-community-channel-public-there-no = کانال عمومی است: دسترسی‌ای برای گرفتن نیست
core-community-owner-supreme-cannot-removed = مالک را نمی‌شود اخراج کرد
core-community-channel-access-role-not = نقش دسترسی این کانال هنوز نرسیده. کمی بعد دوباره امتحان کنید
core-community-we-hold-no-key = کلید این کانال را نداریم، پس نمی‌شود عوضش کرد
core-community-roster-read-whole-no = فهرست اعضا کامل خوانده نشد، پس هنوز کلید هیچ کانالی عوض نشده
core-community-the-roster-couldn-t-be-read = فهرست اعضا کامل خوانده نشد، پس هنوز کلید هیچ کانالی عوض نشده؛ دفعه بعد دوباره امتحان می‌شود
core-community-too-many-invite-links = لینک‌های دعوتتان برای همگام‌سازی زیادی زیادند: چند تا را باطل کنید یا بگذارید تاریخشان بگذرد
core-community-private-channel-key-not = کلید این کانال خصوصی هنوز نرسیده است
core-community-copy-invite-list-read = یکی از نسخه‌های فهرست دعوت‌هایتان خوانده نشد، برای همین رویش نوشته نمی‌شود: { $error }
core-community-channel-pins-sealed-under = سنجاق‌های این کانال با کلیدی بسته شده‌اند که شما ندارید؛ اگر چیزی سنجاق کنید، آن‌ها پاک می‌شوند
core-community-channel-already-holds-pins = این کانال { $max } سنجاق دارد؛ اول یکی را بردارید
core-dm-already-holds-pins = این چت { $max } پیام سنجاق‌شده دارد. اول یکی را بردارید.
core-community-message-not-found-device = پیام در این دستگاه پیدا نشد
core-community-message-wrap-no-longer = رله‌های این انجمن دیگر این پیام را ندارند
core-community-message-from-key-epoch = آن پیام با کلیدی قدیمی است که این دستگاه دیگر ندارد
core-community-message-seal-form-cannot = این نوع پیام را نمی‌شود سنجاق کرد
core-community-message-proof-did-not = درستی این پیام تأیید نشد
core-community-message-from-root-epoch = آن پیام با کلیدی قدیمی است که این دستگاه دیگر ندارد
core-community-no-invite-list-found = فهرست دعوتی پیدا نشد
core-community-control-plane-read-whole = تنظیمات انجمن کامل خوانده نشد
core-community-invite-expired = تاریخ این دعوت گذشته است
core-community-invite-link-been-revoked = این لینک دعوت باطل شده است
core-community-invite-bundle-not-found = این دعوت روی رله‌ها پیدا نشد
core-community-timed-out-here-until = اینجا تا { $time } تایم‌اوت دارید
core-community-not-authorized-kick-member = اجازه اخراج این عضو را ندارید
core-community-only-time-out-members = با دسترسی «تایم‌اوت دادن به اعضا» فقط به اعضای پایین‌تر از خودتان می‌توانید تایم‌اوت بدهید
core-community-nickname-hold-line-breaks = نام مستعار نمی‌تواند چند خطی باشد یا کاراکتر نامرئی داشته باشد
core-community-nickname-most-characters = نام مستعار حداکثر { $max } کاراکتر است
core-community-change-nickname-here = اینجا نمی‌توانید نام مستعارتان را عوض کنید
core-community-only-change-nicknames-members = با دسترسی «مدیریت نام‌های مستعار» فقط نام اعضای پایین‌تر از خودتان را می‌توانید عوض کنید
core-community-do-not-outrank-member = شما بالاتر از این عضو نیستید
core-community-rescuing-stranded-members-requires = برای برگرداندن اعضای جامانده باید بتوانید کلیدها را عوض کنید (مالک یا «بن کردن اعضا»)
core-community-rescue-requires-split-community = این انجمن برای برگرداندن اعضا آماده نیست (کلید کنترل را ندارید)
core-community-dissolved-accepts-no-new = این انجمن منحل شده و دیگر نمی‌شود در آن نظارت کرد
core-community-hide-message-channel = نمی‌توانید آن پیام را در این کانال پنهان کنید
core-community-hide-system-channel = در این کانال نمی‌توانید پیام‌های سیستم را پنهان کنید
core-community-only-owner-dissolve-community = فقط مالک می‌تواند انجمن را منحل کند
core-community-been-dissolved-cannot-founded = این انجمن منحل شده و نمی‌شود دوباره راهش انداخت
core-community-founding-requires-ban-permission = برای این کار باید «بن کردن اعضا» را داشته باشید و از همه اعضای اخراجی بالاتر باشید
core-community-control-plane-too-deep = تاریخچه انجمن آن‌قدر بلند است که الان کامل خوانده نمی‌شود؛ کار متوقف شد تا کسی جا نماند.
core-community-do-member = نمی‌توانید این کار را با این عضو انجام دهید
core-community-move-them-voice-channel = او را به یک کانال صوتی ببرید
core-community-banned-from-community = شما در این انجمن بن هستید
core-community-fragment-would-not-open = یک تکه باز نشد و شاید تازه‌ترین نسخه باشد، برای همین چیزی نوشته نشد
core-community-no-relay-we-write = هیچ‌کدام از رله‌هایی که رویشان می‌نویسیم جواب نداد
core-community-hold-fragments-refusing-rewrite = فقط { $count } تکه از { $total } رسیده، برای همین فهرستی که کامل نخوانده‌ایم بازنویسی نمی‌شود
core-community-tombstone-published-but-relays = خبر بسته شدن فرستاده شد ولی روی رله‌ها نیست
core-community-admin-rights-synced-device = دسترسی ادمین شما هنوز به این دستگاه نرسیده. انجمن را دوباره باز کنید و باز امتحان کنید
core-community-founded-mid-action-epoch = وسط کار، کلیدهای انجمن عوض شد (دوره { $old } ← { $new })؛ دوباره امتحان کنید
core-community-hold-community-staff-write = کلید نوشتن تیم مدیریت را ندارید، پس هنوز نمی‌توانید کسی را به تیم بیاورید
core-community-held-staff-write-key = کلید نوشتن تیم مدیریت خراب است؛ اول دوباره همگام کنید
core-community-only-community-owner-grant = فقط مالک انجمن می‌تواند @admin بدهد
core-community-only-community-owner-revoke = فقط مالک انجمن می‌تواند @admin را بگیرد
core-community-managing-roles-needs-manage = برای این کار «مدیریت نقش‌ها» لازم است
core-community-role-current-state-could = وضعیت این نقش نرسید؛ کمی بعد دوباره امتحان کنید
core-community-holds-most-roles = هر انجمن حداکثر { $max } نقش دارد
core-community-there-no-room-beneath = زیر نقش شما جا برای نقش جدید نیست؛ اول ترتیب نقش‌ها را عوض کنید
core-community-give-role-permissions-hold = نمی‌توانید دسترسی‌ای بدهید که خودتان ندارید
core-community-only-edit-roles-beneath = فقط نقش‌های پایین‌تر از خودتان را می‌توانید ویرایش کنید
core-community-role-channel-changed-once = کانال یک نقش بعد از ساختنش عوض نمی‌شود
core-community-move-permissions-hold = نمی‌توانید «{ $role }» را جابه‌جا کنید: دسترسی‌هایی دارد که شما ندارید
core-community-still-uses-legacy-roster = این انجمن هنوز نقش‌های قدیمی را دارد
core-community-roles-read-try-again = نقش‌های انجمن خوانده نشد؛ دوباره امتحان کنید
core-community-no-room-left-bottom = پایین جا نمانده؛ اول ترتیب نقش‌ها را عوض کنید
core-community-only-move-roles-beneath = فقط نقش‌های پایین‌تر از خودتان را، به جایی پایین‌تر از خودتان می‌توانید ببرید
core-community-no-room-between-those-roles-move = بین آن نقش‌ها جا نیست؛ اول یکی از نقش‌های کناری را جابه‌جا کنید
core-community-moving-there-would-take = اگر «{ $role }» آنجا برود، از اعضایی گرفته می‌شود که شما نمی‌توانید پس بدهید
core-community-only-delete-roles-beneath = فقط نقش‌های پایین‌تر از خودتان را می‌توانید حذف کنید
core-community-give-everyone-permissions-hold = نمی‌توانید به همه دسترسی‌ای بدهید که خودتان ندارید
core-community-only-channel-permissions-set = برای هر کانال فقط دسترسی‌های کانال را می‌شود تعیین کرد
core-community-no-such-channel-category = چنین کانال یا دسته‌ای نیست
core-community-owner-holds-every-permission = مالک همه‌جا همه دسترسی‌ها را دارد
core-community-only-set-permissions-hold = فقط دسترسی‌هایی را که خودتان دارید، برای نقش‌ها و اعضای پایین‌تر از خودتان می‌توانید تعیین کنید
core-community-syncing-swaps-permissions-set = همگام کردن دسترسی‌هایی را عوض می‌کند که دست شما نیست؛ از کسی بخواهید که می‌تواند
core-community-change-who-see-private = نمی‌توانید تعیین کنید چه کسی این کانال خصوصی را ببیند: خودتان به آن دسترسی ندارید.
core-community-device-hold-channel-key = این دستگاه کلید آن کانال را ندارد
core-community-active-signer-account = برنامه امضا روی حساب دیگری است
core-community-roster-read-whole-no-key-delivered = فهرست اعضا کامل خوانده نشد؛ کلیدی فرستاده نشد
core-community-only-owner-moves-community = فقط مالک می‌تواند انجمن را به نقش‌های جدید ببرد
core-community-already-uses-new-roles = این انجمن همین حالا نقش‌های جدید را دارد
core-community-moves-new-roles-most = فقط انجمنی با حداکثر { $max } کانال می‌تواند به نقش‌های جدید برود
core-community-too-many-roles-carry = تعداد نقش‌ها برای انتقال زیاد است
core-community-the-control-plane-couldn-t-be = تنظیمات انجمن کامل خوانده نشد؛ چیزی عوض نشد
core-community-member-holds-permissions-their = این عضو دسترسی‌هایی دارد که شما ندارید، پس نمی‌توانید کارهایش را حفظ کنید؛ از کسی بخواهید که دارد
core-community-member-decided-more-than = کارهای این عضو بیشتر از آن است که یکجا نگه داشته شود؛ چیزی عوض نشد
core-community-member-earlier-record-being = سابقه قبلی این عضو نرسید؛ چیزی عوض نشد، کمی بعد دوباره امتحان کنید
core-community-only-owner-sets-owner = نقش‌های مالک را فقط خودش تعیین می‌کند
core-community-owner-holds-roles-only = مالک فقط در نقش‌های جدید می‌تواند نقش داشته باشد
core-community-only-change-roles-members = فقط نقش‌های اعضای پایین‌تر از خودتان را می‌توانید عوض کنید
core-community-grant-beneath-own-role = نمی‌توانید «{ $role }» را بدهید: پایین‌تر از نقش شما نیست
core-community-remove-beneath-own-role = نمی‌توانید «{ $role }» را بگیرید: پایین‌تر از نقش شما نیست
core-community-member-holds-most-roles = هر عضو حداکثر { $max } نقش دارد
core-community-give-opens-access-someone = نمی‌توانید { $what } را بدهید: { $channels } را باز می‌کند که خودتان به آن دسترسی ندارید. کسی که دسترسی دارد باید بدهد، یا اول خودتان دسترسی بگیرید.
core-community-member-current-grant-could = نقش‌های فعلی این عضو نرسید؛ کمی بعد دوباره امتحان کنید
core-community-editing-banlist-needs-ban = برای تغییر فهرست بن، «بن کردن اعضا» لازم است
core-community-you-do-not-outrank-a-member = شما بالاتر از عضوی که می‌خواهید بن کنید نیستید
core-community-private-channel-details-sealed = جزئیات این کانال خصوصی با کلیدی بسته شده که این دستگاه ندارد
core-community-history-read-full-try = تاریخچه این انجمن کامل خوانده نشد؛ کمی بعد دوباره امتحان کنید
core-move-relay-address = { $address } آدرس رله نیست
core-move-community-needs-least-one = انجمن حداقل یک رله لازم دارد
core-move-community-lists-most-relays = هر انجمن حداکثر { $max } رله دارد
core-move-answer = { $relay } جواب نداد
core-move-account-changed-during-move = وسط جابه‌جایی، حساب عوض شد
core-move-accept-which-concord-community = { $relay } چیزی را که انجمن Concord لازم دارد قبول نمی‌کند ({ $what })، پس چیزی عوض نشد. جوابش: { $error }
core-move-rate-limiting-check-relay = این رله جلوی بررسی را می‌گرفت. رله‌ای که زیر فشار پیام‌ها را رها کند، وقتی انجمن شلوغ شود پیام‌هایش را از دست می‌دهد.
core-move-said-saved-test-but = { $relay } گفت یک { $what } آزمایشی را ذخیره کرده، ولی پسش نمی‌دهد. پس چیزی عوض نشد.{ $load }
core-move-only-reached-over-device = { $relay } فقط با { $kind } در دسترس است و این دستگاه الان از { $kind } استفاده نمی‌کند. پس بررسی نشد و چیزی عوض نشد.
core-move-checking = در حال بررسی { $relay }
core-move-checking-relays = در حال بررسی { $count ->
    [one] { $count } رله
   *[other] { $count } رله
}
core-move-copying-message-history-far = در حال کپی پیام‌های قبلی (تا الان { $count })
core-move-refused-some-message-history = { $relay } بخشی از پیام‌های قبلی را قبول نکرد ({ $error })
core-move-catching-up-anything-posted = در حال گرفتن پیام‌هایی که در این فاصله آمده
core-move-channel-histories-read-whole = { $count ->
    [one] پیام‌های { $count } کانال
   *[other] پیام‌های { $count } کانال
} کامل از رله‌های قدیمی خوانده نشد، پس شاید بعضی پیام‌های قدیمی روی رله‌های جدید نباشند
core-move-reading-community-from-relays = در حال خواندن انجمن از رله‌هایش
core-move-none-relays-could-read = هیچ‌کدام از رله‌هایش خوانده نشد
core-move-read-end = { $relay } تا آخر خوانده نشد
core-move-read-whole = کامل خوانده نشد
core-move-community-rules-read-full = قانون‌های این انجمن کامل خوانده نشد ({ $error })، پس چیزی عوض نشد.
core-move-parts-community-history-read = { $count ->
    [one] { $count } بخش
   *[other] { $count } بخش
} از تاریخچه انجمن کامل از رله‌های قدیمی خوانده نشد
core-move-copying-community-structure = در حال کپی ساختار انجمن
core-move-accept-all-community-events = { $relay } همه داده‌های انجمن را قبول نکرد، پس چیزی عوض نشد. جوابش: { $error }
core-move-confirming-holds = مطمئن می‌شویم که { $relay } همه را دارد
core-move-accepted-community-events-but = { $relay } داده‌های انجمن را گرفت ولی همه را پس نمی‌دهد، پس چیزی عوض نشد.
core-move-announcing-move = در حال خبر دادن به اعضا
core-move-community-no-longer-held = این انجمن دیگر اینجا نیست
core-move-community-relays-changed-while = وسط این جابه‌جایی رله‌های انجمن عوض شد، برای همین به کسی خبر داده نشد؛ دوباره امتحان کنید
core-move-none-current-relays-took = هیچ‌کدام از رله‌های فعلی خبر جابه‌جایی را قبول نکرد. اعضا باخبر نمی‌شدند، پس چیزی عوض نشد ({ $error })
core-move-take-announcement = { $relay } خبر جابه‌جایی را قبول نکرد ({ $error })
core-move-updating-community-list = در حال به‌روز کردن فهرست انجمن‌هایتان
core-channel-join-calls-channel = نمی‌توانید وارد تماس‌های این کانال شوید
core-channel-only-channel-writers-post = فقط کسانی که اجازه نوشتن دارند می‌توانند اینجا بنویسند
core-crypto-account-changed-before-write = قبل از ذخیره، حساب عوض شد؛ کلیدش دیگر باز نیست
core-crypto-decryption-failed-wrong-key = رمزگشایی نشد (کلید اشتباه یا داده خراب)
core-crypto-account-key-derivation-from = این حساب مال نسخه جدیدتری از Vector است؛ برای باز کردنش Vector را به‌روز کنید
core-crypto-account-key-derivation-record = اطلاعات قفل این حساب خراب شده است
core-crypto-account-encryption-changed-while = وسط باز شدن، رمزگذاری این حساب عوض شد؛ PIN را دوباره بزنید
core-crypto-incorrect-password = رمز عبور اشتباه است
core-crypto-encryption-failed = رمزگذاری نشد: { $error }
core-crypto-file-too-large-encrypt = این فایل برای رمزگذاری زیادی بزرگ است (بیشتر از ۶۴ گیگابایت)
core-crypto-refusing-download-name-outside = این اسم فایل به بیرون از پوشه دانلود می‌رود، برای همین قبول نشد
core-crypto-file-changed-while-being = فایل وسط فرستادن عوض شد. دوباره پیوستش کنید.
core-delete-account-changed-before-deletion = قبل از امضای حذف، حساب عوض شد
core-emoji-pack-not-found-any = این پک روی هیچ رله‌ای پیدا نشد
core-emoji-equip-most-packs-remove = بیشتر از { $max } پک نمی‌شود داشت. برای اضافه کردن یکی، یکی را بردارید.
core-emoji-pack-hold-most-emojis = هر پک حداکثر { $max } ایموجی دارد.
core-emoji-cannot-delete-pack-own = پکی را که مال شما نیست نمی‌توانید حذف کنید
core-emoji-account-swapped-during-reorder = وسط چیدن، حساب عوض شد؛ لغو شد
core-send-too-large-send-once = برای فرستادن زیادی بزرگ است: بعد از رمزگذاری { $size } می‌شود و رله‌ها حداکثر ۶۴ کیلوبایت قبول می‌کنند
core-send-read-file = فایل خوانده نشد: { $error }
core-send-upload-failed = آپلود نشد:
core-send-upload-failed-error = آپلود نشد: { $error }
core-send-no-relay-accepted-message = هیچ رله‌ای پیام را قبول نکرد.
core-send-failed-send-dm-after = پیام بعد از { $max } بار تلاش فرستاده نشد (هیچ رله‌ای قبولش نکرد)
core-send-invalid-npub = npub درست نیست: { $error }
core-i2p-service-port-i2p-sam = برنامه روی پورت { $port } پل SAM مربوط به I2P نیست.
core-i2p-sam-port = SAM { $version } روی پورت { $port }
core-i2p-not-answering = جواب نمی‌دهد
core-i2p-building = در حال ساخت… { $seconds } ثانیه
core-i2p-off-i2p-only = خاموش (فقط I2P)
core-i2p-no-outproxy-answering = هیچ outproxy جواب نمی‌دهد
core-i2p-through = از طریق { $name }
core-i2p-not-used-yet = هنوز استفاده نشده
core-i2p-reach-i2p-router-127 = روتر I2P شما روی 127.0.0.1:{ $port } جواب نمی‌دهد.
core-i2p-router-open-session = روتر شما نتوانست نشست باز کند: { $error }
core-i2p-lost-i2p-session-reconnecting = نشست I2P قطع شد. در حال وصل شدن دوباره.
core-i2p-refused-port = پورت { $port } را قبول نکرد ({ $code })
core-i2p-busy = مشغول ({ $code })
core-i2p-router-closed-session = روتر نشست را بست
core-i2p-router-closed-connection = روتر اتصال را بست
core-i2p-no-router-answered-port = روی پورت { $port } مسیریابی جواب نداد
core-i2p-found-router-sam = یک روتر پیدا شد. SAM { $version }.
core-i2p-no-router-answered-on-this-port = روی این پورت مسیریابی جواب نداد.
core-i2p-port-sam-bridge = این پورت پل SAM نیست.
core-i2p-router-asks-sam-username = روتر شما نام کاربری و رمز SAM می‌خواهد.
core-i2p-router-turned-down-sam = روتر شما نام کاربری یا رمز SAM را قبول نکرد.
core-i2p-router-sam-too-old = SAM روتر شما قدیمی است. Vector نسخه 3.2 به بالا لازم دارد.
core-i2p-router-speaks-sam-vector = SAM روتر شما { $version } است. Vector نسخه 3.2 به بالا لازم دارد.
core-i2p-looking = در حال جستجو…
core-i2p-tunnels = تونل‌ها
core-i2p-ready = آماده
core-i2p-waiting = منتظر…
core-image-svg-images-supported-use = SVG قبول نمی‌شود؛ PNG، JPEG، GIF یا WebP بفرستید
core-image-not-image-vector-read = Vector این تصویر را نمی‌خواند (PNG، JPEG، GIF یا WebP)
core-image-read-strip-metadata = این { $format } خوانده نشد تا اطلاعات پنهانش پاک شود
core-image-x-too-many-pixels = این تصویر { $width }x{ $height } است و پیکسل‌هایش برای پردازش زیاد است
core-image-brought-under-kb = این تصویر را نمی‌شود به زیر { $size } کیلوبایت رساند
core-image-gif-declares-x-canvas = اندازه این GIF ‏{ $width }x{ $height } است؛ حداکثر 4096x4096 قبول می‌شود
core-inbox-i2p-only-their-inbox = حالت «فقط I2P» روشن است، پس رله‌های دریافت این شخص خاموش‌اند.
core-inbox-their-inbox-relays-only = رله‌های دریافت این شخص فقط با { $network } در دسترس‌اند.
core-inbox-none-their-inbox-relays = هیچ‌کدام از رله‌های دریافت این شخص روی این شبکه در دسترس نیست.
core-inbox-i2p-only-vector-find = حالت «فقط I2P» روشن است، برای همین Vector رله‌های دریافت این شخص را پیدا نمی‌کند.
core-inbox-vector-find-their-inbox = Vector روی این شبکه رله‌های دریافت این شخص را پیدا نمی‌کند.
core-app-dms-no-per-message = برای تک‌تک پیام‌های خصوصی نمی‌شود زمان حذف گذاشت
core-app-only-own-author-withdraw = واکنش را فقط کسی که گذاشته می‌تواند بردارد
core-app-empty-image-file = فایل تصویر خالی است
core-app-no-blossom-servers-configured = هیچ سرور Blossom اضافه نکرده‌اید
core-app-not-vector-invite-link = این لینک دعوت Vector نیست
core-app-community-been-dissolved-invite = این انجمن منحل شده و دعوتش برداشته شد
core-app-npub-hex-pubkey = { $bot } نه npub است و نه کلید عمومی hex
core-app-empty-file = فایل خالی است
core-app-community-been-dissolved = این انجمن منحل شده است
core-app-reacted-message-not-found = پیامی که به آن واکنش داده‌اند پیدا نشد
core-app-message-not-found-already = پیام پیدا نشد (شاید حذف شده باشد)
core-app-no-such-channel-community = چنین کانالی در این انجمن نیست
core-app-private-channel-no-key = کلید این کانال خصوصی هنوز نرسیده (در راه است)
core-app-moderation-tools-require-concord = ابزارهای نظارت فقط در انجمن‌های Concord v2 کار می‌کنند
core-app-policies-require-concord-v2 = سیاست‌ها فقط در انجمن‌های Concord v2 کار می‌کنند
core-app-policy-exceeds-maximum-document = این سیاست از حداکثر اندازه بزرگ‌تر است
core-app-none-relays-answered = هیچ‌کدام از رله‌های شما جواب نداد
core-app-founding-requires-concord-v2 = تعویض کلیدها فقط در انجمن‌های Concord v2 کار می‌کند
core-app-kicking-requires-concord-v2 = اخراج فقط در انجمن‌های Concord v2 کار می‌کند
core-app-pins-only-available-concord = سنجاق فقط در انجمن‌های Concord v2 هست
core-app-message-not-pinned = آن پیام سنجاق نیست
core-app-pin-carries-no-attachment = این سنجاق پیوستی ندارد
core-app-roles-need-concord-v2 = نقش‌ها فقط در انجمن‌های Concord v2 هستند
core-app-new-roles-channel-access = با نقش‌های جدید، دسترسی کانال در خود کانال تعیین می‌شود
core-app-needs-concord-v2-community = این فقط در انجمن‌های Concord v2 کار می‌کند
core-app-rescuing-requires-concord-v2 = برگرداندن اعضا فقط در انجمن‌های Concord v2 کار می‌کند
core-app-community-image-url-refused = آدرس تصویر انجمن قبول نشد: { $error }
core-app-community-image-too-large = تصویر انجمن بیش‌ازحد بزرگ است
core-app-community-image-failed-integrity = تصویر انجمن سالم نرسیده است
core-app-relay-address = { $relay } آدرس رله نیست
core-app-voice-relay-https-address = { $relay }: رله صوتی یک آدرس https:// است
core-app-most-voice-relays = حداکثر { $max } رله صوتی
core-app-join-leave-messages-go = پیام‌های ورود و خروج به یک کانال متنی می‌روند
core-app-new-members-start-public = اعضای جدید از یک کانال متنی یا فروم عمومی شروع می‌کنند
core-app-send-uncompressed-share = { $error }؛ بدون فشرده‌سازی بفرستید تا همان‌طور که هست برود
core-app-invalid-nsec = nsec درست نیست: { $error }
core-media-file-changed-while-being = فایل وسط جابه‌جایی عوض شد
core-media-keep-file = فایل نگه داشته نشد: { $error }
core-net-only-http-urls-allowed = فقط آدرس‌های HTTP(S) قبول می‌شوند
core-net-private-internal-ip-addresses = آدرس IP خصوصی یا داخلی قبول نمی‌شود
core-net-local-hostnames-not-allowed = اسم سرورهای محلی قبول نمی‌شود
core-net-vector-open-local-proxy = Vector نتوانست پروکسی محلی خود را باز کند.
core-net-network-changed = شبکه عوض شد.
core-embed-not-post-article-video = این به پست، مقاله یا ویدیویی اشاره نمی‌کند
core-embed-not-found-any-relay = روی هیچ رله‌ای پیدا نشد
core-embed-repost-say-what-reposted = معلوم نیست این بازنشر مال کدام پست است
core-embed-reposted-post-wasn-found = پست بازنشرشده پیدا نشد
core-embed-unsupported-nostr-event-kind = Vector این نوع محتوای Nostr را نشان نمی‌دهد (نوع { $kind })
core-notify-sent-message = پیامی فرستاد
core-notify-sent-you-a-message = به شما پیام داد
core-notify-new-message = پیام جدید
core-notify-received-message = یک پیام دارید
core-pins-pin-up-chats-unpin = بیشتر از { $max } چت نمی‌شود سنجاق کرد؛ اول یکی را بردارید
core-pins-chat-not-pinned = آن چت سنجاق نیست
core-profile-relays-one-vector-read = Vector پروفایل شما روی رله‌ها را نتوانست بخواند، برای همین دست نخورده ماند
core-profile-find-profile-relays = پروفایل شما روی رله‌هایتان پیدا نشد
core-profile-read-profile-from-relays = پروفایل شما از رله‌هایتان خوانده نشد
core-rail-arranged-newer-version-vector = این نوار را نسخه جدیدتری از Vector چیده است
core-rail-holds-most-folders = هر نوار حداکثر { $max } پوشه دارد
core-rail-no-such-folder = چنین پوشه‌ای نیست
core-rail-no-such-row = چنین ردیفی نیست
core-rail-no-such-community = چنین انجمنی نیست
core-download-file-exceeds-maximum-download = این فایل از حداکثر اندازه دانلود بزرگ‌تر است
core-download-cancelled = دانلود لغو شد
core-download-failed-prepare-download = دانلود آماده نشد
core-download-failed-save-download = فایل دانلودشده ذخیره نشد
core-expiry-message-already-expired = زمان آن پیام تمام شده است
core-signer-network-changed-try-again = شبکه عوض شد. دوباره امتحان کنید.
core-signer-connected-yet = برنامه امضای شما هنوز وصل نشده.
core-signer-invalid-bunker-url = آدرس bunker درست نیست: { $error }
core-start-pinned = آن را نمی‌شود سنجاق کرد
core-start-pins-were-arranged-newer = سنجاق‌هایتان را نسخه جدیدتری از Vector چیده؛ برای تغییرشان Vector را به‌روز کنید
core-start-holds-up-pins = منوی شروع حداکثر { $max } سنجاق دارد
core-sync-archive-full-chats = بایگانی پر است ({ $max } چت)
core-sync-still-syncing-settings-try = تنظیماتتان هنوز دارد همگام می‌شود، کمی بعد دوباره امتحان کنید
core-sync-list-full-would-no = این فهرست پر است و دیگر جا ندارد
core-tor-exit-timed-out-reaching = خروجی Tor نتوانست به‌موقع به این سرور برسد.
core-tor-timed-out-building-path = ساختن مسیر Tor بیش از حد طول کشید. دوباره امتحان کنید.
core-tor-server-refused-connection-from = این سرور اتصال از Tor را قبول نکرد.
core-tor-no-tor-exit-allows = هیچ خروجی Tor این پورت را قبول نمی‌کند.
core-tor-exit-find-server = خروجی Tor این سرور را پیدا نکرد.
core-tor-exit-reach-server = خروجی Tor نتوانست به این سرور برسد.
core-tor-server-closed-connection = این سرور اتصال را بست.
core-tor-relays-busy-try-again = رله‌های Tor شلوغ‌اند. دوباره امتحان کنید.
core-tor-onion-service-found = این سرویس onion پیدا نمی‌شود.
core-tor-onion-service-online-right = این سرویس onion الان آنلاین نیست.
core-tor-reach-onion-service = این سرویس onion جواب نداد.
core-tor-onion-service-answered-incorrectly = این سرویس onion جواب درستی نداد.
core-tor-onion-service-needs-key = این سرویس onion به کلیدی نیاز دارد که Vector ندارد.
core-tor-onion-address-valid = آن آدرس onion درست نیست.
core-tor-reach-server = Tor نتوانست به این سرور برسد.
core-tor-needs-data-directories = Tor پوشه‌های داده‌اش را لازم دارد.
core-tor-timed-out-after = Tor در { $seconds } ثانیه جواب نداد.
core-tor-closed-connection = Tor اتصال را بست.
core-tor-program-port-tor = برنامه روی این پورت Tor نیست.
core-tor-refused-vector-connection = Tor اتصال Vector را قبول نکرد.
core-tor-answered-incorrectly = Tor جواب درستی نداد.
core-tor-exit-policy-refused-connection = خروجی Tor این اتصال را قبول نکرد.
core-tor-exit-reach-server-network = خروجی Tor نتوانست به شبکه این سرور برسد.
core-tor-onion-service-descriptor-invalid = اطلاعات این سرویس onion درست نیست.
core-tor-waiting-tor-port-open = منتظر Tor روی پورت { $port }. Tor Browser را باز کنید یا tor را اجرا کنید.
core-tor-waiting-tor-open-tor = منتظر Tor. Tor Browser را باز کنید یا tor را اجرا کنید.
core-tor-vector-built-without-tor = این نسخه Vector بدون `tor` ساخته شده است.
core-tor-install-via-brew-install = با `brew install obfs4proxy` نصبش کنید.
core-tor-install-via-apt-install = با `apt install obfs4proxy` (یا نصب‌کننده بسته‌های توزیع خودتان) نصبش کنید.
core-tor-download-obfs4proxy-exe-from = `obfs4proxy.exe` را از torproject.org دانلود کنید و به PATH اضافه کنید.
core-tor-obfs4-supported-android-yet = Obfs4 هنوز روی اندروید کار نمی‌کند.
core-tor-install-obfs4proxy-platform-add = `obfs4proxy` را برای سیستم خودتان نصب کنید و به PATH اضافه کنید.
core-tor-obfs4-bridges-configured-but = پل Obfs4 اضافه کرده‌اید ولی `obfs4proxy` (یا `lyrebird`) پیدا نشد. { $hint }
core-tor-not-running = Tor روشن نیست
core-transfer-code-look-right-number = این کد درست نیست. یک عدد است و سه کلمه، مثل 7-orbit-lemon-stage.
core-transfer-one-code-words-check = «{ $word }» جزو کلمه‌های کد نیست. املایش را نگاه کنید.
core-transfer-account-no-key-device = کلید این حساب روی این دستگاه نیست که منتقل شود
core-transfer-newer-transfer-replaced-one = انتقال تازه‌تری جای این را گرفت
core-transfer-no-transfer-running = انتقالی در جریان نیست
core-transfer-codes-match-check-code = کدها یکی نبودند. کد را نگاه کنید و دوباره امتحان کنید.
core-transfer-another-device-tried-use = دستگاه دیگری خواست از این کد استفاده کند، برای همین انتقال متوقف شد. با کد جدید از اول شروع کنید.
core-transfer-both-devices-signed-new = هر دو دستگاه وارد حساب شده‌اند. در دستگاه جدید، در صفحه ورود «ورود با دستگاه دیگر» را بزنید.
core-transfer-neither-device-signed-signed = هیچ‌کدام از دستگاه‌ها وارد حساب نشده‌اند. در دستگاهی که حساب دارد، از تنظیمات «ورود در دستگاه دیگر» را بزنید.
core-transfer-other-device-running-different = نسخه Vector روی دستگاه دیگر فرق دارد. هر دو را به‌روز کنید و دوباره امتحان کنید.
core-transfer-declined-other-device = انتقال را در دستگاه دیگرتان رد کردید.
core-transfer-account-arrive-intact-nothing = حساب سالم نرسید، پس چیزی ذخیره نشد. دوباره امتحان کنید.
core-transfer-number-entered-wrong-too = عدد را چند بار اشتباه زدید. از اول شروع کنید.
core-transfer-something-went-wrong-between = بین دو دستگاه مشکلی پیش آمد. دوباره امتحان کنید.
core-transfer-both-devices-same-side = هر دو دستگاه یک کار را می‌کنند. یکی باید وارد حساب باشد و دیگری جدید.
core-transfer-the-number-was-entered-wrong-too = عدد را در دستگاه دیگرتان چند بار اشتباه زدید. از اول شروع کنید.
core-transfer-other-device-stopped-waiting = دستگاه دیگرتان دیگر منتظر نیست. از اول شروع کنید.
core-transfer-cancelled-other-device = انتقال در دستگاه دیگرتان لغو شد.
core-transfer-lost-connection-relays-check = ارتباط با رله‌ها قطع شد. اینترنت و ساعت دستگاه را نگاه کنید.
core-transfer-nothing-happened-while-transfer = مدتی خبری نشد و انتقال متوقف شد. هر وقت آماده بودید از اول شروع کنید.
core-transfer-code-expired-start-again = وقت کد تمام شد. برای کد جدید از اول شروع کنید.
core-transfer-reach-relays-check-connection = رله‌ها جواب ندادند. اینترنتتان را نگاه کنید و دوباره امتحان کنید.
core-network-valid-server-address = این آدرس سرور درست نیست.
core-network-enter-b32-i2p-address = یک آدرس .b32.i2p بنویسید.
core-network-enter-onion-address = یک آدرس .onion بنویسید.
core-network-addresses-supported-yet = آدرس‌های { $kind } هنوز پشتیبانی نمی‌شوند.
core-network-already-running = یک شبکه همین حالا روشن است.
core-network-add-up-8-outproxies = حداکثر ۸ outproxy می‌توانید اضافه کنید.
core-network-enter-name-up-32 = اسم تا ۳۲ کاراکتر بنویسید.
core-network-enter-b32-i2p-i2p = یک آدرس .b32.i2p یا .i2p بنویسید.
core-network-outproxy-already-list = این outproxy در فهرست هست.
core-network-keep-one-outproxy-turn = یک outproxy را روشن بگذارید، یا «فقط I2P» را روشن کنید.
core-network-save-applies-until-vector = ذخیره نشد. تا وقتی Vector را ببندید همین می‌ماند.
core-network-vector-still-connecting = Vector هنوز دارد وصل می‌شود.
core-network-still-connecting = { $network } هنوز دارد وصل می‌شود.
core-network-cant-reach-tor = Tor روی 127.0.0.1:{ $port } جواب نمی‌دهد.
core-network-i2p-name-router-address = این اسم I2P در دفترچه آدرس روتر شما نیست. آدرس .b32.i2p آن را بزنید.
core-network-i2p-address-online-right = این آدرس I2P الان آنلاین نیست.
core-network-outproxy-reach-server = outproxy «{ $name }» به این سرور نرسید.
core-network-no-outproxy-here-allows = هیچ outproxy اینجا پورت { $port } را قبول نمی‌کند.
core-network-timed-out = جوابی نیامد.
core-network-use-wss-ws-i2p = از wss:// استفاده کنید، یا برای آدرس .i2p یا .onion از ws://.
core-network-relay-url-must-include = آدرس رله باید اسم سرور داشته باشد
core-network-server-only-reachable-over = این سرور فقط با { $network } در دسترس است.
core-network-vector-reach-addresses-yet = Vector هنوز با آدرس‌های { $network } کار نمی‌کند.
core-network-i2p-only-server-off = حالت «فقط I2P» روشن است، پس این سرور خاموش است.
core-network-i2p-reach-bare-ip = I2P با آدرس IP خالی کار نمی‌کند.
core-network-local-addresses-reachable-over = آدرس‌های محلی از I2P در دسترس نیستند.
core-network-blocked = مسدود: { $detail }
core-network-inside = داخل { $network }
core-network-through-onion-address = از آدرس onion خودش
core-network-through-i2p-address = از آدرس I2P خودش
core-network-through-tor = از Tor
core-network-through-outproxy = از outproxy «{ $name }»
core-network-through-an-outproxy = از یک outproxy
core-network-build-include = این نسخه Vector شبکه { $network } را ندارد.
core-network-look-up-i2p-only = در حالت «فقط I2P» نمی‌شود آن را پیدا کرد.
core-network-relay-no-onion-address = این رله آدرس onion ندارد.
core-network-relay-no-i2p-address = این رله آدرس I2P ندارد.
core-network-relay-onion-address = این رله آدرس onion دارد.
core-network-relay-i2p-address = این رله آدرس I2P دارد.
core-network-checked-serves = بررسی شد. به { $host } می‌رسد.
core-network-address-serve-vector-use = این آدرس به { $host } نمی‌رسد. Vector از آن استفاده نمی‌کند.
core-network-connect-check-address = برای بررسی این آدرس به { $network } وصل شوید.
core-network-server-no-onion-address = این سرور هنوز آدرس onion ندارد.
core-network-server-no-i2p-address = این سرور هنوز آدرس I2P ندارد.
core-network-cancelled = لغو شد.
core-wallpaper-image-too-large-mb = تصویر خیلی بزرگ است ({ $size } مگابایت). تصویر زمینه حداکثر { $max } مگابایت است.
core-wallpaper-wallpapers-must-image-files = تصویر زمینه باید فایل عکس باشد.
core-wallpaper-svg-too-complex-use = این SVG برای تصویر زمینه زیادی پیچیده است.
core-wallpaper-no-wallpaper-preview-publish = تصویر زمینه‌ای برای فرستادن نیست. اول یک تصویر انتخاب کنید.
core-wallpaper-upload-failed = تصویر زمینه آپلود نشد: { $error }
core-wallpaper-send-wallpaper-check-relays = تصویر زمینه فرستاده نشد. ببینید رله‌های مشترک شما و مخاطبتان در دسترس‌اند یا نه، بعد دوباره امتحان کنید. ({ $error })
core-wallpaper-download-failed = تصویر زمینه دانلود نشد: { $error }
core-wallpaper-remove-wallpaper-check-relays = تصویر زمینه برداشته نشد. ببینید رله‌های مشترک شما و مخاطبتان در دسترس‌اند یا نه، بعد دوباره امتحان کنید. ({ $error })
core-permission-read-clipboard = خواندن کلیپ‌بورد
core-permission-write-clipboard = نوشتن در کلیپ‌بورد
core-permission-autoplay-media = پخش خودکار رسانه
core-permission-screen-capture = ضبط صفحه
core-permission-midi-devices = دستگاه‌های MIDI
core-permission-keep-screen = روشن نگه داشتن صفحه
core-permission-speaker-selection = انتخاب بلندگو
core-permission-light-sensor = حسگر نور
core-permission-access-microphone-voice-chat = استفاده از میکروفون برای گپ صوتی یا ضبط
core-permission-access-camera-video-calls = استفاده از دوربین برای تماس تصویری یا عکس
core-permission-access-device-location = دیدن موقعیت مکانی دستگاه
core-permission-read-text-from-clipboard = خواندن متن از کلیپ‌بورد
core-permission-copy-text-clipboard = کپی متن در کلیپ‌بورد
core-permission-enter-fullscreen-mode = ورود به حالت تمام‌صفحه
core-permission-automatically-play-audio-video = پخش خودکار صدا و ویدیو
core-permission-capture-screen-window = ضبط صفحه یا پنجره شما
core-permission-connect-midi-instruments-controllers = وصل شدن به سازها و کنترلرهای MIDI
core-permission-play-video-floating-window = پخش ویدیو در پنجره شناور
core-permission-prevent-screen-from-sleeping = خاموش نشدن صفحه
core-permission-choose-which-speaker-use = انتخاب بلندگو برای پخش صدا
core-permission-detect-device-acceleration-movement = تشخیص شتاب و حرکت دستگاه
core-permission-detect-device-rotation-orientation = تشخیص چرخش و جهت دستگاه
core-permission-access-compass-magnetic-field = خواندن قطب‌نما و میدان مغناطیسی
core-permission-detect-ambient-light-levels = تشخیص سطح نور محیط
core-permission-connect-bluetooth-devices = اتصال به دستگاه‌های بلوتوث
core-permission-camera = دوربین
core-permission-location = موقعیت مکانی
core-permission-fullscreen = تمام‌صفحه
core-permission-accelerometer = شتاب‌سنج
core-permission-gyroscope = ژیروسکوپ
core-permission-magnetometer = مغناطیس‌سنج
core-permission-bluetooth = بلوتوث
core-miniapp-listing-keeps-app-id = شناسه برنامه در فروشگاه عوض نمی‌شود
core-miniapp-only-publisher-edit-listing = این برنامه را فقط ناشرش می‌تواند ویرایش کند
core-miniapp-realtime-unavailable = ارتباط زنده در دسترس نیست: { $error }
core-miniapp-not-community-channel = این کانال انجمن نیست
core-miniapp-invalid-mini-app = مینی‌اپ درست نیست: { $error }
core-miniapp-invalid-manifest-too-large = manifest درست نیست: خیلی بزرگ است
core-miniapp-invalid-manifest = manifest درست نیست: { $error }
core-search-prepare-failed = جستجو آماده نشد: { $error }
core-search-query-failed = جستجو انجام نشد: { $error }
core-signer-not-answering = برنامه امضایتان جواب نمی‌دهد. ببینید باز و آنلاین باشد.
core-signer-undecided = برنامه امضایتان به‌موقع جوابی نگرفت. درخواست را همان‌جا تأیید کنید و دوباره امتحان کنید.
core-signer-relays-unreachable = به هیچ‌کدام از رله‌های برنامه امضا دسترسی نیست. اتصالتان را بررسی کنید.
core-signer-declined = برنامه امضایتان این درخواست را رد کرد.
core-signer-dismissed = برنامه امضایتان پیش از جواب دادن بسته شد.
core-signer-needs-foreground = برنامه امضا منتظر تأیید شماست. Vector را باز کنید و دوباره امتحان کنید.
core-signer-missing = برنامه امضایتان دیگر نصب نیست. دوباره نصبش کنید و بعد امتحان کنید.
