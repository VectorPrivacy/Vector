### my: machine-drafted, awaiting review by native speakers.

day-today = ယနေ့

day-yesterday = မနေ့က

typing-dm = ရိုက်နေသည်...

typing-group = { $count ->
    [1] { $first } ရိုက်နေသည်...
    [2] { $first } နှင့် { $second } ရိုက်နေသည်...
    [3] { $first }၊ { $second } နှင့် { $third } ရိုက်နေသည်...
   *[other] လူအများ ရိုက်နေသည်...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> စာရိုက်နေသည်
    [2] <b>{ $first }</b> နှင့် <b>{ $second }</b> စာရိုက်နေကြသည်
    [3] <b>{ $first }</b>၊ <b>{ $second }</b> နှင့် <b>{ $third }</b> စာရိုက်နေကြသည်
   *[other] လူ { $count } ဦး စာရိုက်နေကြသည်
}
doing-recording = <b>{ $name }</b> အသံမက်ဆေ့ချ် သွင်းနေသည်
doing-recording-short = <b>{ $name }</b> အသံသွင်းနေသည်
doing-sending-file = <b>{ $name }</b> ဖိုင် ပို့နေသည်
doing-sending-image = <b>{ $name }</b> ပုံ ပို့နေသည်
doing-sending-video = <b>{ $name }</b> ဗီဒီယို ပို့နေသည်
doing-sending-audio = <b>{ $name }</b> အသံဖိုင် ပို့နေသည်
doing-sending-voice = <b>{ $name }</b> အသံမက်ဆေ့ချ် ပို့နေသည်
doing-and-others = { $said }၊ { $count ->
   *[other] နောက်ထပ် { $count } ဦး စာရိုက်နေသည်
}
doing-as-yapping = <b>{ $name }</b> ဖောနေသည်
doing-as-scribing = <b>{ $name }</b> ကမ္ပည်းထိုးနေသည်
doing-as-pondering = <b>{ $name }</b> တွေးတောနေသည်
doing-as-waffling = <b>{ $name }</b> ဝေ့လည်နေသည်
doing-as-spilling-tea = <b>{ $name }</b> အတင်းတုပ်နေသည်
doing-as-ranting = <b>{ $name }</b> ပေါက်ကွဲနေသည်
doing-as-cooking = <b>{ $name }</b> ချက်ပြုတ်နေသည်
doing-as-scheming = <b>{ $name }</b> အကွက်ဆင်နေသည်
doing-as-strongly-debating = <b>{ $name }</b> အပြင်းငြင်းနေသည်
doing-as-daydreaming = <b>{ $name }</b> စိတ်ကူးယဉ်နေသည်
doing-as-overthinking = <b>{ $name }</b> အတွေးလွန်နေသည်
doing-as-typing-with-paws = <b>{ $name }</b> လက်သည်းနဲ့ရိုက်နေသည်
doing-words-typing = စာရိုက်နေသည်
doing-words-yapping = ဖောနေသည်
doing-words-scribing = ကမ္ပည်းထိုးနေသည်
doing-words-pondering = တွေးတောနေသည်
doing-words-waffling = ဝေ့လည်နေသည်
doing-words-spilling-tea = အတင်းတုပ်နေသည်
doing-words-ranting = ပေါက်ကွဲနေသည်
doing-words-cooking = ချက်ပြုတ်နေသည်
doing-words-scheming = အကွက်ဆင်နေသည်
doing-words-strongly-debating = အပြင်းငြင်းနေသည်
doing-words-daydreaming = စိတ်ကူးယဉ်နေသည်
doing-words-overthinking = အတွေးလွန်နေသည်
doing-words-typing-with-paws = လက်သည်းနဲ့ရိုက်နေသည်
doing-own-hint = လက်စားချေရန် ကြံနေသည်
doing-preview-recording = အသံမက်ဆေ့ချ် သွင်းနေသည်...
doing-preview-file = ဖိုင် ပို့နေသည်...
doing-preview-image = ပုံ ပို့နေသည်...
doing-preview-video = ဗီဒီယို ပို့နေသည်...
doing-preview-audio = အသံဖိုင် ပို့နေသည်...
doing-preview-voice = အသံမက်ဆေ့ချ် ပို့နေသည်...

hidden-blocked = ပိတ်ပင်ထားသော မက်ဆေ့ချ်

hidden-unauthorized = ခွင့်မပြုထားသော တင်သူ

hidden-no-send = မပို့နိုင်သောနေရာတွင် တင်ထားသည်

hidden-timed-out = ယာယီပိတ်ပင်ခံနေစဉ် ပို့ခဲ့သည်

hidden-blocked-run = { $count ->
   *[other] ပိတ်ပင်ထားသော မက်ဆေ့ချ် { $count } စောင်
}

hidden-hide = { $what } · ဖျောက်ရန်

system-left = <b>{ $name }</b> ထွက်သွားသည်

system-joined = <b>{ $name }</b> ဝင်ရောက်လာသည်

system-joined-via = <b>{ $name }</b> သည် { $link } မှတစ်ဆင့် ဝင်ရောက်လာသည်

system-removed = <b>{ $name }</b> ကို ဖယ်ရှားခဲ့သည်

system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> က နောက်ခံပုံကို ပြောင်းခဲ့သည်
   *[other] <b>{ $name }</b> က နောက်ခံပုံကို { $count } ကြိမ် ပြောင်းခဲ့သည်
}

system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> က နောက်ခံပုံကို ဖယ်ခဲ့သည်
   *[other] <b>{ $name }</b> က နောက်ခံပုံကို { $count } ကြိမ် ဖယ်ခဲ့သည်
}

system-pins-modified = { $count ->
    [1] <b>{ $name }</b> က ပင်များကို ပြင်ခဲ့သည်
   *[other] <b>{ $name }</b> က ပင်များကို { $count } ကြိမ် ပြင်ခဲ့သည်
}
system-hide-title = { $count ->
    [1] ဤစနစ်မက်ဆေ့ချ်ကို ဖျောက်မလား။
   *[other] ဤစနစ်မက်ဆေ့ချ် { $count } ခုကို ဖျောက်မလား။
}
system-hide-text = { $count ->
    [1] ဤစနစ်မက်ဆေ့ချ်ကို အသိုင်းအဝိုင်းရှိ လူတိုင်းအတွက် အပြီးတိုင် ဖျောက်မည်။ ပြန်ပြင်၍ မရပါ။
   *[other] ဤစနစ်မက်ဆေ့ချ်များကို အသိုင်းအဝိုင်းရှိ လူတိုင်းအတွက် အပြီးတိုင် ဖျောက်မည်။ ပြန်ပြင်၍ မရပါ။
}

system-timer-set = <b>{ $name }</b> က ကိုယ်တိုင်ပျက်စီးချိန်ကို { $duration } ဟု သတ်မှတ်ခဲ့သည်

system-timer-off = <b>{ $name }</b> က ကိုယ်တိုင်ပျက်စီးချိန်ကို ပိတ်ခဲ့သည်

system-via-tip = { $name } ၏ ဖိတ်ခေါ်လင့်ခ်

compose-lock-blocked = မက်ဆေ့ချ်ပို့ရန် ပိတ်ပင်မှုဖြေပါ

compose-lock-dissolved = ဤအသိုင်းအဝိုင်းကို ဖျက်သိမ်းလိုက်ပြီ။

compose-lock-no-permission = ဤချန်နယ်တွင် မက်ဆေ့ချ် မပို့နိုင်ပါ

compose-lock-key-pending = ဤနေရာတွင် တင်ရန် သင့်ကီး လာနေသည်

compose-lock-timed-out = သင့်ကို { $until } အထိ ယာယီပိတ်ပင်ထားသည်

chat-end-blocked = ပိတ်ပင်ထားသည်: ၎င်းတို့ထံမှ မက်ဆေ့ချ်အသစ် မရတော့ပါ

chat-end-dissolved = ဤအသိုင်းအဝိုင်းကို ပိုင်ရှင်က ဖျက်သိမ်းခဲ့သည်။

chat-end-dissolved-named = { $name } ကို ပိုင်ရှင်က ဖျက်သိမ်းခဲ့သည်။

wallpaper-remove-title = နောက်ခံပုံ ဖယ်မလား။

wallpaper-remove-text = ၎င်းသည် နောက်ခံပုံကို ဖယ်ပြီး မူလအသွင်သို့ ပြန်သွားမည်။ ဤပြောင်းလဲမှုသည် သင့်အဆက်အသွယ်နှင့် သင့်အခြားစက်များသို့ စင့်ခ်လုပ်သည်။

wallpaper-uploading = တင်နေသည်…

wallpaper-uploading-percent = တင်နေသည်… { $percent }%

block-user-title = အသုံးပြုသူ ပိတ်ပင်ရန်

block-user-text = ဤအသုံးပြုသူကို ပိတ်ပင်ရန် သေချာပါသလား။ ၎င်းတို့ထံမှ DM များ မရတော့ပါ။

chat-notify-failed = အသိပေးချက် ဆက်တင်

chat-mute-failed = အသံပိတ်ရန်

unread-jump-syncing = စင့်ခ်လုပ်နေသည်…

unread-jump-syncing-percent = စင့်ခ်လုပ်နေသည်… { $percent }%

unread-jump-unreachable = ပထမဆုံး မဖတ်ရသေးသော မက်ဆေ့ချ်ကို မရောက်နိုင်ပါ။

emoji-unavailable-title = အီမိုဂျီ မရနိုင်ပါ

emoji-unavailable-text = ဤအီမိုဂျီကို ဖွင့်၍ မရပါ (ဟို့စ်က အော့ဖ်လိုင်းဖြစ်နေခြင်း သို့မဟုတ် ဖိုင်ကို ဖယ်ထားခြင်း ဖြစ်နိုင်သည်)။

emoji-unavailable-why = ဤအီမိုဂျီကို ဖွင့်၍ မရပါ ({ $why })။

block-user-done = အသုံးပြုသူကို ပိတ်ပင်ပြီး

unblock-user-done = အသုံးပြုသူ၏ ပိတ်ပင်မှုကို ဖြေပြီး

unblock-user-title = အသုံးပြုသူ ပိတ်ပင်မှုဖြေရန်

unblock-user-text = { $name } ၏ ပိတ်ပင်မှုကို ဖြေရန် သေချာပါသလား။

request-accept-failed = လက်ခံ၍ မရပါ

wallpaper-remove-failed = နောက်ခံပုံကို မဖယ်ရပါ
self-destruct-share-failed = ကိုယ်တိုင်ပျက်စီးချိန် မပြောင်းလဲပါ
self-destruct-unshared = { $name } ၏ နောက်ဆုံးမက်ဆေ့ချ်ကို ပျောက်ကွယ်ရန် မသတ်မှတ်ထားပါ။ ၎င်း၏အက်ပ်က အချိန်သတ်မှတ်ချက်ကို မမျှဝေနိုင်သေးတာ ဖြစ်နိုင်သည်။

wallpaper-processing = ပုံကို ဖြေရှင်းနေသည်...

wallpaper-bad-image = ထိုပုံကို သုံး၍ မရပါ

wallpaper-edit-mode = ပြင်ဆင်မုဒ် ဖွင့်ထားသည်။

wallpaper-static-title = ငြိမ်သော နောက်ခံပုံများသာ

wallpaper-static-text = Vector နောက်ခံပုံများသည် မလှုပ်ရှားပါ။ ယင်းအစား သင့်ပုံ၏ ပထမဖရိမ်ကို ယူသုံးထားသည်။

wallpaper-hidden-title = နောက်ခံ နောက်ခံပုံ

wallpaper-hidden-text = သင့်နောက်ခံပုံကို သတ်မှတ်ထားသည်။ မြင်လိုလျှင် <b>ဆက်တင် → ပြသမှု → နောက်ခံ နောက်ခံပုံ</b> ကို ဖွင့်ပါ။

wallpaper-not-sent = နောက်ခံပုံ မပို့ရပါ

chat-notes = မှတ်စုများ

chat-notes-subtitle = ကိုယ့်ကိုယ်ကိုယ် ကုဒ်ဝှက်မှတ်စုများ

chat-call = ခေါ်ရန်

chat-options = ချတ် ရွေးချယ်စရာများ

chat-menu-self-destruct = ကိုယ်တိုင်ပျက်စီးချိန်

chat-menu-auto-translate = အလိုအလျောက် ဘာသာပြန်ရန်

chat-menu-edit-channel = ချန်နယ် ပြင်ရန်

chat-menu-wallpaper-change = နောက်ခံပုံ ပြောင်းရန်

chat-menu-wallpaper-remove = နောက်ခံပုံ ဖယ်ရန်

self-destruct-permanent = အမြဲတမ်း

self-destruct-channel = ချန်နယ်အချိန် ({ $duration })

self-destruct-years = { $count } နှစ်

self-destruct-weeks = { $count ->
   *[other] { $count } ပတ်
}

self-destruct-days = { $count ->
   *[other] { $count } ရက်
}

self-destruct-hours = { $count ->
   *[other] { $count } နာရီ
}

self-destruct-minutes = { $count ->
   *[other] { $count } မိနစ်
}

self-destruct-seconds = { $count ->
   *[other] { $count } စက္ကန့်
}

chat-timeline = မက်ဆေ့ချ်များ

day-divider = <b>{ $day }</b>၊ { $time }

history-loading = ပိုဟောင်းသော မက်ဆေ့ချ်များ ဖွင့်နေသည်…

history-failed = ပိုဟောင်းသော မက်ဆေ့ချ်များကို ဖွင့်၍ မရပါ

history-retry = ထပ်စမ်းရန်

chat-unread-divider = အသစ်

chat-start-channel-title = #{ $name } မှ ကြိုဆိုပါသည်

chat-start-channel = ဤသည်မှာ ချန်နယ်၏ အစဖြစ်သည်။

chat-start-channel-alone = ဤသည်မှာ ချန်နယ်၏ အစအဆုံးဖြစ်သည်၊ မင်္ဂလာပါ ဟု ပြောလိုက်ပါ။ 👋

chat-start-limited = ဤသည်မှာ သင့်မှတ်တမ်း၏ အစဖြစ်သည်။

chat-start-notes = ဤသည်မှာ သင့်မှတ်စုများ၏ အစဖြစ်သည်။

chat-start-dm = ဤသည်မှာ သင့်စကားဝိုင်း၏ အစဖြစ်သည်။

unread-jump-lots = မဖတ်ရသေးသော မှတ်တမ်း များစွာရှိသည်: ဆက်ဖွင့်မလား။

unread-jump-count = မက်ဆေ့ချ်အသစ် { NUMBER($count) }+

request-title = မက်ဆေ့ချ် တောင်းဆိုမှု

request-load-pictures = မီဒီယာနှင့် ပရိုဖိုင် ဖွင့်ရန် လက်ခံပါ

request-load = မီဒီယာ ဖွင့်ရန် လက်ခံပါ

request-block = ပိတ်ပင်ရန်

request-accept = လက်ခံရန်

emoji-why-cancelled = ပယ်ဖျက်ခဲ့သည်

emoji-why-not-found = မတွေ့ပါ

emoji-why-invalid = ပုံ မမှန်ပါ

emoji-why-too-large = ပုံ ကြီးလွန်းသည်

emoji-why-no-cache = ကက်ရှ်ဖိုလ်ဒါ မရှိပါ

emoji-why-bad-url = အီမိုဂျီ URL မမှန်ပါ

emoji-why-integrity = ပုံသည် ခိုင်မာမှုစစ်ဆေးမှု မအောင်မြင်ပါ

wallpaper-blur = မှုန်ဝါး

wallpaper-brightness = အလင်းရောင်

react-by-1 = { $a } က တုံ့ပြန်ခဲ့သည်

react-by-2 = { $a } နှင့် { $b } က တုံ့ပြန်ခဲ့သည်

react-by-3 = { $a }၊ { $b } နှင့် { $c } က တုံ့ပြန်ခဲ့သည်

react-by-more = { $count ->
   *[other] { $a }၊ { $b }၊ { $c } နှင့် အခြား { $count } ဦးက တုံ့ပြန်ခဲ့သည်
}

react-details = အသေးစိတ်အတွက် ညာကလစ်နှိပ်ပါ

jump-present = ယခုသို့ ခုန်သွားရန်

jump-new = { $count ->
   *[other] မက်ဆေ့ချ်အသစ် { $count } စောင်
}

jump-new-many = မက်ဆေ့ချ်အသစ် 99+

share-choose-chat = ပို့ဆက်ရန် ချတ်ကို ရွေးပါ
