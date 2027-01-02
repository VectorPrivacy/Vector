### ar: machine-drafted, awaiting review by native speakers.

roles-section-role-list = قائمة الأدوار
    .keys = أدوار دور قائمة ترتيب رتبة إنشاء صلاحيات roles role list order rank create permissions
roles-section-everyone-permissions = الصلاحيات
    .keys = الجميع دور صلاحيات حظر طرد إدارة everyone role permissions ban kick manage
roles-section-role-display = العرض
    .keys = دور اسم لون وصول قناة نطاق role name colour color access channel scope
roles-section-role-permissions = الصلاحيات
    .keys = دور صلاحيات حظر طرد إدارة role permissions ban kick manage
roles-section-role-members = الأعضاء
    .keys = دور أعضاء حاملو تعيين منح role members holders assign give

roles-perm-manage-community = إدارة المجتمع
    .desc = تغيير اسم المجتمع وأيقونته ووصفه.
roles-perm-manage-channels = إدارة القنوات
    .desc = إنشاء القنوات وإعادة تسميتها وحذفها.
roles-perm-manage-roles = إدارة الأدوار
    .desc = إنشاء الأدوار الأدنى من دورهم وتعديلها، ومنحها للأعضاء.
roles-perm-create-invites = إنشاء الدعوات
    .desc = إنشاء روابط دعوة ودعوة الأشخاص مباشرة.
roles-perm-view-audit-log = عرض سجل التدقيق
    .desc = الاطلاع على سجل إجراءات الإشراف والإدارة.
roles-perm-kick = طرد الأعضاء
    .desc = إزالة الأعضاء الأدنى منهم. يستطيع العضو المطرود الانضمام من جديد.
roles-perm-ban = حظر الأعضاء
    .desc = حظر الأعضاء الأدنى منهم رتبة نهائيًا، فلا يكتبون ولا يعودون.
roles-perm-manage-messages = إدارة الرسائل
    .desc = إخفاء رسائل الأعضاء الأدنى منهم.
roles-perm-pin = تثبيت الرسائل
    .desc = تثبيت رسائل في قناة ليراها الجميع.
roles-perm-manage-threads = إدارة السلاسل
    .desc = قفل المنشورات، وتعديل عنوان أي منشور ووسومه.
roles-perm-timeout = تقييد الأعضاء مؤقتًا
    .desc = منع الأعضاء الأدنى منهم رتبة من الكتابة لبعض الوقت.
roles-perm-manage-nicknames = إدارة الأسماء المستعارة
    .desc = تغيير الأسماء المستعارة للأعضاء الأدنى منهم.
roles-perm-view-channels = عرض القنوات
    .desc = رؤية القنوات وقراءة ما يُنشر فيها.
roles-perm-view-channels-locks = عند إيقافه تصبح القنوات خاصة: لا يقرؤها إلا الأدوار والأعضاء الذين تسمح لهم القناة.
roles-perm-send = إرسال الرسائل
    .desc = النشر في القنوات.
roles-perm-threads = الإرسال في السلاسل
    .desc = الرد في السلاسل.
roles-perm-attach = إرفاق الملفات
    .desc = مشاركة الصور والفيديوهات والملفات.
roles-perm-react = إضافة التفاعلات
    .desc = التفاعل مع الرسائل.
roles-perm-history = قراءة سجل الرسائل
    .desc = قراءة ما نُشر قبل أن يتمكنوا من رؤية القناة.
roles-perm-connect = الاتصال
    .desc = الانضمام إلى المكالمات.
roles-perm-speak = التحدث
    .desc = التحدث في المكالمات.
roles-perm-video = الفيديو
    .desc = مشاركة الكاميرا أو الشاشة في المكالمات.
roles-perm-priority = متحدث ذو أولوية
    .desc = إيصال صوتهم فوق أصوات الآخرين عندما يتحدثون.
roles-perm-mute = كتم ميكروفون الأعضاء
    .desc = كتم ميكروفون الأعضاء الأدنى منهم رتبة في المكالمات.
roles-perm-deafen = كتم سماعة الأعضاء
    .desc = كتم سماعة الأعضاء الأدنى منهم رتبة في المكالمات.
roles-perm-move = نقل الأعضاء
    .desc = نقل الأعضاء الأدنى منهم بين المكالمات.
roles-perm-mention-everyone = الإشارة إلى @everyone
    .desc = تنبيه الجميع دفعة واحدة، والإشارة إلى أي دور.
roles-perm-change-nickname = تغيير الاسم المستعار
    .desc = اختيار الاسم الذي يُعرفون به في هذا المجتمع.

roles-group-community = المجتمع
roles-group-moderation = الإشراف
roles-group-channels = القنوات
roles-group-voice = الصوت
roles-group-chat = المحادثة

roles-title = الأدوار
roles-loading = جارٍ التحميل...
roles-private-channel = قناة خاصة
roles-owner = المالك
roles-none = لا توجد أدوار بعد. أنشئ دورًا لتبدأ بمنح الأعضاء صلاحيات.
roles-unnamed = دور بلا اسم
roles-held = { $count ->
    [zero] لا أعضاء
    [one] عضو واحد
    [two] عضوان
    [few] { $count } أعضاء
    [many] { $count } عضوًا
   *[other] { $count } عضو
}
roles-held-everyone = جميع الأعضاء
roles-upgrade-title = أدوار جديدة متاحة
roles-upgrade-text = صلاحيات @everyone والقنوات والصوت، وأدوار يمكنك حذفها. تنتقل كل الأدوار الحالية، وتبقى القنوات الخاصة لمن يستطيعون قراءتها الآن.
roles-upgrade = الانتقال
roles-create = إنشاء دور
roles-lede = يحصل الأعضاء على صلاحيات كل دور يحملونه. لا يستطيع الدور إدارة غير الأدوار الأدنى منه، لذا الترتيب مهم: اسحب للترتيب.
roles-count = { $max ->
    [zero] { $count } من { $max } دور
    [one] { $count } من { $max } دور
    [two] { $count } من { $max } دور
    [few] { $count } من { $max } أدوار
    [many] { $count } من { $max } دورًا
   *[other] { $count } من { $max } دور
}

roles-back = كل الأدوار
roles-everyone-lede = ما يملكه كل عضو قبل أي دور. يستطيع الدور أن يضيف إليه، لا أن ينقص منه.
roles-custom-colour = لون مخصص
roles-preview-unnamed = دور جديد
roles-new = دور جديد
roles-read-only = هذا الدور في مستوى دورك أو أعلى، لذا يمكنك رؤيته لا تغييره.
roles-name = اسم الدور
roles-colour = لون الدور
roles-display-separately = عرض الأعضاء في مجموعة منفصلة
    .desc = يظهر أعضاؤه تحت اسم الدور في قائمة الأعضاء.
roles-mentionable = السماح لأي شخص بالإشارة إلى هذا الدور
    .desc = عند إيقافه، لا يستطيع تنبيه هذا الدور إلا من يحق له الإشارة إلى @everyone.
roles-access = الوصول
roles-access-every-channel = كل قناة
roles-access-only = #{ $channel } فقط
roles-access-hint = إذا كان الدور خاصًا بقناة خاصة، فمن يحمله هو من يستطيع قراءتها. لا يمكن تغيير هذا بعد إنشاء الدور.
roles-access-scoped = #{ $channel } فقط. من يحمل هذا الدور يستطيع قراءة هذه القناة.
roles-access-everywhere = كل قناة.
roles-permissions-lede = لا يمكنك تفعيل إلا الصلاحيات التي تملكها بنفسك.
roles-all-hold = الجميع يحملون هذا الدور بالفعل.
roles-no-matches = لا نتائج مطابقة.
roles-cancel = إلغاء
roles-adding = جارٍ الإضافة...
roles-add = إضافة
roles-add-count = إضافة { $count }
roles-nobody = لا أحد يحمل هذا الدور بعد.
roles-remove = إزالة من الدور
roles-members = الأعضاء
roles-add-members = إضافة أعضاء
roles-delete = حذف الدور

roles-new-name = دور جديد
roles-this-role = هذا الدور
roles-delete-title = حذف الدور
roles-delete-text = { $holders ->
    [0] حذف { $name }؟ لا يمكن التراجع عن هذا.
    [zero] حذف { $name }؟ لا يمكن التراجع عن هذا.
    [one] حذف { $name }؟ سيفقد العضو الذي يحمله صلاحياته. لا يمكن التراجع عن هذا.
    [two] حذف { $name }؟ سيفقد العضوان اللذان يحملانه صلاحياته. لا يمكن التراجع عن هذا.
    [few] حذف { $name }؟ سيفقد الأعضاء الـ { $holders } الذين يحملونه صلاحياته. لا يمكن التراجع عن هذا.
    [many] حذف { $name }؟ سيفقد الأعضاء الـ { $holders } الذين يحملونه صلاحياته. لا يمكن التراجع عن هذا.
   *[other] حذف { $name }؟ سيفقد الأعضاء الـ { $holders } الذين يحملونه صلاحياته. لا يمكن التراجع عن هذا.
}
roles-switch-title = الانتقال إلى الأدوار الجديدة
roles-switch-text = يضيف @everyone وصلاحيات القنوات وإمكانية حذف الأدوار، وتنتقل كل الأدوار الحالية. الأعضاء الذين يستخدمون إصدارًا أقدم من Vector ستبقى لديهم الأدوار كما كانت قبل الانتقال، ولن يروا ما يتغيّر بعده حتى يحدّثوا التطبيق.
roles-switch = الانتقال
roles-name-required = يحتاج الدور إلى اسم
roles-change-failed = تعذّر تغيير الأدوار
roles-holders-failed = تعذّر تغيير من يحمل هذا الدور
