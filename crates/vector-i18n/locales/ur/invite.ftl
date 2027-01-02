### ur: machine-drafted, awaiting review by native speakers.
### لوگوں کو کمیونٹی میں مدعو کرنا: اس کے لنکس، اور اسے نجی بنانا۔

## Naming a new invite link

invite-label-title = اس لنک کا نام رکھیں
invite-label-text = ضروری نہیں۔ نام سے پتہ چلتا ہے کہ لوگ کس لنک سے آ رہے ہیں (جیسے ”Reddit” یا “Twitter“)۔ چاہیں تو خالی چھوڑ دیں۔
invite-label-create = لنک بنائیں
invite-label-placeholder = نام (ضروری نہیں)

## Progress

invite-creating = لنک بن رہا ہے...
invite-revoking = منسوخ ہو رہا ہے…
invite-privatizing = کمیونٹی نجی ہو رہی ہے
invite-privatized = کمیونٹی اب نجی ہے
invite-privatize-failed = نجی نہیں ہو سکی

## Making a community public or private through its links

invite-public-title = کمیونٹی عوامی کریں؟
# <b> is bold.
invite-public-text = دعوتی لنک بناتے ہی یہ کمیونٹی <b>عوامی</b> ہو جائے گی: جس کے پاس لنک ہو وہ شامل ہو سکے گا۔ سب لنک منسوخ کر کے اسے پھر نجی کیا جا سکتا ہے۔
invite-public-confirm = عوامی کریں
invite-private-title = کمیونٹی نجی کریں؟
# <b> is bold.
invite-private-text = آخری دعوتی لنک منسوخ ہوتے ہی یہ کمیونٹی پھر <b>نجی</b> ہو جائے گی۔ اس میں چند سیکنڈ لگ سکتے ہیں۔
invite-private-confirm = نجی کریں

## Inviting people directly

# $count is how many people are being invited.
invite-sending = { $count ->
    [one] { $count } شخص کو دعوت جا رہی ہے…
   *[other] { $count } لوگوں کو دعوت جا رہی ہے…
}
# $count is how many people were invited.
invite-sent = { $count ->
    [one] { $count } شخص کو دعوت بھیج دی!
   *[other] { $count } لوگوں کو دعوت بھیج دی!
}
# $ok is how many invites went out and $failed how many didn't.
invite-partial = { $ok } کو دعوت بھیج دی، { $failed } کو نہیں جا سکی۔

## A community link's visibility tag. Shown in capitals.

invite-public = عوامی
invite-private = نجی

## The invite screen

invite-public-tip = جس کے پاس لنک ہو وہ شامل ہو سکتا ہے
invite-private-tip = صرف دعوت پر، کوئی عوامی لنک نہیں
# $count is how many invite links other members made.
invite-view-others = { $count ->
    [one] { $count } اور دعوت دیکھیں
   *[other] { $count } اور دعوتیں دیکھیں
}
# $name made $count invite links that still work.
invite-member-links = { $count ->
    [one] { $name } کا { $count } دعوتی لنک چل رہا ہے
   *[other] { $name } کے { $count } دعوتی لنکس چل رہے ہیں
}
invite-none-yet = ابھی کوئی لنک نہیں۔ لوگوں کو بلانے کے لیے ایک بنائیں۔
invite-none-own = ابھی آپ کا اپنا کوئی لنک نہیں۔ لوگوں کو بلانے کے لیے ایک بنائیں۔
invite-links-title = دعوتی لنکس
invite-links-text = جس کے پاس لنک ہو وہ شامل ہو سکتا ہے۔ کمیونٹی پھر نجی کرنی ہو تو سب لنک منسوخ کریں۔
# A link with no label. $tail is the end of its code.
invite-link-unlabelled = دعوت · { $tail }
# $count is how many people joined through the link.
invite-link-joins = { $count ->
    [one] اس لنک سے { $count } رکن شامل ہوا
   *[other] اس لنک سے { $count } اراکین شامل ہوئے
}
invite-copy-link = لنک کاپی کریں
invite-revoke-link = لنک منسوخ کریں
invite-creating-short = بن رہا ہے…
invite-create-link = دعوتی لنک بنائیں
# $name is the community's name.
invite-title = { $name } میں مدعو کریں
invite-lead = لوگوں کو اپنی کمیونٹی میں لائیں۔
invite-direct-title = سیدھی دعوت
invite-direct-text = جنہیں بلانا ہے انہیں منتخب کریں، یا کسی نئے شخص کا npub پیسٹ کریں۔
# $count is how many contacts are picked.
invite-send = { $count } کو بلائیں
invite-done = ہو گیا
