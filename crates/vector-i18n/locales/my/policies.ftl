### my: machine-drafted, awaiting review by native speakers.

policies-relaxed = ပျော့ပျောင်း
    .desc = တစ်ခုခုမပြောမီ မက်ဆေ့ချ်တစ်ခုတွင် နှစ်ကြိမ် တွေ့ရမည်၊ ယုံကြည်မှု နိမ့်သည်။

policies-balanced = မျှတ
    .desc = တစ်ကြိမ်တွေ့လျှင် လုံလောက်သည်၊ ဤပုံစံ၏ ကိုယ်ပိုင်ယုံကြည်မှုဖြင့်။

policies-strict = တင်းကျပ်
    .desc = တစ်ကြိမ်တွေ့လျှင် လုံလောက်သည်၊ ယုံကြည်မှု မြင့်သည်။

policies-sensitivity = အထိခိုက်မခံမှု

policies-sensitivity-intro = အထိခိုက်မခံမှုက စည်းမျဉ်းတစ်ခုကို အလုပ်လုပ်စေရန် ဘယ်လောက်လိုကြောင်းနှင့် ရလဒ်၏ ယုံကြည်မှုကို သတ်မှတ်သည်။

policies-sensitivity-relaxed = ပျော့ပျောင်း: မက်ဆေ့ချ်တစ်ခုတွင် နှစ်ကြိမ်တွေ့ရမည်၊ ယုံကြည်မှု နိမ့်သည်။

policies-sensitivity-balanced = မျှတ: တစ်ကြိမ်တွေ့လျှင်၊ ပုံစံ၏ ကိုယ်ပိုင်ယုံကြည်မှုဖြင့်။

policies-sensitivity-strict = တင်းကျပ်: တစ်ကြိမ်တွေ့လျှင်၊ ယုံကြည်မှု မြင့်သည်။

policies-not-ready = ဤမူဝါဒ မအဆင်သင့်သေးပါ။

policies-no-rules = ကြိုကြည့်မည့်အစား စည်းမျဉ်းတစ်ခုခု အနည်းဆုံး ထည့်ပါ။

policies-no-domains = သင့်စည်းမျဉ်းတစ်ခုတွင် ဒိုမိန်း မပါပါ။

policies-no-words = သင့်စည်းမျဉ်းတစ်ခုတွင် စကားလုံး မပါပါ။

policies-invalid = ဤမူဝါဒသည် မမှန်ကန်ပါ။

policies-save-failed = မူဝါဒကို မသိမ်းနိုင်ပါ

policies-builtin = Vector ၏ မူလများ

policies-builtin-running = raid လှိုင်းများကို စောင့်ကြည့်နေသည် · အလုပ်လုပ်နေသည်

policies-builtin-replaced = အောက်ပါ သင့်ကိုယ်ပိုင်ဗားရှင်းဖြင့် အစားထိုးထားသည်။

policies-inspect = စည်းမျဉ်းများ ကြည့်ရန်

policies-active = { $count ->
   *[other] စည်းမျဉ်း { $count } ခု · အလုပ်လုပ်နေသည်
}

policies-paused = { $count ->
   *[other] စည်းမျဉ်း { $count } ခု · ခဏရပ်ထားသည်
}

policies-not-running = အလုပ်မလုပ်ပါ: { $reason }

policies-not-running-invalid = အလုပ်မလုပ်ပါ: မမှန်ကန်ပါ

policies-templates = ပုံစံတစ်ခုမှ စတင်ရန်

policies-catches = ဖမ်းမိမည့်အရာ: { $example }

policies-after-another = အခြားစည်းမျဉ်းတစ်ခု အလုပ်လုပ်ပြီးမှသာ

policies-no-channels = ဤအသိုင်းအဝိုင်းတွင် ချန်နယ် မရှိပါ။

policies-loading-channels = ချန်နယ်များ ဖွင့်နေသည်…

policies-words-placeholder = တစ်ကြောင်းလျှင် စကားလုံးတစ်လုံး

policies-spoiler-placeholder = ဖော်ထုတ်ချက် စစ်ထုတ်မှု

policies-preview-failed = မအဆင်သင့်ပါ: { $reason }

policies-preview-head = လွန်ခဲ့သော ၇ ရက်အတွင်း ဤစည်းမျဉ်းက အဖွဲ့ဝင် { $count ->
   *[other] <b>{ $count }</b> ဦး
} ကို အလံပြမည်ဖြစ်ပြီး မက်ဆေ့ချ် { $cited ->
   *[other] <b>{ $cited }</b> စောင်
} ကို ကိုးကားမည်ဖြစ်သည်။

policies-preview-nothing = { $count ->
   *[other] မက်ဆေ့ချ် { $count } စောင်ကို စစ်ဆေးခဲ့ပြီး ဤစည်းမျဉ်းကို မည်သည့်အရာမျှ မလှုပ်ရှားစေခဲ့ပါ။ များသောအားဖြင့် သတင်းကောင်းဖြစ်သော်လည်း စည်းမျဉ်း အလုပ်လုပ်မလုပ် ကြိုကြည့်ချက်က မပြောနိုင်ပါ။ တစ်စုံတစ်ဦး သုံးဖူးကြောင်း သိသော စကားလုံးကို စမ်းကြည့်ပါ။
}

policies-shielded-name = { $count ->
   *[other] { $name } (မက်ဆေ့ချ် { $count })
}

policies-shielded = { $count ->
   *[other] ယုံကြည်ရသော အဖွဲ့ဝင် { $count } ဦးလည်း ဤစည်းမျဉ်းနှင့် ကိုက်ညီသော်လည်း ၎င်းတို့၏ အဆင့်အတန်းကြောင့်သာ ကျော်လွှားခဲ့သည်: { $names }။ ဤစည်းမျဉ်းသည် raid ပြုသူများအတွက် ဖြစ်လျှင် ပုံမှန်စကားဝိုင်းကို ဖမ်းမိနေသည်။
}

policies-unchecked = ဤနေရာတွင် မစစ်ဆေးပါ: { $rules }

policies-suspected = { $score } · သံသယရှိ

policies-provable = { $score } · သက်သေပြနိုင်

policies-checking = အစစ်အမှန်မှတ်တမ်းကို စစ်ဆေးနေသည်…

policies-preview = အစစ်အမှန်မှတ်တမ်းဖြင့် ကြိုကြည့်ရန်

policies-enable = ဤမူဝါဒကို ဖွင့်ရန်

policies-preview-first = မဖွင့်မီ ကြိုကြည့်ပါ
