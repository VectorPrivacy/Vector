### my: machine-drafted, awaiting review by native speakers.

time-relative-now = ယခု

time-in-seconds = { $count ->
   *[other] { $count } စက္ကန့်အကြာ
}

time-in-minutes = { $count ->
   *[other] { $count } မိနစ်အကြာ
}

time-in-hours = { $count ->
   *[other] { $count } နာရီအကြာ
}

time-in-days = { $count ->
   *[other] { $count } ရက်အကြာ
}

time-in-months = { $count ->
   *[other] { $count } လအကြာ
}

time-in-years = { $count ->
   *[other] { $count } နှစ်အကြာ
}

time-ago-seconds = { $count ->
   *[other] လွန်ခဲ့သော စက္ကန့် { $count }
}

time-ago-minutes = { $count ->
   *[other] လွန်ခဲ့သော မိနစ် { $count }
}

time-ago-hours = { $count ->
   *[other] လွန်ခဲ့သော နာရီ { $count }
}

time-ago-days = { $count ->
   *[other] လွန်ခဲ့သော ရက် { $count }
}
time-ago-weeks = { $count ->
   *[other] လွန်ခဲ့သော { $count } ပတ်
}

time-ago-months = { $count ->
   *[other] လွန်ခဲ့သော လ { $count }
}

time-ago-years = { $count ->
   *[other] လွန်ခဲ့သော နှစ် { $count }
}

time-date-at = { $date } { $time } တွင်

time-date-at-zone = { $date } { $time } { $zone } တွင်

time-picker-title = အချိန်

time-picker-hint = “tomorrow 5pm”၊ “next monday”၊ “dec 25” သို့မဟုတ် “in 2 hours” ဟု စမ်းကြည့်ပါ

time-style-countdown = နောက်ပြန်ရေတွက်

time-style-since = ကြာချိန်

time-style-time = အချိန်

time-style-date = ရက်စွဲ

time-style-date-time = ရက်စွဲနှင့် အချိန်

time-suggest-countdown = နောက်ပြန်ရေတွက်အဖြစ် ပြောင်းရန်- { $when }

time-suggest-local = လူတိုင်း၏ အချိန်ဖြင့် ပြရန်- { $when }
