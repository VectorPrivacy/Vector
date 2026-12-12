### ur: machine-drafted, awaiting review by native speakers.
### کمیونٹی بنائیں: نام، رسائی اور دعوت کا رہنما عمل۔

## The steps along the top

create-community-step-name = نام
create-community-step-access = رسائی
create-community-step-invite = دعوت

## Each step's title and lead line

create-community-name-title = اپنی کمیونٹی کا نام رکھیں
    .lead = ایک نام چنیں اور چاہیں تو ایک آئیکن بھی۔ آپ دونوں بعد میں بدل سکتے ہیں۔
create-community-access-title = کون شامل ہو سکتا ہے؟
    .lead = آپ اسے بعد میں لوگوں کو مدعو کریں سے بدل سکتے ہیں۔
# The last step of a public community: it has a link to share.
create-community-share-title = اپنا دعوتی لنک شیئر کریں
    .lead = آپ کی کمیونٹی چل پڑی ہے۔ یہ لنک وہاں بھیجیں جہاں آپ کے لوگ ہیں۔
# The last step of a private community: picking people to invite.
create-community-invite-title = اپنے دوستوں کو مدعو کریں
    .lead = صرف وہی لوگ شامل ہو سکتے ہیں جنہیں آپ مدعو کریں۔ ابھی کچھ چنیں، یا بعد میں مدعو کریں۔

## The form

create-community-icon = کمیونٹی آئیکن چنیں
create-community-private = نجی
    .desc = صرف اراکین دوسرے لوگوں کو اندر مدعو کر سکتے ہیں۔
create-community-public = عوامی
    .desc = دعوتی لنک رکھنے والا کوئی بھی شامل ہو سکتا ہے۔ آپ کو فوراً شیئر کرنے کے لیے ایک ملے گا۔

## A public community's invite link. Headings are shown in capitals.

create-community-link = دعوتی لنک
create-community-link-enlarge = QR کوڈ بڑا کریں
# $error says what went wrong.
create-community-link-failed = لنک نہیں بن سکا۔ { $error }
create-community-link-preparing = تیار ہو رہا ہے
create-community-link-retry = دوبارہ کوشش کریں
create-community-link-copy = لنک کاپی کریں
create-community-link-copied = کاپی ہو گیا
create-community-link-qr = QR دکھائیں
create-community-link-note = آپ مزید لنکس بنا سکتے ہیں، یا اسے کسی بھی وقت لوگوں کو مدعو کریں میں بند کر سکتے ہیں۔

## Buttons

create-community-next = آگے
create-community-back = پیچھے
create-community-create = کمیونٹی بنائیں
create-community-open = کمیونٹی کھولیں
# $count is how many people are picked; with none, the button reads create-community-invite-none.
create-community-invite = { $count } کو مدعو کریں
create-community-invite-none = مدعو کریں
create-community-skip = ابھی چھوڑیں

## While it's made

create-community-name-placeholder = کمیونٹی کا نام
create-community-friends-search = دوست تلاش کریں، یا npub پیسٹ کریں
create-community-link-making = آپ کا لنک بن رہا ہے
create-community-link-ready = دعوتی لنک لوگوں کو مدعو کریں میں تیار ہے
create-community-stage-creating = آپ کی کمیونٹی بن رہی ہے
create-community-stage-online = اسے آن لائن کیا جا رہا ہے
create-community-stage-owner = آپ کو مالک بنایا جا رہا ہے
create-community-stage-done = تقریباً مکمل
create-community-failed = کمیونٹی بنانے میں ناکامی
create-community-avatar-failed = کمیونٹی بن گئی، لیکن اوتار اپ لوڈ نہیں ہو سکا
# $done is which invite is going out and $total how many there are.
create-community-inviting = { $total } میں سے { $done } کو مدعو کیا جا رہا ہے
create-community-invites-failed = دعوتیں ناکام
create-community-invites-sent = دعوتیں بھیج دی گئیں
# $count is how many invites didn't go out.
create-community-invites-some-failed = { $count ->
    [one] { $count } دعوت بھیجنے میں ناکام
   *[other] { $count } دعوتیں بھیجنے میں ناکام
}
