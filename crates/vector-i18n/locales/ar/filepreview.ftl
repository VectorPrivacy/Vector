### ar: machine-drafted, awaiting review by native speakers.
preview-compressing-percent = جارٍ الضغط... { $percent }%
preview-compressing = جارٍ الضغط...
preview-compress-saving = ~{ $size } (أصغر بنسبة { $percent }%)
preview-compress-no-savings = لا توفير يُذكر
preview-compress-failed = تعذّر ضغط هذا الملف
preview-compress-image = ضغط الصورة
preview-compress-video = ضغط الفيديو
preview-keep-metadata = الاحتفاظ بالبيانات الوصفية
preview-keep-metadata-hint = تتضمن الموقع والكاميرا والتاريخ
preview-zip-files = { $size } ({ $files ->
    [zero] لا ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files } ملفات
    [many] { $files } ملفاً
   *[other] { $files } ملف
})
preview-zip-files-folders = { $size } ({ $files ->
    [zero] لا ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files } ملفات
    [many] { $files } ملفاً
   *[other] { $files } ملف
}، { $folders ->
    [zero] لا مجلدات
    [one] مجلد واحد
    [two] مجلدان
    [few] { $folders } مجلدات
    [many] { $folders } مجلداً
   *[other] { $folders } مجلد
})
preview-zip-too-large = { $size } — كبير جداً
preview-zip-more = ...و{ $count } أخرى
preview-zip-deep = مجلدات متداخلة بعمق...
preview-spoiler = حرق أحداث
preview-spoiler-remove = إزالة تمويه الحرق
preview-spoiler-mark = تمييز كحرق أحداث
preview-crop = اقتصاص
preview-publish = نشر
preview-send = إرسال
preview-done = تم
preview-remove = إزالة
preview-too-large = كبير جداً
preview-sending-when-ready = سيُرسل عند الجاهزية
preview-zip-name = أرشيف
preview-zip-folder = مجلد
preview-zip-empty = المجلد فارغ
preview-zip-nothing = لا شيء لضغطه
preview-zip-too-deep = تداخل المجلدات عميق جداً (أكثر من 128 مستوى)
preview-zip-read-dir-failed = تعذّرت قراءة المجلد { $path }: { $error }
preview-zip-read-entry-failed = تعذّرت قراءة عنصر: { $error }
preview-zip-create-failed = تعذّر إنشاء ملف zip: { $error }
preview-zip-add-dir-failed = تعذّرت إضافة المجلد: { $error }
preview-zip-start-file-failed = تعذّر بدء ملف داخل zip: { $error }
preview-zip-read-file-failed = تعذّرت قراءة الملف { $path }: { $error }
preview-zip-write-failed = تعذّرت الكتابة في zip: { $error }
preview-zip-finish-failed = تعذّر إنهاء zip: { $error }
