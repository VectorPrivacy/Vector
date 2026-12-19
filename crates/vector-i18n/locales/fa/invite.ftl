### fa: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = برچسب‌گذاری این پیوند
invite-label-text = اختیاری. برچسب به شما نشان می‌دهد افراد از کدام پیوند می‌پیوندند (مثلاً «Reddit»، «Twitter»). برای رد شدن خالی بگذارید.
invite-label-create = ساخت پیوند
invite-label-placeholder = برچسب (اختیاری)

## Progress

invite-creating = در حال ساختن پیوند...
invite-revoking = در حال ابطال…
invite-privatizing = در حال خصوصی کردن انجمن
invite-privatized = انجمن اکنون خصوصی است
invite-privatize-failed = خصوصی کردن ممکن نشد

## Making a community public or private through its links

invite-public-title = انجمن عمومی شود؟
invite-public-text = ساختن پیوند دعوت این انجمن را <b>عمومی</b> می‌کند: هر کسی با پیوند می‌تواند بپیوندد. بعداً با ابطال همه پیوندها می‌توانید دوباره آن را خصوصی کنید.
invite-public-confirm = عمومی شود
invite-private-title = انجمن خصوصی شود؟
invite-private-text = ابطال آخرین پیوند دعوت، این انجمن را دوباره <b>خصوصی</b> می‌کند. این ممکن است چند ثانیه طول بکشد.
invite-private-confirm = خصوصی شود

## Inviting people directly

invite-sending = { $count ->
    [one] در حال دعوت از { $count } نفر…
   *[other] در حال دعوت از { $count } نفر…
}
invite-sent = { $count ->
    [one] از { $count } نفر دعوت شد!
   *[other] از { $count } نفر دعوت شد!
}
invite-partial = از { $ok } نفر دعوت شد، { $failed } ناموفق.

## A community link's visibility tag

invite-public = عمومی
invite-private = خصوصی

## The invite screen

invite-public-tip = هر کسی با پیوند می‌تواند بپیوندد
invite-private-tip = فقط با دعوت — بدون پیوند عمومی
invite-view-others = { $count ->
    [one] مشاهده { $count } دعوت‌نامه دیگر
   *[other] مشاهده { $count } دعوت‌نامه دیگر
}
invite-member-links = { $count ->
    [one] { $name } { $count } پیوند دعوت فعال دارد
   *[other] { $name } { $count } پیوند دعوت فعال دارد
}
invite-none-yet = هنوز پیوند فعالی نیست. برای شروع دعوت یکی بسازید.
invite-none-own = هنوز پیوندی از خودتان ندارید. برای شروع دعوت یکی بسازید.
invite-links-title = پیوندهای دعوت
invite-links-text = هر کسی با پیوند می‌تواند بپیوندد. برای خصوصی شدن دوباره، همه پیوندها را باطل کنید.
invite-link-unlabelled = دعوت · { $tail }
invite-link-joins = { $count ->
    [one] { $count } عضو از طریق این پیوند پیوست
   *[other] { $count } عضو از طریق این پیوند پیوستند
}
invite-copy-link = کپی پیوند
invite-revoke-link = ابطال پیوند
invite-creating-short = در حال ساختن…
invite-create-link = ساخت پیوند دعوت
invite-title = دعوت به { $name }
invite-lead = افراد را به انجمن خود بیاورید.
invite-direct-title = دعوت مستقیم
invite-direct-text = مخاطبان را برای دعوت انتخاب کنید یا برای افزودن فردی تازه یک npub بچسبانید.
invite-send = دعوت از { $count }
invite-done = تمام
