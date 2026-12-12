### ar: machine-drafted, awaiting review by native speakers.

audit-family-all = كل الإجراءات
audit-family-community = المجتمع
audit-family-roles = الأدوار
audit-family-members = الأعضاء
audit-family-channels = القنوات
audit-family-messages = الرسائل
audit-family-voice = الصوت

audit-someone = شخص ما
audit-deleted-role = دور محذوف
audit-private-channel = قناة خاصة
audit-unknown-category = فئة
audit-permission-unknown = الإذن { $bit }

audit-community-create = أنشأ { $actor } المجتمع
audit-community-update = حدّث { $actor } المجتمع
audit-roles-activate = حوّل { $actor } المجتمع إلى نظام الأدوار الجديد
audit-everyone-update = غيّر { $actor } ما يمكن لـ { $role } فعله
audit-role-create = أنشأ { $actor } الدور { $role }
audit-role-update = حدّث { $actor } الدور { $role }
audit-role-delete = حذف { $actor } الدور { $role }
audit-member-role-give = منح { $actor } العضو { $member } الدور { $role }
audit-member-role-take = سحب { $actor } الدور { $role } من { $member }
audit-member-roles-update = غيّر { $actor } أدوار { $member }
audit-member-ban = حظر { $actor } العضو { $member }
audit-member-unban = ألغى { $actor } حظر { $member }
audit-banlist-update = حدّث { $actor } قائمة الحظر
audit-member-kick = طرد { $actor } العضو { $member }
audit-member-timeout = أوقف { $actor } العضو { $member } مؤقتًا
audit-member-timeout-until = أوقف { $actor } العضو { $member } مؤقتًا حتى { $until }
audit-member-timeout-remove = رفع { $actor } الإيقاف المؤقت عن { $member }
audit-nick-set-own = عيّن { $actor } اسمه المستعار إلى { $nick }
audit-nick-set = عيّن { $actor } الاسم المستعار لـ { $member } إلى { $nick }
audit-nick-remove-own = أزال { $actor } اسمه المستعار
audit-nick-remove = أزال { $actor } الاسم المستعار لـ { $member }
audit-channel-create = أنشأ { $actor } القناة { $channel }
audit-channel-create-private = أنشأ { $actor } القناة الخاصة { $channel }
audit-channel-create-voice = أنشأ { $actor } القناة الصوتية { $channel }
audit-channel-create-private-voice = أنشأ { $actor } القناة الصوتية الخاصة { $channel }
audit-channel-update = حدّث { $actor } القناة { $channel }
audit-channel-delete = حذف { $actor } القناة { $channel }
audit-category-create = أنشأ { $actor } الفئة { $category }
audit-category-update = حدّث { $actor } الفئة { $category }
audit-category-delete = حذف { $actor } الفئة { $category }
audit-overwrite-create = عيّن { $actor } أذونات { $target } في { $channel }
audit-overwrite-update = غيّر { $actor } أذونات { $target } في { $channel }
audit-overwrite-delete = مسح { $actor } أذونات { $target } في { $channel }
audit-channel-sync = زامن { $actor } القناة { $channel } مع { $category }
audit-channel-unsync = ألغى { $actor } مزامنة { $channel } مع فئتها
audit-message-pin = ثبّت { $actor } رسالة من { $author } في { $channel }
audit-message-unpin = ألغى { $actor } تثبيت رسالة من { $author } في { $channel }
audit-pins-update = غيّر { $actor } المثبّتات في { $channel }
audit-message-delete = حذف { $actor } رسالة من { $author } في { $channel }
audit-invite-create = { $count ->
    [zero] لم ينشئ { $actor } أي رابط دعوة
    [one] أنشأ { $actor } رابط دعوة
    [two] أنشأ { $actor } رابطي دعوة
    [few] أنشأ { $actor } { $count } روابط دعوة
    [many] أنشأ { $actor } { $count } رابط دعوة
   *[other] أنشأ { $actor } { $count } رابط دعوة
}
audit-invite-delete = { $count ->
    [zero] لم يلغِ { $actor } أي رابط دعوة
    [one] ألغى { $actor } رابط دعوة
    [two] ألغى { $actor } رابطي دعوة
    [few] ألغى { $actor } { $count } روابط دعوة
    [many] ألغى { $actor } { $count } رابط دعوة
   *[other] ألغى { $actor } { $count } رابط دعوة
}
audit-keys-lockdown = أغلق { $actor } المجتمع وبدّل مفاتيحه
audit-keys-rotate = بدّل { $actor } مفاتيح المجتمع
audit-voice-mute = كتم { $actor } صوت { $member } في { $channel }
audit-voice-unmute = ألغى { $actor } كتم صوت { $member } في { $channel }
audit-voice-deafen = أصمّ { $actor } { $member } في { $channel }
audit-voice-undeafen = ألغى { $actor } إصمام { $member } في { $channel }
audit-voice-move = نقل { $actor } { $member } إلى { $channel }
audit-voice-disconnect = فصل { $actor } { $member } من { $channel }
audit-unknown = أجرى { $actor } تغييرًا

audit-view-chat = نصية
audit-view-voice = صوتية
audit-view-forum = منتدى
audit-colour-none = بلا لون
audit-detail-rename = الاسم: { $old } ← { $new }
audit-detail-name = الاسم: { $new }
audit-detail-description = غيّر الوصف
audit-detail-description-removed = أزال الوصف
audit-detail-topic = الموضوع: { $topic }
audit-detail-topic-removed = أزال الموضوع
audit-detail-icon-added = أضاف الأيقونة
audit-detail-icon-removed = أزال الأيقونة
audit-detail-icon-changed = غيّر الأيقونة
audit-detail-banner-added = أضاف الشعار الإعلاني
audit-detail-banner-removed = أزال الشعار الإعلاني
audit-detail-banner-changed = غيّر الشعار الإعلاني
audit-detail-landing = يبدأ الأعضاء الجدد في { $channel }
audit-detail-landing-default = يبدأ الأعضاء الجدد في القناة الافتراضية
audit-detail-system-off = أوقف رسائل الانضمام والمغادرة
audit-detail-system = تُرسل رسائل الانضمام والمغادرة إلى { $channel }
audit-detail-system-default = تُرسل رسائل الانضمام والمغادرة إلى القناة الافتراضية
audit-detail-relay-added = أضاف المُرحِّل { $relay }
audit-detail-relay-removed = أزال المُرحِّل { $relay }
audit-detail-voice-relay-added = أضاف مُرحِّل الصوت { $relay }
audit-detail-voice-relay-removed = أزال مُرحِّل الصوت { $relay }
audit-detail-recolour = اللون: { $old } ← { $new }
audit-detail-colour = اللون: { $new }
audit-detail-permissions = الأذونات: { $list }
audit-detail-granted = ممنوحة: { $list }
audit-detail-revoked = مسحوبة: { $list }
audit-detail-allowed = مسموح: { $list }
audit-detail-unallowed = لم يعد مسموحًا: { $list }
audit-detail-denied = مرفوض: { $list }
audit-detail-undenied = لم يعد مرفوضًا: { $list }
audit-detail-position = غيّر ترتيبه في القائمة
audit-detail-display = يظهر منفصلًا في قائمة الأعضاء
audit-detail-display-off = لم يعد يظهر منفصلًا في قائمة الأعضاء
audit-detail-mentionable = يمكن لأي شخص الإشارة إليه
audit-detail-mentionable-off = لم يعد بإمكان الجميع الإشارة إليه
audit-detail-view = النوع: { $old } ← { $new }
audit-detail-private = جعلها خاصة
audit-detail-moved = نُقلت إلى { $category }
audit-detail-uncategorised = أُخرجت من فئتها
audit-detail-role-added = أضاف { $role }
audit-detail-role-removed = أزال { $role }
audit-detail-no-roles = لا يملك أي دور
audit-detail-roles = يملك { $roles }
audit-detail-renick = الاسم المستعار: { $old } ← { $new }
audit-detail-nick-removed = كان { $old }
audit-detail-no-bans = لا أحد محظور
audit-detail-bans = المحظورون: { $members }
audit-detail-partial = ما سبق هذا الإدخال جرى ضغطه عند تبديل مفاتيح المجتمع، لذا لا يُعرف ما الذي غيّره.

audit-just-now = الآن
audit-minutes-ago = { $count ->
    [zero] الآن
    [one] منذ دقيقة
    [two] منذ دقيقتين
    [few] منذ { $count } دقائق
    [many] منذ { $count } دقيقة
   *[other] منذ { $count } دقيقة
}
audit-today-at = اليوم في { $time }
audit-yesterday-at = أمس في { $time }
