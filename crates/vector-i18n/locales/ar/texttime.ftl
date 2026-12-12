### ar: machine-drafted, awaiting review by native speakers.
time-relative-now = الآن
time-in-seconds = { $count ->
    [zero] خلال 0 ثانية
    [one] خلال ثانية واحدة
    [two] خلال ثانيتين
    [few] خلال { $count } ثوانٍ
    [many] خلال { $count } ثانية
   *[other] خلال { $count } ثانية
}
time-in-minutes = { $count ->
    [zero] خلال 0 دقيقة
    [one] خلال دقيقة واحدة
    [two] خلال دقيقتين
    [few] خلال { $count } دقائق
    [many] خلال { $count } دقيقة
   *[other] خلال { $count } دقيقة
}
time-in-hours = { $count ->
    [zero] خلال 0 ساعة
    [one] خلال ساعة واحدة
    [two] خلال ساعتين
    [few] خلال { $count } ساعات
    [many] خلال { $count } ساعة
   *[other] خلال { $count } ساعة
}
time-in-days = { $count ->
    [zero] خلال 0 يوم
    [one] خلال يوم واحد
    [two] خلال يومين
    [few] خلال { $count } أيام
    [many] خلال { $count } يوماً
   *[other] خلال { $count } يوماً
}
time-in-months = { $count ->
    [zero] خلال 0 شهر
    [one] خلال شهر واحد
    [two] خلال شهرين
    [few] خلال { $count } أشهر
    [many] خلال { $count } شهراً
   *[other] خلال { $count } شهراً
}
time-in-years = { $count ->
    [zero] خلال 0 سنة
    [one] خلال سنة واحدة
    [two] خلال سنتين
    [few] خلال { $count } سنوات
    [many] خلال { $count } سنة
   *[other] خلال { $count } سنة
}
time-ago-seconds = { $count ->
    [zero] قبل 0 ثانية
    [one] قبل ثانية واحدة
    [two] قبل ثانيتين
    [few] قبل { $count } ثوانٍ
    [many] قبل { $count } ثانية
   *[other] قبل { $count } ثانية
}
time-ago-minutes = { $count ->
    [zero] قبل 0 دقيقة
    [one] قبل دقيقة واحدة
    [two] قبل دقيقتين
    [few] قبل { $count } دقائق
    [many] قبل { $count } دقيقة
   *[other] قبل { $count } دقيقة
}
time-ago-hours = { $count ->
    [zero] قبل 0 ساعة
    [one] قبل ساعة واحدة
    [two] قبل ساعتين
    [few] قبل { $count } ساعات
    [many] قبل { $count } ساعة
   *[other] قبل { $count } ساعة
}
time-ago-days = { $count ->
    [zero] قبل 0 يوم
    [one] قبل يوم واحد
    [two] قبل يومين
    [few] قبل { $count } أيام
    [many] قبل { $count } يوماً
   *[other] قبل { $count } يوماً
}
time-ago-months = { $count ->
    [zero] قبل 0 شهر
    [one] قبل شهر واحد
    [two] قبل شهرين
    [few] قبل { $count } أشهر
    [many] قبل { $count } شهراً
   *[other] قبل { $count } شهراً
}
time-ago-years = { $count ->
    [zero] قبل 0 سنة
    [one] قبل سنة واحدة
    [two] قبل سنتين
    [few] قبل { $count } سنوات
    [many] قبل { $count } سنة
   *[other] قبل { $count } سنة
}
time-date-at = { $date } في { $time }
time-date-at-zone = { $date } في { $time } { $zone }
time-picker-title = الوقت
time-picker-hint = جرّب “tomorrow 5pm” أو “next monday” أو “dec 25” أو “in 2 hours”
time-style-countdown = عدّ تنازلي
time-style-since = الوقت المنقضي
time-style-time = الوقت
time-style-date = التاريخ
time-style-date-time = التاريخ والوقت
time-suggest-countdown = اجعله عدّاً تنازلياً: { $when }
time-suggest-local = أظهره بتوقيت كل شخص: { $when }
