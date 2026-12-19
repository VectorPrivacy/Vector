### ur: machine-drafted, awaiting review by native speakers.
### لوگوں کو کمیونٹی میں مدعو کرنا: اس کے لنکس، اور اسے نجی بنانا۔

## Naming a new invite link

invite-label-title = اس لنک کو لیبل دیں
invite-label-text = اختیاری۔ لیبل سے آپ دیکھ سکتے ہیں کہ لوگ کس لنک سے شامل ہوتے ہیں (مثلاً "Reddit"، "Twitter")۔ چھوڑنے کے لیے خالی رکھیں۔
invite-label-create = لنک بنائیں
invite-label-placeholder = لیبل (اختیاری)

## Progress

invite-creating = لنک بن رہا ہے...
invite-revoking = منسوخ ہو رہا ہے…
invite-privatizing = کمیونٹی نجی بن رہی ہے
invite-privatized = کمیونٹی اب نجی ہے
invite-privatize-failed = نجی نہیں بنائی جا سکی

## Making a community public or private through its links

invite-public-title = کمیونٹی عوامی بنائیں؟
# <b> is bold.
invite-public-text = دعوتی لنک بنانے سے یہ کمیونٹی <b>عوامی</b> ہو جاتی ہے: لنک رکھنے والا کوئی بھی شامل ہو سکتا ہے۔ ہر لنک منسوخ کر کے آپ اسے دوبارہ نجی بنا سکتے ہیں۔
invite-public-confirm = عوامی بنائیں
invite-private-title = کمیونٹی نجی بنائیں؟
# <b> is bold.
invite-private-text = آخری دعوتی لنک منسوخ کرنے سے یہ کمیونٹی دوبارہ <b>نجی</b> ہو جاتی ہے۔ اس میں چند سیکنڈ لگ سکتے ہیں۔
invite-private-confirm = نجی بنائیں

## Inviting people directly

# $count is how many people are being invited.
invite-sending = { $count ->
    [one] { $count } شخص کو مدعو کیا جا رہا ہے…
   *[other] { $count } افراد کو مدعو کیا جا رہا ہے…
}
# $count is how many people were invited.
invite-sent = { $count ->
    [one] { $count } شخص کو مدعو کر دیا!
   *[other] { $count } افراد کو مدعو کر دیا!
}
# $ok is how many invites went out and $failed how many didn't.
invite-partial = { $ok } کو مدعو کیا، { $failed } ناکام۔

## A community link's visibility tag. Shown in capitals.

invite-public = عوامی
invite-private = نجی

## The invite screen

invite-public-tip = لنک رکھنے والا کوئی بھی شامل ہو سکتا ہے
invite-private-tip = صرف دعوت سے — کوئی عوامی لنک نہیں
# $count is how many invite links other members made.
invite-view-others = { $count ->
    [one] { $count } دوسری دعوت دیکھیں
   *[other] { $count } دوسری دعوتیں دیکھیں
}
# $name made $count invite links that still work.
invite-member-links = { $count ->
    [one] { $name } کا { $count } فعال دعوتی لنک ہے
   *[other] { $name } کے { $count } فعال دعوتی لنکس ہیں
}
invite-none-yet = ابھی کوئی فعال لنک نہیں۔ مدعو کرنا شروع کرنے کے لیے ایک بنائیں۔
invite-none-own = آپ کا ابھی کوئی اپنا لنک نہیں۔ مدعو کرنا شروع کرنے کے لیے ایک بنائیں۔
invite-links-title = دعوتی لنکس
invite-links-text = لنک رکھنے والا کوئی بھی شامل ہو سکتا ہے۔ دوبارہ نجی ہونے کے لیے ہر لنک منسوخ کریں۔
# A link with no label. $tail is the end of its code.
invite-link-unlabelled = دعوت · { $tail }
# $count is how many people joined through the link.
invite-link-joins = { $count ->
    [one] { $count } رکن اس لنک سے شامل ہوا
   *[other] { $count } اراکین اس لنک سے شامل ہوئے
}
invite-copy-link = لنک کاپی کریں
invite-revoke-link = لنک منسوخ کریں
invite-creating-short = بن رہا ہے…
invite-create-link = دعوتی لنک بنائیں
# $name is the community's name.
invite-title = { $name } میں مدعو کریں
invite-lead = لوگوں کو اپنی کمیونٹی میں لائیں۔
invite-direct-title = براہِ راست دعوتیں
invite-direct-text = مدعو کرنے کے لیے رابطے چنیں، یا نئے شخص کو شامل کرنے کے لیے npub پیسٹ کریں۔
# $count is how many contacts are picked.
invite-send = { $count } کو مدعو کریں
invite-done = مکمل
