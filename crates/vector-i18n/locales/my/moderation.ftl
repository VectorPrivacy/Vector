### my: machine-drafted, awaiting review by native speakers.

moderation-title = စည်းကမ်းထိန်းသိမ်းမှု

moderation-unnamed = အသိုင်းအဝိုင်း

moderation-epoch = Epoch { $epoch }

moderation-close = ပိတ်ရန်

moderation-tab-members = အဖွဲ့ဝင်များ

moderation-tab-policies = မူဝါဒများ

moderation-search = အဖွဲ့ဝင်များ ရှာရန်...

moderation-ago-unknown = မသိ

moderation-ago-seconds = { $count } စက္ကန့်

moderation-ago-minutes = { $count } မိနစ်

moderation-ago-hours = { $count } နာရီ

moderation-ago-days = { $count } ရက်

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } နှစ်

moderation-raid = { $count ->
   *[other] Raid: အကောင့် { $count } ခု အမှတ်အသားပြုထားသည်။
}

moderation-raid-cohort = { $count } ဦးက “{ $sample }” ဟု တင်ခဲ့သည်။

moderation-raid-burst = { $count } ဦးသည် တစ်ဦးနှင့်တစ်ဦး { $span } အတွင်း ဝင်ရောက်ခဲ့သည်။

moderation-raid-unticked = ၎င်းတို့ကို အမှန်ခြစ်မထားဘဲ စတင်သဖြင့် ဖယ်ရှားခံရမည့်သူများ ဖြစ်သည်။

moderation-publishing = ထုတ်ပြန်နေသည်။ မပြီးမချင်း ဤစာမျက်နှာကို ဖွင့်ထားပါ။

moderation-stat-members = အဖွဲ့ဝင်များ

moderation-stat-trusted = ယုံကြည်ရသူများ

moderation-stat-staff = ဝန်ထမ်းများ

moderation-stat-flagged = အမှတ်အသားပြု

moderation-filter-all = လူတိုင်း

moderation-filter-removing = ဖယ်ရှားမည်

moderation-filter-staying = ကျန်ရှိမည်

moderation-kept-note = လူတိုင်းကို မူလအားဖြင့် ထိန်းထားသည်။ နောက်ကီးလှည့်ချိန်တွင် ဖြတ်တောက်ရန် တစ်ဦးကို အမှန်ခြစ်ဖြုတ်ပါ။

moderation-no-match = ကိုက်ညီသော အဖွဲ့ဝင် မရှိပါ။

moderation-protected = ကာကွယ်ထားသည်

moderation-badge-owner = ပိုင်ရှင်

moderation-badge-you = သင်

moderation-badge-staff = ဝန်ထမ်း

moderation-badge-regular = ပုံမှန်

moderation-badge-check = စစ်ရန်

moderation-meta-here = ဤနေရာတွင် <b>{ $age }</b>

moderation-meta-age-unknown = အသက်မသိ

moderation-meta-messages = { $count ->
   *[other] မက်ဆေ့ချ် <b>{ $count }</b> စောင်
}

moderation-meta-distinct = ကွဲပြား <b>{ $count }</b>

moderation-meta-via = { $label } မှတစ်ဆင့်

moderation-staying = <b>{ $count }</b> ကျန်ရှိမည်

moderation-removing = <b>{ $count }</b> ဖယ်ရှားမည်

moderation-banlist = ပိတ်ပင်စာရင်း { $count }/{ $max }

moderation-revoke = { $count ->
   *[other] ဖိတ်ခေါ်လင့်ခ် { $count } ခု ရုပ်သိမ်းရန်
}

moderation-no-invites = ဖိတ်ခေါ်လင့်ခ် မရှိပါ

moderation-remove-rotate = { $count } ဖယ်ပြီး ကီးလှည့်ရန်

moderation-rotate = ကီးလှည့်ရန်

moderation-ban-rotate-count = { $count } ပိတ်ပင်ပြီး ကီးလှည့်ရန်

moderation-ban-rotate = ပိတ်ပင်ပြီး ကီးလှည့်ရန်

moderation-banlist-full = { $room ->
   *[other] ပိတ်ပင်စာရင်းတွင် { $max } ခု ကိုင်ထားပြီး နေရာလွတ် { $room } ခုသာ ကျန်သည်။ ယင်းအစား ကီးလှည့်ပါ: ကန့်သတ်ချက် မရှိပါ။
}

moderation-revoke-title = ဖိတ်ခေါ်လင့်ခ်အားလုံး ရုပ်သိမ်းရန်

moderation-revoke-text = { $count ->
   *[other] အများသိ ဖိတ်ခေါ်လင့်ခ် { $count } ခုလုံးကို ရပ်စဲမလား။ ကိုင်ထားသူ မည်သူမျှ ဝင်၍ မရတော့ပါ။ ရှိပြီးသား အဖွဲ့ဝင်များ မထိခိုက်ပါ။
}

moderation-remove-title = အဖွဲ့ဝင်များ ဖယ်ပြီး ကီးလှည့်ရန်

moderation-remove-text = { $count ->
   *[other] အဖွဲ့ဝင် { $count } ဦးကို အသိုင်းအဝိုင်းမှ ဖယ်ရှားပြီး ကျန် { $kept } ဦးသာ လိုက်နိုင်သော epoch အသစ်ကို ဖန်တီးမည်။ ၎င်းတို့ကို လူတိုင်း၏ အဖွဲ့ဝင်စာရင်းမှ ဖယ်ပြီး ပိတ်ပင်ခြင်းမရှိဘဲ ဝင်ခွင့် ဆုံးရှုံးမည်။
}

moderation-remove-slow = ၎င်းသည် အဖွဲ့ဝင်တစ်ဦးလျှင် ဖယ်ရှားမှုတစ်ခု ထုတ်ပြန်သဖြင့် { $count } ဦးအတွက် အချိန်ကြာမည်။

moderation-rotate-title = ကီးလှည့်ရန်

moderation-rotate-text = အသိုင်းအဝိုင်းတွင် လက်ရှိရှိသူအားလုံးအတွက် epoch အသစ်ကို ဖန်တီးသည်။ ဖိတ်ခေါ်လင့်ခ် ပေါက်ကြားသော်လည်း အဖွဲ့ဝင်များ အားလုံးအစစ်ဖြစ်လျှင် သုံးပါ။

moderation-links-live = { $count ->
   *[other] ဖိတ်ခေါ်လင့်ခ် { $count } ခု အသက်ဝင်နေသေးသည်။ ကိုင်ထားသူ မည်သူမဆို ဤအရာပြီးသည်နှင့် ပြန်ဝင်နိုင်သည်။ အရင်ရုပ်သိမ်းပါ။
}

moderation-ban-title = ပိတ်ပင်ပြီး ကီးလှည့်ရန်

moderation-ban-text = { $count ->
   *[other] အဖွဲ့ဝင် { $count } ဦးကို ပိတ်ပင်ပြီး ၎င်းတို့ပတ်လည်၌ ကီးလှည့်မည်။ ၎င်းတို့ကို ပိတ်ပင်စာရင်းသို့ ထည့်၊ ရာထူးအားလုံး ဖယ်ပြီး ပိတ်ပင်မှုမဖြေမချင်း ပြန်ဝင်၍ မရပါ။
}

moderation-revoking = ဖိတ်ခေါ်လင့်ခ်များ ရုပ်သိမ်းနေသည်…

moderation-revoked = { $count ->
   *[other] ဖိတ်ခေါ်လင့်ခ် { $count } ခု ရုပ်သိမ်းပြီး
}

moderation-revoked-some = { $count } ခု ရုပ်သိမ်းပြီး၊ { $failed } ခု မအောင်မြင်

moderation-revoke-failed = ရုပ်သိမ်း၍ မရပါ

moderation-banning = { $count } ဦးကို ပိတ်ပင်နေသည်…

moderation-removing-progress = { $total } ခုမှ { $done } ဖယ်နေသည်

moderation-removing-percent = { $percent }% — မပြီးမချင်း ဤစာမျက်နှာကို ဖွင့်ထားပါ။

moderation-rotating = ကီးလှည့်နေသည်…

moderation-banned = { $count } ဦးကို ပိတ်ပင်ပြီး ကီးလှည့်ပြီး။

moderation-removed = { $count } ဦးကို ဖယ်ရှားပြီး ကီးလှည့်ပြီး။

moderation-removed-refused = { $count } ဦးကို ဖယ်ရှားပြီး ကီးလှည့်ပြီး။ { $refused } ဦး ငြင်းပယ်သည်။

moderation-rotated = ကီးလှည့်ပြီး။

moderation-ban-failed = ပိတ်ပင်၍ မရပါ

moderation-ban-unrotated = ပိတ်ပင်ပြီးသော်လည်း ကီး မလှည့်ရသေးပါ

moderation-ban-unrotated-text = { $count ->
   *[other] အကောင့် { $count } ခုကို ပိတ်ပင်ထားပြီး မတင်နိုင်ပါ။ ၎င်းတို့သည် လက်ရှိကီးကို ဆက်ကိုင်ထားပြီး ကီးလှည့်မှု မရောက်မချင်း ဖတ်နိုင်သေးသည်။ ပြီးအောင် ကီးလှည့်ရန်ကို သုံးပါ။
}

moderation-remove-failed = ဖယ်ရှားမှုကို မပြီးစီးနိုင်ပါ

moderation-no-data = စည်းကမ်းထိန်းသိမ်းမှု ဒေတာ မရှိပါ။
