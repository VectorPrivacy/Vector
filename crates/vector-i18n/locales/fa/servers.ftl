### fa: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector اخیراً نتوانست به این سرور برسد. تا زمانی که دوباره پاسخ دهد بارگذاری‌ها به جای دیگری هدایت می‌شوند.
server-notice-maxed = سهمیه‌ای در این سرور تمام شده است. تا زمانی که آزاد شود بارگذاری‌ها به جای دیگری هدایت می‌شوند.
server-notice-no-access = این سرور بارگذاری از حساب شما را نمی‌پذیرد.
server-notice-disabled = غیرفعال — بارگذاری‌ها به اینجا هدایت نمی‌شوند.
server-remove = حذف
server-add-failed = افزودن سرور ممکن نشد
server-disable = غیرفعال کردن
server-enable = فعال کردن
server-latency = تأخیر
server-upload = بارگذاری
server-best = بهترین
server-unit-ms = میلی‌ثانیه
server-unit-mbits = مگابیت/ثانیه
server-mbits = { $speed } مگابیت/ثانیه
server-uploads = { $count ->
    [one] { $count } بارگذاری
   *[other] { $count } بارگذاری
}
server-speed-of-last = { $count ->
    [one] سرعت آخرین بارگذاری شما
   *[other] سرعت { $count } بارگذاری آخر شما
}
server-meter-of = از { $size }
server-accepts-up-to = فایل‌ها را تا { $size } می‌پذیرد.
server-no-access = بدون دسترسی
server-member = عضو
server-your-plan = طرح شما
server-per-file = برای هر فایل
server-storage = فضای ذخیره‌سازی
server-files = { $count ->
    [one] { $count } فایل
   *[other] { $count } فایل
}
server-today = امروز
server-resets = ساعت 00:00 UTC بازنشانی می‌شود
server-caps-title = آنچه آموخته‌ایم
server-caps-blurb = این سرور نمی‌گوید چه چیزی را می‌پذیرد، پس Vector هنگام ارسال شما یاد می‌گیرد: بزرگ‌ترین فایلی که از هر نوع پذیرفته و نوع‌هایی که رد کرده است. بارگذاری‌ها خودکار به مناسب‌ترین سرور هدایت می‌شوند.
server-caps-loading = در حال بارگیری…
server-caps-error = بارگیری داده قابلیت‌ها ممکن نشد.
server-caps-none = هنوز داده‌ای از قابلیت‌ها نیست. Vector با فرستادن فایل‌ها، محدودیت نوع و اندازه هر سرور را یاد می‌گیرد.
server-caps-accepts = می‌پذیرد
server-caps-limited = محدود به اندازه
server-caps-rejects = رد می‌کند
server-cap-encrypted = رمزگذاری‌شده
    .tip = با داده‌های رمزگذاری‌شده گفتگو آزمایش شد
server-cap-public = عمومی
    .tip = با بارگذاری‌های عمومی (آواتار، بنر و غیره) آزمایش شد
server-cap-max = حداکثر { $size }
server-cap-rejects-from = رد می‌کند ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = سرور از قبل وجود دارد
server-not-found = سرور پیدا نشد
server-is-default = سرور پیش‌فرض را نمی‌توان به‌عنوان سفارشی اضافه کرد
