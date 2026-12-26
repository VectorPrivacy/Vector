### fa: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = اسم این لینک
invite-label-text = اختیاری است. با اسم گذاشتن می‌فهمید هر کس از کدام لینک آمده (مثلاً «Reddit» یا «Twitter»). اگر نمی‌خواهید خالی بگذارید.
invite-label-create = ساخت لینک
invite-label-placeholder = اسم (اختیاری)

## Progress

invite-creating = در حال ساختن لینک...
invite-revoking = در حال باطل کردن…
invite-privatizing = در حال خصوصی کردن انجمن
invite-privatized = انجمن حالا خصوصی است
invite-privatize-failed = خصوصی نشد

## Making a community public or private through its links

invite-public-title = انجمن عمومی شود؟
invite-public-text = با ساختن لینک دعوت، این انجمن <b>عمومی</b> می‌شود: هر کس لینک را داشته باشد می‌تواند بیاید. بعداً با باطل کردن همه لینک‌ها دوباره خصوصی می‌شود.
invite-public-confirm = عمومی شود
invite-private-title = انجمن خصوصی شود؟
invite-private-text = با باطل کردن آخرین لینک دعوت، این انجمن دوباره <b>خصوصی</b> می‌شود. شاید چند ثانیه طول بکشد.
invite-private-confirm = خصوصی شود

## Inviting people directly

invite-sending = { $count ->
    [one] در حال دعوت { $count } نفر…
   *[other] در حال دعوت { $count } نفر…
}
invite-sent = { $count ->
    [one] { $count } نفر دعوت شد!
   *[other] { $count } نفر دعوت شدند!
}
invite-partial = { $ok } نفر دعوت شدند، { $failed } دعوت نرسید.

## A community link's visibility tag

invite-public = عمومی
invite-private = خصوصی

## The invite screen

invite-public-tip = هر کس لینک داشته باشد می‌تواند بیاید
invite-private-tip = فقط با دعوت، بدون لینک عمومی
invite-view-others = { $count ->
    [one] دیدن { $count } دعوت دیگر
   *[other] دیدن { $count } دعوت دیگر
}
invite-member-links = { $count ->
    [one] { $name } { $count } لینک دعوت فعال دارد
   *[other] { $name } { $count } لینک دعوت فعال دارد
}
invite-none-yet = هنوز لینکی ندارید. یکی بسازید و دعوت را شروع کنید.
invite-none-own = هنوز لینکی از خودتان ندارید. یکی بسازید و دعوت را شروع کنید.
invite-links-title = لینک‌های دعوت
invite-links-text = هر کس لینک داشته باشد می‌تواند بیاید. برای خصوصی شدن، همه لینک‌ها را باطل کنید.
invite-link-unlabelled = دعوت · { $tail }
invite-link-joins = { $count ->
    [one] { $count } عضو با این لینک آمد
   *[other] { $count } عضو با این لینک آمدند
}
invite-copy-link = کپی لینک
invite-revoke-link = باطل کردن لینک
invite-creating-short = در حال ساخت…
invite-create-link = ساخت لینک دعوت
invite-title = دعوت به { $name }
invite-lead = دوستانتان را به انجمن بیاورید.
invite-direct-title = دعوت مستقیم
invite-direct-text = از مخاطب‌ها انتخاب کنید، یا برای آدم جدید npub بچسبانید.
invite-send = دعوت { $count } نفر
invite-done = تمام
