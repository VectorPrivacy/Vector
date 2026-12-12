### fa: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = بی‌صدا برای من
voice-unmute-for-me = برداشتن بی‌صدا برای من
voice-volume = بلندی صدا

voice-server-mute = بی‌صدا در سرور
voice-server-unmute = برداشتن بی‌صدا در سرور
voice-server-deafen = قطع شنیدن در سرور
voice-server-undeafen = وصل شنیدن در سرور
voice-move-to = انتقال به { $channel }
voice-disconnect = قطع اتصال

voice-sharing-their-screen = در حال اشتراک صفحه
voice-camera-on = دوربین روشن
voice-muted = بی‌صدا
voice-muted-by-mod = بی‌صدا شده توسط ناظر
voice-deafened = شنیدن قطع است
voice-deafened-by-mod = شنیدن توسط ناظر قطع شده
voice-live = زنده
voice-you = شما
voice-stage-compact = فقط چهره‌ها
voice-stage-minimise = جمع کردن در یک ردیف
voice-stage-expand = نمایش کل تماس
voice-note-elsewhere = برنامه دیگر
voice-note-connecting = در حال اتصال
voice-elsewhere-tip = در این تماس با برنامه دیگری هستید: صدای یکدیگر را نمی‌شنوید
voice-path-direct = { $ms } میلی‌ثانیه، { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% افت، مستقیم
voice-path-relay = { $ms } میلی‌ثانیه، { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% افت، از طریق رله
voice-path-usual-direct = { $ms } میلی‌ثانیه (معمولاً { $usual } میلی‌ثانیه)، { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% افت، مستقیم
voice-path-usual-relay = { $ms } میلی‌ثانیه (معمولاً { $usual } میلی‌ثانیه)، { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% افت، از طریق رله
voice-link-loss = { $percent }% افت
voice-hide-their-screen = پنهان کردن صفحه او
voice-show-their-screen = نمایش صفحه او

voice-mute-key = بی‌صدا ({ $key })
voice-unmute-key = برداشتن بی‌صدا ({ $key })
voice-deafen-key = قطع شنیدن ({ $key })
voice-undeafen-key = وصل شنیدن ({ $key })
voice-camera-turn-off = خاموش کردن دوربین
voice-camera-turn-on = روشن کردن دوربین
voice-screen-stop = توقف اشتراک صفحه
voice-screen-share = اشتراک صفحه
voice-leave = ترک تماس
voice-join = پیوستن به صدا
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
voice-sharing = در حال اشتراک صفحه شما
voice-sharing-watched = { $count ->
    [one] در حال اشتراک صفحه شما · { $count } نفر تماشا می‌کند
   *[other] در حال اشتراک صفحه شما · { $count } نفر تماشا می‌کنند
}
voice-no-mic = دسترسی به میکروفون نیست: دیگران صدای شما را نمی‌شنوند
voice-unstable = اتصال شما ناپایدار است
voice-unstable-tip = بیشتر اتصال‌های شما کند هستند یا بسته از دست می‌دهند
voice-no-audio = بدون صدا
voice-waiting = در انتظار دیگران · { $time }
voice-in-call-time = { $count ->
    [one] { $count } نفر در تماس · { $time }
   *[other] { $count } نفر در تماس · { $time }
}
voice-fallback-name = صدا
voice-here-you = شما اینجا در تماس صوتی هستید
voice-here-someone = کسی در تماس صوتی است
voice-restore = بازگشت به کانال (Esc)
