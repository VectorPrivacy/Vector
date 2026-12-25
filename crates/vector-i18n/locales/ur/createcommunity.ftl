### ur: machine-drafted, awaiting review by native speakers.
### کمیونٹی بنائیں: نام، رسائی اور دعوت کا رہنما عمل۔

## The steps along the top

create-community-step-name = نام
create-community-step-access = رسائی
create-community-step-invite = دعوت

## Each step's title and lead line

create-community-name-title = اپنی کمیونٹی کا نام رکھیں
    .lead = نام رکھیں، اور چاہیں تو آئیکن بھی۔ دونوں بعد میں بدلے جا سکتے ہیں۔
create-community-access-title = کون شامل ہو سکتا ہے؟
    .lead = بعد میں یہ ”لوگوں کو مدعو کریں“ میں جا کر بدلا جا سکتا ہے۔
# The last step of a public community: it has a link to share.
create-community-share-title = دعوتی لنک شیئر کریں
    .lead = آپ کی کمیونٹی تیار ہے۔ یہ لنک اپنے لوگوں کو بھیجیں۔
# The last step of a private community: picking people to invite.
create-community-invite-title = اپنے دوستوں کو مدعو کریں
    .lead = صرف وہی آ سکتے ہیں جنہیں آپ بلائیں۔ ابھی منتخب کر لیں، یا بعد میں بلا لیں۔

## The form

create-community-icon = کمیونٹی آئیکن منتخب کریں
create-community-private = نجی
    .desc = نئے لوگوں کو صرف اراکین بلا سکتے ہیں۔
create-community-public = عوامی
    .desc = جس کے پاس بھی دعوتی لنک ہو وہ شامل ہو سکتا ہے۔ لنک آپ کو ابھی مل جائے گا۔

## A public community's invite link. Headings are shown in capitals.

create-community-link = دعوتی لنک
create-community-link-enlarge = QR کوڈ بڑا کر کے دیکھیں
# $error says what went wrong.
create-community-link-failed = لنک نہیں بن سکا۔ { $error }
create-community-link-preparing = تیاری ہو رہی ہے
create-community-link-retry = دوبارہ کوشش کریں
create-community-link-copy = لنک کاپی کریں
create-community-link-copied = کاپی ہو گیا
create-community-link-qr = QR دکھائیں
create-community-link-note = اور لنک بنانے یا اسے بند کرنے کے لیے کسی بھی وقت ”لوگوں کو مدعو کریں“ میں جائیں۔

## Buttons

create-community-next = آگے
create-community-back = پیچھے
create-community-create = کمیونٹی بنائیں
create-community-open = کمیونٹی کھولیں
# $count is how many people are picked; with none, the button reads create-community-invite-none.
create-community-invite = { $count } کو بلائیں
create-community-invite-none = مدعو کریں
create-community-skip = ابھی رہنے دیں

## While it's made

create-community-name-placeholder = کمیونٹی کا نام
create-community-friends-search = دوست تلاش کریں یا npub پیسٹ کریں
create-community-link-making = آپ کا لنک بن رہا ہے
create-community-link-ready = دعوتی لنک ”لوگوں کو مدعو کریں“ میں تیار ہے
create-community-stage-creating = آپ کی کمیونٹی بن رہی ہے
create-community-stage-online = اسے آن لائن کیا جا رہا ہے
create-community-stage-owner = آپ کو مالک بنایا جا رہا ہے
create-community-stage-done = بس ہو گیا
create-community-failed = کمیونٹی نہیں بن سکی
create-community-avatar-failed = کمیونٹی بن گئی، مگر تصویر اپ لوڈ نہیں ہو سکی
# $done is which invite is going out and $total how many there are.
create-community-inviting = دعوتیں جا رہی ہیں: { $total } میں سے { $done }
create-community-invites-failed = دعوتیں نہیں جا سکیں
create-community-invites-sent = دعوتیں بھیج دی گئیں
# $count is how many invites didn't go out.
create-community-invites-some-failed = { $count ->
    [one] { $count } دعوت نہیں جا سکی
   *[other] { $count } دعوتیں نہیں جا سکیں
}
