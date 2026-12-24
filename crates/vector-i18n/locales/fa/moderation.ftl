### fa: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = نظارت
moderation-unnamed = انجمن
moderation-epoch = دوره { $epoch }
moderation-close = بستن
moderation-tab-members = اعضا
moderation-tab-policies = سیاست‌ها
moderation-search = جستجوی اعضا...

## Lengths of time

moderation-ago-unknown = نامشخص
moderation-ago-seconds = { $count } ثانیه
moderation-ago-minutes = { $count } دقیقه
moderation-ago-hours = { $count } ساعت
moderation-ago-days = { $count } روز
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } سال

## The raid warning

moderation-raid = { $count ->
    [one] هجوم: { $count } حساب مشکوک.
   *[other] هجوم: { $count } حساب مشکوک.
}
moderation-raid-cohort = { $count } حساب «{ $sample }» را فرستادند.
moderation-raid-burst = { $count } نفر در فاصله { $span } آمدند.
moderation-raid-unticked = از اول تیک ندارند، یعنی همین‌ها حذف می‌شوند.
moderation-publishing = در حال انتشار. تا تمام نشده این را نبندید.

## Counts across the top

moderation-stat-members = اعضا
moderation-stat-trusted = مورد اعتماد
moderation-stat-staff = تیم
moderation-stat-flagged = مشکوک

## The member list

moderation-filter-all = همه
moderation-filter-removing = حذف می‌شوند
moderation-filter-staying = می‌مانند
moderation-kept-note = در حالت عادی همه می‌مانند. تیک هر کس را بردارید، با تعویض بعدی کلیدها دسترسی‌اش قطع می‌شود.
moderation-no-match = عضوی پیدا نشد.
moderation-protected = محافظت‌شده
moderation-badge-owner = مالک
moderation-badge-you = شما
moderation-badge-staff = تیم
moderation-badge-regular = عادی
moderation-badge-check = بررسی
moderation-meta-here = <b>{ $age }</b> است که اینجاست
moderation-meta-age-unknown = معلوم نیست از کی
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> پیام
   *[other] <b>{ $count }</b> پیام
}
moderation-meta-distinct = <b>{ $count }</b> متفاوت
moderation-meta-via = از طریق { $label }

## The footer

moderation-staying = <b>{ $count }</b> می‌مانند
moderation-removing = <b>{ $count }</b> حذف می‌شوند
moderation-banlist = فهرست بن‌شده‌ها { $count }/{ $max }
moderation-revoke = { $count ->
    [one] باطل کردن { $count } دعوت
   *[other] باطل کردن { $count } دعوت
}
moderation-no-invites = لینک دعوتی نیست
moderation-remove-rotate = حذف { $count } نفر و تعویض کلیدها
moderation-rotate = تعویض کلیدها
moderation-ban-rotate-count = بن { $count } نفر و تعویض کلیدها
moderation-ban-rotate = بن و تعویض کلیدها
moderation-banlist-full = { $room ->
    [one] فهرست بن { $max } نفر جا دارد و فقط { $room } جا مانده. به‌جایش کلیدها را عوض کنید: محدودیتی ندارد.
   *[other] فهرست بن { $max } نفر جا دارد و فقط { $room } جا مانده. به‌جایش کلیدها را عوض کنید: محدودیتی ندارد.
}

## Confirming an action

moderation-revoke-title = باطل کردن همه لینک‌های دعوت
moderation-revoke-text = { $count ->
    [one] لینک دعوت عمومی باطل شود؟ هر کس آن را دارد دیگر نمی‌تواند با آن بیاید. برای اعضای فعلی چیزی عوض نمی‌شود.
   *[other] هر { $count } لینک دعوت عمومی باطل شود؟ هر کس یکی از آن‌ها را دارد دیگر نمی‌تواند با آن بیاید. برای اعضای فعلی چیزی عوض نمی‌شود.
}
moderation-remove-title = حذف اعضا و تعویض کلیدها
moderation-remove-text = { $count ->
    [one] { $count } عضو از انجمن حذف می‌شود و کلیدهای تازه فقط به { $kept } نفر باقی‌مانده می‌رسد. از فهرست اعضا برداشته می‌شود و دسترسی‌اش قطع می‌شود، ولی بن نمی‌شود.
   *[other] { $count } عضو از انجمن حذف می‌شوند و کلیدهای تازه فقط به { $kept } نفر باقی‌مانده می‌رسد. از فهرست اعضا برداشته می‌شوند و دسترسی‌شان قطع می‌شود، ولی بن نمی‌شوند.
}
moderation-remove-slow = حذف هر عضو جدا منتشر می‌شود، پس { $count } نفر کمی طول می‌کشد.
moderation-rotate-title = تعویض کلیدها
moderation-rotate-text = برای همه کسانی که الان در انجمن هستند کلید تازه می‌سازد. وقتی به درد می‌خورد که لینک دعوت لو رفته ولی همه اعضا آشنا هستند.
moderation-links-live = { $count ->
    [one] ۱ لینک دعوت هنوز فعال است. هر کس آن را دارد می‌تواند بلافاصله برگردد. اول باطلش کنید.
   *[other] { $count } لینک دعوت هنوز فعال‌اند. هر کس یکی را دارد می‌تواند بلافاصله برگردد. اول باطلشان کنید.
}
moderation-ban-title = بن و تعویض کلیدها
moderation-ban-text = { $count ->
    [one] { $count } عضو بن شود و کلیدها هم عوض شوند؟ به فهرست بن اضافه می‌شود، همه نقش‌هایش گرفته می‌شود و تا وقتی بن است نمی‌تواند برگردد.
   *[other] { $count } عضو بن شوند و کلیدها هم عوض شوند؟ به فهرست بن اضافه می‌شوند، همه نقش‌هایشان گرفته می‌شود و تا وقتی بن هستند نمی‌توانند برگردند.
}

## Progress and results

moderation-revoking = در حال باطل کردن لینک‌های دعوت…
moderation-revoked = { $count ->
    [one] { $count } لینک دعوت باطل شد
   *[other] { $count } لینک دعوت باطل شد
}
moderation-revoked-some = { $count } باطل شد، { $failed } نشد
moderation-revoke-failed = باطل نشد
moderation-banning = در حال بن کردن { $count } نفر…
moderation-removing-progress = در حال حذف { $done }/{ $total }
moderation-removing-percent = { $percent }٪ · تا تمام نشده این را نبندید.
moderation-rotating = در حال تعویض کلیدها…
moderation-banned = { $count } نفر بن شدند و کلیدها عوض شد.
moderation-removed = { $count } نفر حذف شدند و کلیدها عوض شد.
moderation-removed-refused = { $count } نفر حذف شدند و کلیدها عوض شد. { $refused } مورد قبول نشد.
moderation-rotated = کلیدها عوض شد.
moderation-ban-failed = بن نشد
moderation-ban-unrotated = بن شد، ولی کلیدها عوض نشد
moderation-ban-unrotated-text = { $count ->
    [one] { $count } حساب بن شده و نمی‌تواند بنویسد، ولی کلید فعلی را دارد و تا وقتی کلیدها عوض نشود هنوز می‌تواند بخواند. برای تمام کردن کار «تعویض کلیدها» را بزنید.
   *[other] { $count } حساب بن شده‌اند و نمی‌توانند بنویسند، ولی کلید فعلی را دارند و تا وقتی کلیدها عوض نشود هنوز می‌توانند بخوانند. برای تمام کردن کار «تعویض کلیدها» را بزنید.
}
moderation-remove-failed = حذف کامل نشد
moderation-no-data = چیزی برای نظارت نیست.
