### ur: machine-drafted, awaiting review by native speakers.
### ماڈریشن کنسول: اس کے اراکین، یلغار کی وارننگ، اور ہٹانے اور پابندی کی کارروائیاں۔

## Header and tabs

# Shown over the community's name, in capitals
moderation-title = ماڈریشن
# Stands in for a community with no name
moderation-unnamed = کمیونٹی
# $epoch is the community's key generation, a number.
moderation-epoch = دور { $epoch }
moderation-close = بند کریں
moderation-tab-members = اراکین
moderation-tab-policies = پالیسیاں
moderation-search = اراکین تلاش کریں...

## Lengths of time, written short: 5s, 3m, 2h, 4d, 1.5y

moderation-ago-unknown = نامعلوم
# $count is a number of seconds.
moderation-ago-seconds = { $count } سیکنڈ
# $count is a number of minutes.
moderation-ago-minutes = { $count } منٹ
# $count is a number of hours.
moderation-ago-hours = { $count } گھنٹے
# $count is a number of days.
moderation-ago-days = { $count } دن
# $count is a number of years, with one decimal place.
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } سال

## The raid warning

# $count is how many accounts look like raiders.
moderation-raid = { $count ->
    [one] یلغار: { $count } اکاؤنٹ نشان زد۔
   *[other] یلغار: { $count } اکاؤنٹس نشان زد۔
}
# $count is how many accounts posted the same thing, $sample the start of what they posted.
moderation-raid-cohort = { $count } نے “{ $sample }” پوسٹ کیا۔
# $count is how many joined, $span how close together, such as 3m.
moderation-raid-burst = { $count } ایک دوسرے کے { $span } کے اندر شامل ہوئے۔
moderation-raid-unticked = وہ بغیر نشان کے شروع ہوتے ہیں، یعنی وہی ہٹائے جا رہے ہیں۔
moderation-publishing = شائع ہو رہا ہے۔ مکمل ہونے تک اسے کھلا رکھیں۔

## Counts across the top, shown in capitals

moderation-stat-members = اراکین
moderation-stat-trusted = قابلِ اعتماد
moderation-stat-staff = عملہ
moderation-stat-flagged = نشان زد

## The member list

moderation-filter-all = سب
moderation-filter-removing = ہٹائے جا رہے
moderation-filter-staying = رہ رہے
moderation-kept-note = بطورِ ڈیفالٹ سب رکھے جاتے ہیں۔ اگلی تبدیلی پر کسی کو کاٹنے کے لیے اس کا نشان ہٹائیں۔
moderation-no-match = کوئی رکن نہیں ملا۔
# A member's protection, when the reason isn't given
moderation-protected = محفوظ
# Badges beside a member, shown in capitals
moderation-badge-owner = مالک
moderation-badge-you = آپ
moderation-badge-staff = عملہ
moderation-badge-regular = باقاعدہ
moderation-badge-check = جانچیں
# How long a member has been here. $age is short, such as 3d. The <b> part is emphasised.
moderation-meta-here = یہاں <b>{ $age }</b> سے
moderation-meta-age-unknown = مدت نامعلوم
# How many messages a member has sent. The <b> part is emphasised.
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> پیغام
   *[other] <b>{ $count }</b> پیغامات
}
# How many of a member's messages differ from each other. The <b> part is emphasised.
moderation-meta-distinct = <b>{ $count }</b> مختلف
# $label is the name of the invite link they joined through.
moderation-meta-via = { $label } کے ذریعے

## The footer

# $count is how many members stay. The <b> part is emphasised.
moderation-staying = <b>{ $count }</b> رہ رہے
# $count is how many members are being removed. The <b> part is emphasised.
moderation-removing = <b>{ $count }</b> ہٹائے جا رہے
# How full the banlist is. $count is how many are banned, $max the most it holds.
moderation-banlist = پابندی کی فہرست { $count }/{ $max }
# $count is how many live invite links there are.
moderation-revoke = { $count ->
    [one] { $count } دعوت منسوخ کریں
   *[other] { $count } دعوتیں منسوخ کریں
}
moderation-no-invites = کوئی دعوتی لنک نہیں
# $count is how many members are being removed.
moderation-remove-rotate = { $count } ہٹائیں اور کلیدیں بدلیں
moderation-rotate = کلیدیں بدلیں
# $count is how many members are being banned.
moderation-ban-rotate-count = { $count } پر پابندی لگائیں اور کلیدیں بدلیں
moderation-ban-rotate = پابندی لگائیں اور کلیدیں بدلیں
# $max is the most the banlist holds, $room how many places are left.
moderation-banlist-full = { $room ->
    [one] پابندی کی فہرست میں { $max } کی گنجائش ہے؛ صرف { $room } جگہ خالی ہے۔ اس کے بجائے کلیدیں بدلیں: اس کی کوئی حد نہیں۔
   *[other] پابندی کی فہرست میں { $max } کی گنجائش ہے؛ صرف { $room } جگہیں خالی ہیں۔ اس کے بجائے کلیدیں بدلیں: اس کی کوئی حد نہیں۔
}

## Confirming an action

moderation-revoke-title = ہر دعوتی لنک منسوخ کریں
# $count is how many public invite links there are.
moderation-revoke-text = { $count ->
    [one] عوامی دعوتی لنک ختم کریں؟ اسے رکھنے والا کوئی بھی اب شامل نہیں ہو سکے گا۔ موجودہ اراکین پر کوئی اثر نہیں پڑتا۔
   *[other] تمام { $count } عوامی دعوتی لنکس ختم کریں؟ انہیں رکھنے والا کوئی بھی اب شامل نہیں ہو سکے گا۔ موجودہ اراکین پر کوئی اثر نہیں پڑتا۔
}
moderation-remove-title = اراکین کو ہٹائیں اور کلیدیں بدلیں
# $count is how many members are removed, $kept how many remain.
moderation-remove-text = { $count ->
    [one] { $count } رکن کو کمیونٹی سے ہٹائیں، پھر نیا دور بنائیں جس کی پیروی صرف باقی { $kept } کر سکیں۔ وہ سب کی اراکین کی فہرست سے نکل جاتا ہے اور رسائی کھو دیتا ہے، پابندی لگائے بغیر۔
   *[other] { $count } اراکین کو کمیونٹی سے ہٹائیں، پھر نیا دور بنائیں جس کی پیروی صرف باقی { $kept } کر سکیں۔ وہ سب کی اراکین کی فہرست سے نکل جاتے ہیں اور رسائی کھو دیتے ہیں، پابندی لگائے بغیر۔
}
# $count is how many members are removed.
moderation-remove-slow = یہ ہر رکن کے لیے ایک ہٹانا شائع کرتا ہے، اس لیے { $count } میں کچھ وقت لگے گا۔
moderation-rotate-title = کلیدیں بدلیں
moderation-rotate-text = کمیونٹی میں اس وقت موجود سب کے لیے نیا دور بنائیں۔ اسے تب استعمال کریں جب کوئی دعوتی لنک لیک ہو گیا ہو لیکن اراکین سب اصلی ہوں۔
# $count is how many invite links still work.
moderation-links-live = { $count ->
    [one] 1 دعوتی لنک اب بھی فعال ہے۔ اسے رکھنے والا کوئی بھی اس کے فوراً بعد دوبارہ شامل ہو سکتا ہے۔ پہلے اسے منسوخ کریں۔
   *[other] { $count } دعوتی لنکس اب بھی فعال ہیں۔ انہیں رکھنے والا کوئی بھی اس کے فوراً بعد دوبارہ شامل ہو سکتا ہے۔ پہلے انہیں منسوخ کریں۔
}
moderation-ban-title = پابندی لگائیں اور کلیدیں بدلیں
# $count is how many members are banned.
moderation-ban-text = { $count ->
    [one] { $count } رکن پر پابندی لگائیں اور اس کے گرد کلیدیں بدلیں۔ وہ پابندی کی فہرست میں شامل ہو جاتا ہے، ہر رول سے محروم ہو جاتا ہے، اور پابندی ہٹنے تک دوبارہ شامل نہیں ہو سکتا۔
   *[other] { $count } اراکین پر پابندی لگائیں اور ان کے گرد کلیدیں بدلیں۔ وہ پابندی کی فہرست میں شامل ہو جاتے ہیں، ہر رول سے محروم ہو جاتے ہیں، اور پابندی ہٹنے تک دوبارہ شامل نہیں ہو سکتے۔
}

## Progress and results

moderation-revoking = دعوتی لنکس منسوخ ہو رہے ہیں…
# $count is how many links were revoked.
moderation-revoked = { $count ->
    [one] { $count } دعوتی لنک منسوخ ہوا
   *[other] { $count } دعوتی لنکس منسوخ ہوئے
}
# $count is how many were revoked, $failed how many couldn't be.
moderation-revoked-some = { $count } منسوخ ہوئے، { $failed } ناکام
moderation-revoke-failed = منسوخ نہیں ہو سکا
# $count is how many members are being banned.
moderation-banning = { $count } پر پابندی لگ رہی ہے…
# $done is how many have been removed so far, $total how many in all.
moderation-removing-progress = { $done }/{ $total } ہٹائے جا رہے ہیں
# $percent is how far it has got.
moderation-removing-percent = { $percent }% — مکمل ہونے تک اسے کھلا رکھیں۔
moderation-rotating = کلیدیں بدلی جا رہی ہیں…
# $count is how many members were banned.
moderation-banned = { $count } پر پابندی لگی اور کلیدیں بدل دی گئیں۔
# $count is how many members were removed.
moderation-removed = { $count } ہٹائے گئے اور کلیدیں بدل دی گئیں۔
# $count is how many members were removed, $refused how many refused it.
moderation-removed-refused = { $count } ہٹائے گئے اور کلیدیں بدل دی گئیں۔ { $refused } نے انکار کیا۔
moderation-rotated = کلیدیں بدل دی گئیں۔
moderation-ban-failed = پابندی نہیں لگ سکی
moderation-ban-unrotated = پابندی لگ گئی، لیکن کلیدیں نہیں بدلیں
# $count is how many were banned.
moderation-ban-unrotated-text = { $count ->
    [one] { $count } اکاؤنٹ پر پابندی ہے اور وہ پوسٹ نہیں کر سکتا۔ اس کے پاس اب بھی موجودہ کلید ہے اور وہ کلیدیں بدلنے تک پڑھ سکتا ہے۔ مکمل کرنے کے لیے کلیدیں بدلیں استعمال کریں۔
   *[other] { $count } اکاؤنٹس پر پابندی ہے اور وہ پوسٹ نہیں کر سکتے۔ ان کے پاس اب بھی موجودہ کلید ہے اور وہ کلیدیں بدلنے تک پڑھ سکتے ہیں۔ مکمل کرنے کے لیے کلیدیں بدلیں استعمال کریں۔
}
moderation-remove-failed = ہٹانا مکمل نہیں ہو سکا
moderation-no-data = ماڈریشن کا کوئی ڈیٹا نہیں۔
