### ur: machine-drafted, awaiting review by native speakers.
### کمیونٹی کا اپنا منظر: اس کا بینر، چینل کی فہرست اور اراکین کی فہرست۔

community-hide-banner = بینر چھپائیں
community-show-banner = بینر دکھائیں

## The community's menu

community-invite = لوگوں کو مدعو کریں
community-nickname = عرف بدلیں
community-settings = کمیونٹی کی ترتیبات
community-moderation = ماڈریشن
# Beside Moderation during a raid. $count is how many members are flagged.
community-flagged = { $count } نشان زد
community-delete = کمیونٹی حذف کریں
community-leave = کمیونٹی چھوڑیں

## A channel's or category's menu

channel-menu-delete = چینل حذف کریں
channel-menu-edit-category = زمرہ ترمیم کریں
channel-menu-delete-category = زمرہ حذف کریں

## Leaving or deleting a community

community-delete-title = یہ کمیونٹی حذف کریں؟
# <b> is bold, <br> a line break. $name is the community's name.
community-delete-text = یہ "<b>{ $name }</b>" کو آپ سمیت سب کے لیے ہمیشہ کے لیے ختم کر دے گا۔ کوئی نیا پیغام نہیں بھیجا جا سکے گا اور کوئی دوبارہ شامل نہیں ہو سکے گا۔ لوگ اب بھی اپنے پرانے پیغامات حذف کر سکتے ہیں۔ یہ واپس نہیں ہو سکتا۔<br><br>تصدیق کے لیے کمیونٹی کا نام لکھیں:
# <b> is bold. $name is the community's name.
community-leave-text = "<b>{ $name }</b>" چھوڑیں؟ دوبارہ شامل ہونے کے لیے آپ کو نئی دعوت چاہیے ہوگی۔

## A member posting without a membership on record, on clicking their mark

community-departed-title = رخصت شدہ رکن
community-departed-text = وہ چھوڑ گئے یا نکالے گئے تھے، پھر بھی پوسٹ کر رہے ہیں۔ یہ مشکوک ہو سکتا ہے، ان پر نظر رکھیں۔
community-unannounced-title = غیر اعلان شدہ رکن
community-unannounced-text = وہ شمولیت کا کوئی ایونٹ شائع کیے بغیر شامل ہوئے اور پوسٹ کر رہے ہیں۔ یہ مشکوک ہو سکتا ہے، ان پر نظر رکھیں۔

# A private channel whose name this device can't read.
community-private-channel = نجی چینل
# The community name field's and description field's placeholders.
community-name-placeholder = کمیونٹی کا نام
community-description-placeholder = لوگوں کو بتائیں کہ سب کو یہاں کیا لایا ہے

## Setting a nickname in a community

community-nickname-title = عرف بدلیں
# $name is the member's name.
community-nickname-title-other = { $name } کا عرف بدلیں
community-nickname-placeholder = عرف
community-nickname-text-mine = اس کمیونٹی میں سب اسے دیکھتے ہیں۔ اپنے نام سے پہچانے جانے کے لیے خالی چھوڑیں۔
community-nickname-text-theirs = اس کمیونٹی میں سب اسے دیکھتے ہیں۔ ان کے اپنے نام سے پہچانے جانے کے لیے خالی چھوڑیں۔
community-nickname-failed = عرف سیٹ نہیں ہو سکا

## Joining

community-invalid-invite = غلط دعوت
community-invalid-invite-text = یہ دعوتی لنک لوڈ نہیں ہو سکا۔
# $error is why, as the relays gave it.
community-invalid-invite-why = یہ دعوتی لنک لوڈ نہیں ہو سکا۔

    { $error }
community-invite-loading = کمیونٹی کی دعوت لوڈ ہو رہی ہے…
# $name is the community's name.
community-join-title = { $name } میں شامل ہوں؟
# $name is the community's name.
community-join-text = آپ کو { $name } میں شامل ہونے کی دعوت دی گئی ہے۔
# $name is the community's name.
community-joining = { $name } میں شامل ہو رہے ہیں…
community-join-failed = شامل ہونے میں ناکامی
community-join-refused = شامل نہیں ہو سکے
community-removed-by-admin = آپ کو ایک ایڈمن نے اس کمیونٹی سے نکال دیا
community-move-failed = منتقل نہیں ہو سکا

## Opening a go link

go-broken = وہ لنک ٹوٹا ہوا ہے
go-not-member = آپ اس کمیونٹی میں نہیں ہیں
go-channel-unavailable = وہ چینل آپ کے لیے دستیاب نہیں
go-message-deleted = وہ پیغام حذف کر دیا گیا
go-message-not-yet = وہ پیغام ابھی اس ڈیوائس پر نہیں ہے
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

community-unread-messages = ان پڑھے پیغامات
# Shown instead when one of those channels mentions you.
community-unread-mentions = ان پڑھے ذکر

## The member list. Section headings are shown in capitals.

community-section-admin = ایڈمن
community-section-members = اراکین
community-owner = مالک
community-bot = بوٹ
community-departed = چھوڑنے کے بعد پوسٹ کر رہا ہے
community-unannounced = شمولیت کا کبھی اعلان نہیں کیا
community-members-loading = اراکین لوڈ ہو رہے ہیں…
community-members-quiet = ابھی کسی نے کچھ نہیں کہا۔ اراکین پوسٹ کرتے ہی یہاں نظر آئیں گے۔
community-members-no-matches = کوئی نتیجہ نہیں۔

## An invite to a community

community-invite-card = کمیونٹی کی دعوت
community-invite-accept = دعوت قبول کریں
community-invite-decline = دعوت مسترد کریں
community-invite-from = از
community-invite-owner = مالک
community-invite-sent = بھیجی گئی
community-invite-received = موصول
community-invite-expires = میعاد ختم
community-invite-accept-short = قبول کریں
community-invite-decline-short = مسترد کریں

## Why a community step failed

community-not-found = کمیونٹی نہیں ملی
community-unknown-channel = نامعلوم کمیونٹی چینل
community-channel-not-found = کمیونٹی میں چینل نہیں ملا
community-channel-needs-name = چینل کا نام ہونا ضروری ہے
community-no-relays = کمیونٹی کی میزبانی کے لیے کوئی ریلے دستیاب نہیں
community-no-media-servers = کوئی Blossom سرور ترتیب نہیں دیا گیا۔
community-first-channel = کمیونٹی کا پہلا چینل حذف نہیں ہو سکتا
community-empty-attachment = خالی اٹیچمنٹ
# $error is why.
community-signer-unavailable = دستخط کنندہ دستیاب نہیں: { $error }
# $error is why.
community-upload-failed = اپ لوڈ ناکام: { $error }
