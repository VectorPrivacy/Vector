### ur: machine-drafted, awaiting review by native speakers.
### ماڈریشن کنسول: اس کے اراکین، یلغار کی وارننگ، اور ہٹانے اور پابندی کی کارروائیاں۔

## Header and tabs

# Shown over the community's name, in capitals
moderation-title = ماڈریشن
# Stands in for a community with no name
moderation-unnamed = کمیونٹی
# $epoch is the community's key generation, a number.
moderation-epoch = کلید نمبر { $epoch }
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
    [one] یلغار: { $count } مشکوک اکاؤنٹ۔
   *[other] یلغار: { $count } مشکوک اکاؤنٹس۔
}
# $count is how many accounts posted the same thing, $sample the start of what they posted.
moderation-raid-cohort = { $count } نے لکھا: ”{ $sample }“
# $count is how many joined, $span how close together, such as 3m.
moderation-raid-burst = { $count } لوگ { $span } کے اندر اندر شامل ہوئے۔
moderation-raid-unticked = ان پر پہلے سے نشان نہیں لگا، یعنی یہی نکالے جائیں گے۔
moderation-publishing = بھیجا جا رہا ہے۔ پورا ہونے تک اسے کھلا رکھیں۔

## Counts across the top, shown in capitals

moderation-stat-members = اراکین
moderation-stat-trusted = بھروسے والے
moderation-stat-staff = ٹیم
moderation-stat-flagged = مشکوک

## The member list

moderation-filter-all = سب
moderation-filter-removing = نکل رہے ہیں
moderation-filter-staying = رہیں گے
moderation-kept-note = شروع میں سب رکھے جاتے ہیں۔ اگلی بار کلیدیں بدلتے وقت جسے نکالنا ہو، اس کا نشان ہٹا دیں۔
moderation-no-match = کوئی رکن نہیں ملا۔
# A member's protection, when the reason isn't given
moderation-protected = محفوظ
# Badges beside a member, shown in capitals
moderation-badge-owner = مالک
moderation-badge-you = آپ
moderation-badge-staff = ٹیم
moderation-badge-regular = پرانا رکن
moderation-badge-check = دیکھ لیں
# How long a member has been here. $age is short, such as 3d. The <b> part is emphasised.
moderation-meta-here = <b>{ $age }</b> سے یہاں
moderation-meta-age-unknown = معلوم نہیں کب سے
# How many messages a member has sent. The <b> part is emphasised.
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> پیغام
   *[other] <b>{ $count }</b> پیغامات
}
# How many of a member's messages differ from each other. The <b> part is emphasised.
moderation-meta-distinct = <b>{ $count }</b> الگ الگ
# $label is the name of the invite link they joined through.
moderation-meta-via = { $label } سے آیا

## The footer

# $count is how many members stay. The <b> part is emphasised.
moderation-staying = <b>{ $count }</b> رہیں گے
# $count is how many members are being removed. The <b> part is emphasised.
moderation-removing = <b>{ $count }</b> نکلیں گے
# How full the banlist is. $count is how many are banned, $max the most it holds.
moderation-banlist = پابندیاں { $count }/{ $max }
# $count is how many live invite links there are.
moderation-revoke = { $count ->
    [one] { $count } دعوت منسوخ کریں
   *[other] { $count } دعوتیں منسوخ کریں
}
moderation-no-invites = کوئی دعوتی لنک نہیں
# $count is how many members are being removed.
moderation-remove-rotate = { $count } کو نکالیں اور کلیدیں بدلیں
moderation-rotate = کلیدیں بدلیں
# $count is how many members are being banned.
moderation-ban-rotate-count = { $count } پر پابندی لگائیں اور کلیدیں بدلیں
moderation-ban-rotate = پابندی لگائیں اور کلیدیں بدلیں
# $max is the most the banlist holds, $room how many places are left.
moderation-banlist-full = { $room ->
    [one] پابندی کی فہرست میں { $max } لوگ آ سکتے ہیں؛ بس { $room } جگہ باقی ہے۔ اس کے بجائے کلیدیں بدلیں: اس کی کوئی حد نہیں۔
   *[other] پابندی کی فہرست میں { $max } لوگ آ سکتے ہیں؛ بس { $room } جگہیں باقی ہیں۔ اس کے بجائے کلیدیں بدلیں: اس کی کوئی حد نہیں۔
}

## Confirming an action

moderation-revoke-title = سب دعوتی لنک منسوخ کریں
# $count is how many public invite links there are.
moderation-revoke-text = { $count ->
    [one] عوامی دعوتی لنک بند کریں؟ اس لنک سے اب کوئی شامل نہیں ہو سکے گا۔ موجودہ اراکین پر کوئی اثر نہیں پڑے گا۔
   *[other] سب { $count } عوامی دعوتی لنک بند کریں؟ ان سے اب کوئی شامل نہیں ہو سکے گا۔ موجودہ اراکین پر کوئی اثر نہیں پڑے گا۔
}
moderation-remove-title = اراکین کو نکالیں اور کلیدیں بدلیں
# $count is how many members are removed, $kept how many remain.
moderation-remove-text = { $count ->
    [one] { $count } رکن کمیونٹی سے نکل جائے گا اور نئی کلیدیں صرف باقی { $kept } کو ملیں گی۔ وہ سب کی فہرست سے ہٹ جائے گا اور کچھ نہیں پڑھ سکے گا، مگر اس پر پابندی نہیں لگے گی۔
   *[other] { $count } اراکین کمیونٹی سے نکل جائیں گے اور نئی کلیدیں صرف باقی { $kept } کو ملیں گی۔ وہ سب کی فہرست سے ہٹ جائیں گے اور کچھ نہیں پڑھ سکیں گے، مگر ان پر پابندی نہیں لگے گی۔
}
# $count is how many members are removed.
moderation-remove-slow = ہر رکن کو الگ الگ نکالنا ہوتا ہے، اس لیے { $count } میں کچھ دیر لگے گی۔
moderation-rotate-title = کلیدیں بدلیں
moderation-rotate-text = کمیونٹی میں موجود سب لوگوں کو نئی کلیدیں ملیں گی۔ یہ تب کریں جب دعوتی لنک باہر نکل گیا ہو مگر اراکین سب اصلی ہوں۔
# $count is how many invite links still work.
moderation-links-live = { $count ->
    [one] 1 دعوتی لنک ابھی چل رہا ہے۔ اس کے بعد بھی کوئی اس لنک سے فوراً واپس آ سکتا ہے۔ پہلے اسے منسوخ کریں۔
   *[other] { $count } دعوتی لنک ابھی چل رہے ہیں۔ اس کے بعد بھی کوئی ان سے فوراً واپس آ سکتا ہے۔ پہلے انہیں منسوخ کریں۔
}
moderation-ban-title = پابندی لگائیں اور کلیدیں بدلیں
# $count is how many members are banned.
moderation-ban-text = { $count ->
    [one] { $count } رکن پر پابندی لگے گی اور باقی سب کو نئی کلیدیں ملیں گی۔ اس کے رولز ختم ہو جائیں گے اور پابندی ہٹنے تک وہ واپس نہیں آ سکے گا۔
   *[other] { $count } اراکین پر پابندی لگے گی اور باقی سب کو نئی کلیدیں ملیں گی۔ ان کے رولز ختم ہو جائیں گے اور پابندی ہٹنے تک وہ واپس نہیں آ سکیں گے۔
}

## Progress and results

moderation-revoking = دعوتی لنکس منسوخ ہو رہے ہیں…
# $count is how many links were revoked.
moderation-revoked = { $count ->
    [one] { $count } دعوتی لنک منسوخ ہوا
   *[other] { $count } دعوتی لنکس منسوخ ہوئے
}
# $count is how many were revoked, $failed how many couldn't be.
moderation-revoked-some = { $count } منسوخ ہو گئے، { $failed } نہیں ہو سکے
moderation-revoke-failed = منسوخ نہیں ہو سکا
# $count is how many members are being banned.
moderation-banning = { $count } پر پابندی لگ رہی ہے…
# $done is how many have been removed so far, $total how many in all.
moderation-removing-progress = نکالے جا رہے ہیں: { $done }/{ $total }
# $percent is how far it has got.
moderation-removing-percent = { $percent }%۔ پورا ہونے تک اسے کھلا رکھیں۔
moderation-rotating = کلیدیں بدلی جا رہی ہیں…
# $count is how many members were banned.
moderation-banned = { $count } پر پابندی لگ گئی اور کلیدیں بدل گئیں۔
# $count is how many members were removed.
moderation-removed = { $count } نکال دیے گئے اور کلیدیں بدل گئیں۔
# $count is how many members were removed, $refused how many refused it.
moderation-removed-refused = { $count } نکال دیے گئے اور کلیدیں بدل گئیں۔ { $refused } نہیں نکالے جا سکے۔
moderation-rotated = کلیدیں بدل گئیں۔
moderation-ban-failed = پابندی نہیں لگ سکی
moderation-ban-unrotated = پابندی لگ گئی، مگر کلیدیں نہیں بدلیں
# $count is how many were banned.
moderation-ban-unrotated-text = { $count ->
    [one] { $count } اکاؤنٹ پر پابندی ہے اور وہ کچھ نہیں لکھ سکتا۔ مگر اس کے پاس ابھی کی کلید ہے، اس لیے کلیدیں بدلنے تک وہ سب کچھ پڑھ سکتا ہے۔ کام پورا کرنے کے لیے ”کلیدیں بدلیں“ دبائیں۔
   *[other] { $count } اکاؤنٹس پر پابندی ہے اور وہ کچھ نہیں لکھ سکتے۔ مگر ان کے پاس ابھی کی کلید ہے، اس لیے کلیدیں بدلنے تک وہ سب کچھ پڑھ سکتے ہیں۔ کام پورا کرنے کے لیے ”کلیدیں بدلیں“ دبائیں۔
}
moderation-remove-failed = نکالنے کا کام پورا نہیں ہو سکا
moderation-no-data = ابھی دیکھنے کو کچھ نہیں۔
