### fa: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = نظارت
moderation-unnamed = انجمن
moderation-epoch = دوره { $epoch }
moderation-close = بستن
moderation-tab-members = اعضا
moderation-tab-policies = خط‌مشی‌ها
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
    [one] هجوم: { $count } حساب علامت‌گذاری شد.
   *[other] هجوم: { $count } حساب علامت‌گذاری شد.
}
moderation-raid-cohort = { $count } نفر «{ $sample }» را ارسال کردند.
moderation-raid-burst = { $count } نفر در فاصله { $span } از یکدیگر پیوستند.
moderation-raid-unticked = آن‌ها بدون تیک شروع می‌شوند، پس همان‌هایی‌اند که حذف می‌شوند.
moderation-publishing = در حال انتشار. تا پایان کار این را باز نگه دارید.

## Counts across the top

moderation-stat-members = اعضا
moderation-stat-trusted = مورد اعتماد
moderation-stat-staff = کادر
moderation-stat-flagged = علامت‌گذاری‌شده

## The member list

moderation-filter-all = همه
moderation-filter-removing = در حال حذف
moderation-filter-staying = می‌مانند
moderation-kept-note = به‌طور پیش‌فرض همه نگه داشته می‌شوند. تیک کسی را بردارید تا در چرخش بعدی قطع شود.
moderation-no-match = هیچ عضوی مطابقت ندارد.
moderation-protected = محافظت‌شده
moderation-badge-owner = مالک
moderation-badge-you = شما
moderation-badge-staff = کادر
moderation-badge-regular = عادی
moderation-badge-check = بررسی
moderation-meta-here = <b>{ $age }</b> است که اینجاست
moderation-meta-age-unknown = مدت نامشخص
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> پیام
   *[other] <b>{ $count }</b> پیام
}
moderation-meta-distinct = <b>{ $count }</b> متفاوت
moderation-meta-via = از طریق { $label }

## The footer

moderation-staying = <b>{ $count }</b> می‌مانند
moderation-removing = <b>{ $count }</b> حذف می‌شوند
moderation-banlist = فهرست مسدودشدگان { $count }/{ $max }
moderation-revoke = { $count ->
    [one] ابطال { $count } دعوت‌نامه
   *[other] ابطال { $count } دعوت‌نامه
}
moderation-no-invites = بدون پیوند دعوت
moderation-remove-rotate = حذف { $count } و چرخش
moderation-rotate = چرخش کلیدها
moderation-ban-rotate-count = مسدود کردن { $count } و چرخش
moderation-ban-rotate = مسدود کردن و چرخش
moderation-banlist-full = { $room ->
    [one] فهرست مسدودشدگان { $max } جا دارد؛ فقط { $room } جای خالی مانده. به‌جای آن چرخش را به کار ببرید: سقفی ندارد.
   *[other] فهرست مسدودشدگان { $max } جا دارد؛ فقط { $room } جای خالی مانده. به‌جای آن چرخش را به کار ببرید: سقفی ندارد.
}

## Confirming an action

moderation-revoke-title = ابطال همه پیوندهای دعوت
moderation-revoke-text = { $count ->
    [one] پیوند دعوت عمومی لغو شود؟ هر کسی که آن را دارد دیگر نمی‌تواند بپیوندد. اعضای فعلی تحت تأثیر قرار نمی‌گیرند.
   *[other] هر { $count } پیوند دعوت عمومی لغو شود؟ هر کسی که یکی از آن‌ها را دارد دیگر نمی‌تواند بپیوندد. اعضای فعلی تحت تأثیر قرار نمی‌گیرند.
}
moderation-remove-title = حذف اعضا و چرخش
moderation-remove-text = { $count ->
    [one] { $count } عضو از انجمن حذف می‌شود، سپس دوره جدیدی ساخته می‌شود که فقط { $kept } عضو باقی‌مانده می‌توانند آن را دنبال کنند. او از فهرست اعضای همه حذف می‌شود و دسترسی‌اش را از دست می‌دهد، بدون اینکه مسدود شود.
   *[other] { $count } عضو از انجمن حذف می‌شوند، سپس دوره جدیدی ساخته می‌شود که فقط { $kept } عضو باقی‌مانده می‌توانند آن را دنبال کنند. آن‌ها از فهرست اعضای همه حذف می‌شوند و دسترسی‌شان را از دست می‌دهند، بدون اینکه مسدود شوند.
}
moderation-remove-slow = این کار برای هر عضو یک حذف منتشر می‌کند، پس { $count } مورد زمان می‌برد.
moderation-rotate-title = چرخش کلیدها
moderation-rotate-text = یک دوره جدید برای همه کسانی که اکنون در انجمن هستند می‌سازد. وقتی پیوند دعوتی لو رفته اما همه اعضا واقعی‌اند از این استفاده کنید.
moderation-links-live = { $count ->
    [one] ۱ پیوند دعوت هنوز فعال است. هر کسی که آن را دارد بلافاصله پس از این می‌تواند دوباره بپیوندد. ابتدا آن را باطل کنید.
   *[other] { $count } پیوند دعوت هنوز فعال‌اند. هر کسی که یکی از آن‌ها را دارد بلافاصله پس از این می‌تواند دوباره بپیوندد. ابتدا آن‌ها را باطل کنید.
}
moderation-ban-title = مسدود کردن و چرخش
moderation-ban-text = { $count ->
    [one] { $count } عضو مسدود می‌شود و کلیدها بدون او چرخانده می‌شوند. او به فهرست مسدودشدگان اضافه می‌شود، هر نقشی از او گرفته می‌شود و تا رفع مسدودیت نمی‌تواند دوباره بپیوندد.
   *[other] { $count } عضو مسدود می‌شوند و کلیدها بدون آن‌ها چرخانده می‌شوند. آن‌ها به فهرست مسدودشدگان اضافه می‌شوند، هر نقشی از آن‌ها گرفته می‌شود و تا رفع مسدودیت نمی‌توانند دوباره بپیوندند.
}

## Progress and results

moderation-revoking = در حال ابطال پیوندهای دعوت…
moderation-revoked = { $count ->
    [one] { $count } پیوند دعوت باطل شد
   *[other] { $count } پیوند دعوت باطل شد
}
moderation-revoked-some = { $count } باطل شد، { $failed } ناموفق
moderation-revoke-failed = ابطال ممکن نشد
moderation-banning = در حال مسدود کردن { $count }…
moderation-removing-progress = در حال حذف { $done }/{ $total }
moderation-removing-percent = { $percent }٪ — تا پایان کار این را باز نگه دارید.
moderation-rotating = در حال چرخش کلیدها…
moderation-banned = { $count } مسدود و چرخانده شد.
moderation-removed = { $count } حذف و چرخانده شد.
moderation-removed-refused = { $count } حذف و چرخانده شد. { $refused } رد شد.
moderation-rotated = کلیدها چرخانده شدند.
moderation-ban-failed = مسدود کردن ممکن نشد
moderation-ban-unrotated = مسدود شد، اما کلیدها چرخانده نشدند
moderation-ban-unrotated-text = { $count ->
    [one] { $count } حساب مسدود شده و نمی‌تواند پیام بگذارد. هنوز کلید فعلی را دارد و تا چرخش بعدی می‌تواند بخواند. برای تکمیل از «چرخش کلیدها» استفاده کنید.
   *[other] { $count } حساب مسدود شده‌اند و نمی‌توانند پیام بگذارند. هنوز کلید فعلی را دارند و تا چرخش بعدی می‌توانند بخوانند. برای تکمیل از «چرخش کلیدها» استفاده کنید.
}
moderation-remove-failed = حذف کامل نشد
moderation-no-data = داده نظارتی نیست.
