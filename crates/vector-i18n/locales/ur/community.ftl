### ur: machine-drafted, awaiting review by native speakers.
### کمیونٹی کا اپنا منظر: اس کا بینر، چینل کی فہرست اور اراکین کی فہرست۔

community-hide-banner = بینر چھپائیں
community-show-banner = بینر دکھائیں

## The community's menu

community-invite = لوگوں کو مدعو کریں
community-nickname = نک نیم بدلیں
community-settings = کمیونٹی کی ترتیبات
community-moderation = ماڈریشن
# Beside Moderation during a raid. $count is how many members are flagged.
community-flagged = { $count } مشکوک
community-delete = کمیونٹی حذف کریں
community-leave = کمیونٹی چھوڑیں

## A channel's or category's menu

channel-menu-delete = چینل حذف کریں
channel-menu-edit-category = زمرے میں ترمیم کریں
channel-menu-delete-category = زمرہ حذف کریں

## Leaving or deleting a community

community-delete-title = یہ کمیونٹی حذف کریں؟
# <b> is bold, <br> a line break. $name is the community's name.
community-delete-text = اس سے ”<b>{ $name }</b>“ آپ سمیت سب کے لیے ہمیشہ کے لیے ختم ہو جائے گی۔ کوئی نیا پیغام نہیں بھیج سکے گا اور نہ کوئی واپس آ سکے گا۔ لوگ اپنے پرانے پیغامات پھر بھی حذف کر سکیں گے۔ یہ واپس نہیں ہو سکتا۔<br><br>تصدیق کے لیے کمیونٹی کا نام لکھیں:
# <b> is bold. $name is the community's name.
community-leave-text = ”<b>{ $name }</b>“ چھوڑیں؟ واپس آنے کے لیے نئی دعوت چاہیے ہوگی۔

## A member posting without a membership on record, on clicking their mark

community-departed-title = جا چکا رکن
community-departed-text = یہ جا چکے ہیں یا نکالے گئے تھے، مگر اب بھی لکھ رہے ہیں۔ یہ مشکوک ہو سکتا ہے، نظر رکھیں۔
community-unannounced-title = چپکے سے آیا رکن
community-unannounced-text = یہ لکھ رہے ہیں مگر ان کے شامل ہونے کی کوئی اطلاع نہیں آئی۔ یہ مشکوک ہو سکتا ہے، نظر رکھیں۔

# A private channel whose name this device can't read.
community-private-channel = نجی چینل
# The community name field's and description field's placeholders.
community-name-placeholder = کمیونٹی کا نام
community-description-placeholder = لوگوں کو بتائیں کہ یہاں کس لیے جمع ہیں

## Setting a nickname in a community

community-nickname-title = نک نیم بدلیں
# $name is the member's name.
community-nickname-title-other = { $name } کا نک نیم بدلیں
community-nickname-placeholder = نک نیم
community-nickname-text-mine = یہ کمیونٹی میں سب کو نظر آتا ہے۔ اپنا اصل نام رکھنا ہو تو خالی چھوڑ دیں۔
community-nickname-text-theirs = یہ کمیونٹی میں سب کو نظر آتا ہے۔ ان کا اصل نام رکھنا ہو تو خالی چھوڑ دیں۔
community-nickname-failed = نک نیم نہیں لگ سکا

## Joining

community-invalid-invite = دعوت کام نہیں کر رہی
community-invalid-invite-text = یہ دعوتی لنک نہیں کھل سکا۔
# $error is why, as the relays gave it.
community-invalid-invite-why = یہ دعوتی لنک نہیں کھل سکا۔

    { $error }
community-invite-loading = کمیونٹی کی دعوت لوڈ ہو رہی ہے…
# $name is the community's name.
community-join-title = { $name } میں شامل ہوں؟
# $name is the community's name.
community-join-text = آپ کو { $name } میں شامل ہونے کی دعوت دی گئی ہے۔
# $name is the community's name.
community-joining = { $name } میں شامل ہو رہے ہیں…
community-join-failed = شامل نہیں ہو سکے
community-join-refused = شامل نہیں ہو سکے
community-removed-by-admin = ایک ایڈمن نے آپ کو اس کمیونٹی سے نکال دیا
community-move-failed = جگہ نہیں بدلی جا سکی

## Opening a go link

go-broken = لنک کام نہیں کر رہا
go-not-member = آپ اس کمیونٹی میں نہیں ہیں
go-channel-unavailable = وہ چینل آپ کے لیے نہیں ہے
go-message-deleted = وہ پیغام حذف کر دیا گیا
go-message-not-yet = وہ پیغام ابھی اس ڈیوائس پر نہیں آیا
go-message-missing = وہ پیغام اس ڈیوائس پر نہیں ہے

## A channel row's buttons, and the header's

community-channel-invite = لوگوں کو مدعو کریں
community-channel-edit = چینل میں ترمیم کریں
community-channel-chat = چیٹ کھولیں
# $category is the category's name.
community-add-channel-to = { $category } میں چینل شامل کریں
community-chat-options = چیٹ کے اختیارات
community-details-hide = تفصیلات چھپائیں
community-details-show = تفصیلات دکھائیں
# $count is how many members the community has.
community-member-count = { $count ->
    [one] { $count } رکن
   *[other] { $count } اراکین
}

## A quiet hint at the top or bottom edge of the channel list.

community-unread-messages = نہ پڑھے پیغامات
# Shown instead when one of those channels mentions you.
community-unread-mentions = نہ پڑھے مینشنز

community-no-access-title = ابھی رسائی نہیں ہے
community-no-access-text = آپ کو یہاں ابھی کوئی چینل نظر نہیں آ رہا۔ انہیں کھولنے والا رول ملنے پر وہ دکھائی دیں گے۔
community-keys-wait-title = آپ کے چینل ان لاک ہو رہے ہیں
community-keys-wait-text = آپ کو اندر آنے دیا گیا ہے۔ چینلز کی کلیدیں اس ڈیوائس پر پہنچتے ہی وہ دکھائی دیں گے۔
community-no-channels-title = ابھی کوئی چینل نہیں
community-no-channels-wait = اس کمیونٹی میں کوئی چینل نہیں۔ کوئی شامل کرے گا تو یہاں نظر آئے گا۔
community-no-channels-create = پہلا چینل بنائیں تاکہ لوگوں کو بات کرنے کی جگہ ملے۔

## The member list. Section headings are shown in capitals.

community-section-admin = ایڈمن
community-section-members = اراکین
community-owner = مالک
community-bot = بوٹ
community-departed = جانے کے بعد لکھ رہے ہیں
community-unannounced = شامل ہونے کی اطلاع نہیں آئی
community-members-loading = اراکین لوڈ ہو رہے ہیں…
community-members-quiet = ابھی کسی نے کچھ نہیں لکھا۔ جو لکھے گا وہ یہاں نظر آئے گا۔
community-members-no-matches = کچھ نہیں ملا۔

## An invite to a community

community-invite-card = کمیونٹی کی دعوت
community-invite-accept = دعوت قبول کریں
community-invite-decline = دعوت مسترد کریں
community-invite-from = بھیجنے والا
community-invite-owner = مالک
community-invite-sent = بھیجی گئی
community-invite-received = موصول ہوئی
community-invite-expires = میعاد
community-invite-accept-short = قبول کریں
community-invite-decline-short = مسترد کریں

## Why a community step failed

community-not-found = کمیونٹی نہیں ملی
community-unknown-channel = نامعلوم کمیونٹی چینل
community-channel-not-found = کمیونٹی میں چینل نہیں ملا
community-channel-needs-name = چینل کا نام ہونا ضروری ہے
community-no-relays = کمیونٹی رکھنے کے لیے کوئی ریلے نہیں ملا
community-no-media-servers = آپ نے کوئی Blossom سرور شامل نہیں کیا۔
community-first-channel = کمیونٹی کا پہلا چینل حذف نہیں ہو سکتا
community-empty-attachment = خالی اٹیچمنٹ
# $error is why.
community-signer-unavailable = سائنر ایپ سے رابطہ نہیں ہو سکا: { $error }
# $error is why.
community-upload-failed = اپ لوڈ نہیں ہو سکا: { $error }
