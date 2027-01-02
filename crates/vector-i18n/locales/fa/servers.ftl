### fa: machine-drafted, awaiting review by native speakers.

server-notice-offline = این سرور تازگی به Vector جواب نداده. تا دوباره جواب بدهد، آپلودها به سرور دیگری می‌روند.
server-notice-maxed = سهمیه این سرور تمام شده. تا دوباره پر شود، آپلودها به سرور دیگری می‌روند.
server-notice-no-access = این سرور از حساب شما آپلود قبول نمی‌کند.
server-notice-disabled = خاموش است و آپلودها اینجا نمی‌آیند.
server-remove = حذف
server-add-failed = سرور اضافه نشد
server-disable = خاموش کردن
server-enable = روشن کردن
server-latency = تأخیر
server-upload = آپلود
server-best = بهترین
server-unit-ms = میلی‌ثانیه
server-unit-mbits = مگابیت/ثانیه
server-mbits = { $speed } مگابیت/ثانیه
server-uploads = { $count ->
    [one] { $count } آپلود
   *[other] { $count } آپلود
}
server-speed-of-last = { $count ->
    [one] سرعت آخرین آپلود شما
   *[other] سرعت { $count } آپلود آخر شما
}
server-meter-of = از { $size }
server-accepts-up-to = فایل تا { $size } قبول می‌کند.
server-no-access = اجازه ندارید
server-member = عضو
server-your-plan = اشتراک شما
server-per-file = برای هر فایل
server-storage = فضای ذخیره‌سازی
server-files = { $count ->
    [one] { $count } فایل
   *[other] { $count } فایل
}
server-today = امروز
server-resets = ساعت 00:00 به وقت UTC از نو پر می‌شود
server-caps-title = چیزهایی که فهمیده‌ایم
server-caps-blurb = این سرور نمی‌گوید چه چیزی قبول می‌کند، برای همین Vector کم‌کم یاد می‌گیرد: بزرگ‌ترین فایلی که از هر نوع گرفته و نوع‌هایی که رد کرده. هر آپلود خودکار به بهترین سرور می‌رود.
server-caps-loading = در حال بارگذاری…
server-caps-error = اطلاعات سرور بار نشد.
server-caps-none = هنوز چیزی نمی‌دانیم. Vector وقتی فایل می‌فرستید یاد می‌گیرد هر سرور چه نوع فایل و چه اندازه‌ای قبول می‌کند.
server-caps-accepts = قبول می‌کند
server-caps-limited = محدود به اندازه
server-caps-rejects = رد می‌کند
server-cap-encrypted = رمزگذاری‌شده
    .tip = با فایل‌های رمزگذاری‌شده چت امتحان شده
server-cap-public = عمومی
    .tip = با آپلودهای عمومی (عکس پروفایل، بنر و...) امتحان شده
server-cap-max = حداکثر { $size }
server-cap-rejects-from = از { $size } به بالا را رد می‌کند

## Why a media server couldn't be added or changed

server-exists = این سرور از قبل هست
server-not-found = سرور پیدا نشد
server-is-default = سرور پیش‌فرض را نمی‌شود به‌عنوان سرور خودتان اضافه کرد
