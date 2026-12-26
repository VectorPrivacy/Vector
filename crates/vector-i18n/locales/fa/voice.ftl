### fa: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = بی‌صدا فقط برای من
voice-unmute-for-me = صدادار برای من
voice-volume = بلندی صدا

voice-server-mute = بستن میکروفون برای همه
voice-server-unmute = باز کردن میکروفون برای همه
voice-server-deafen = قطع صدای تماس برایش
voice-server-undeafen = وصل صدای تماس برایش
voice-move-to = بردن به { $channel }
voice-disconnect = بیرون کردن از تماس

voice-sharing-their-screen = صفحه‌اش را نشان می‌دهد
voice-camera-on = دوربینش روشن است
voice-muted = میکروفون بسته
voice-muted-by-mod = ناظر میکروفونش را بسته
voice-deafened = صدا را قطع کرده
voice-deafened-by-mod = ناظر صدا را برایش قطع کرده
voice-live = زنده
voice-you = شما
voice-stage-compact = فقط چهره‌ها
voice-stage-minimise = جمع شدن در یک ردیف
voice-stage-expand = دیدن کل تماس
voice-note-elsewhere = یک برنامه دیگر
voice-note-connecting = در حال وصل شدن
voice-elsewhere-tip = با برنامه دیگری در این تماس است: صدای هم را نمی‌شنوید
voice-path-direct = { $ms } میلی‌ثانیه، { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }٪ افت، مستقیم
voice-path-relay = { $ms } میلی‌ثانیه، { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }٪ افت، از رله
voice-path-usual-direct = { $ms } میلی‌ثانیه (معمولاً { $usual })، { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }٪ افت، مستقیم
voice-path-usual-relay = { $ms } میلی‌ثانیه (معمولاً { $usual })، { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }٪ افت، از رله
voice-link-loss = { $percent }٪ افت
voice-hide-their-screen = پنهان کردن صفحه‌اش
voice-show-their-screen = دیدن صفحه‌اش

voice-mute-key = بستن میکروفون ({ $key })
voice-unmute-key = باز کردن میکروفون ({ $key })
voice-deafen-key = قطع صدا ({ $key })
voice-undeafen-key = وصل صدا ({ $key })
voice-camera-turn-off = خاموش کردن دوربین
voice-camera-turn-on = روشن کردن دوربین
voice-screen-stop = پایان اشتراک صفحه
voice-screen-share = اشتراک صفحه
voice-leave = خروج از تماس
voice-join = ورود به تماس
voice-joining = در حال پیوستن…

voice-your-screen = صفحه شما
voice-their-screen = صفحه { $name }
voice-smaller = کوچک‌تر
voice-bigger = بزرگ‌تر
voice-hide = پنهان کردن

voice-nobody = هنوز کسی اینجا نیست
voice-in-call = { $count ->
    [one] { $count } نفر در تماس
   *[other] { $count } نفر در تماس
}
voice-sharing = دارید صفحه‌تان را نشان می‌دهید
voice-sharing-watched = { $count ->
    [one] دارید صفحه‌تان را نشان می‌دهید · { $count } نفر می‌بیند
   *[other] دارید صفحه‌تان را نشان می‌دهید · { $count } نفر می‌بینند
}
voice-no-mic = میکروفون اجازه ندارد: بقیه صدایتان را نمی‌شنوند
voice-unstable = اتصالتان ضعیف است
voice-unstable-tip = بیشتر اتصال‌هایتان کند است یا داده گم می‌کند
voice-no-audio = بدون صدا
voice-waiting = منتظر بقیه · { $time }
voice-in-call-time = { $count ->
    [one] { $count } نفر در تماس · { $time }
   *[other] { $count } نفر در تماس · { $time }
}
voice-fallback-name = تماس صوتی
voice-here-you = شما اینجا در تماس صوتی هستید
voice-here-someone = یک نفر در تماس صوتی است
voice-restore = برگشتن به کانال (Esc)
