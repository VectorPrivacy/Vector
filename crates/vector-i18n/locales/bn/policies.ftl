### bn: machine-drafted, awaiting review by native speakers.

policies-relaxed = শিথিল
    .desc = কিছু বলার আগে একটি বার্তায় দুটি মিল, কম আত্মবিশ্বাসে।
policies-balanced = সুষম
    .desc = একটি মিলই যথেষ্ট, এই টেমপ্লেটের নিজস্ব আত্মবিশ্বাসে।
policies-strict = কড়া
    .desc = একটি মিলই যথেষ্ট, বেশি আত্মবিশ্বাসে।
policies-sensitivity = সংবেদনশীলতা
policies-sensitivity-intro = সংবেদনশীলতা ঠিক করে একটি নিয়ম সক্রিয় হতে কতটা লাগে, এবং ফলাফল কতটা নিশ্চিত।
policies-sensitivity-relaxed = শিথিল: একটি বার্তায় দুটি মিল, কম আত্মবিশ্বাসে।
policies-sensitivity-balanced = সুষম: একটি মিল, টেমপ্লেটের নিজস্ব আত্মবিশ্বাসে।
policies-sensitivity-strict = কড়া: একটি মিল, বেশি আত্মবিশ্বাসে।

policies-not-ready = এই নীতি এখনও প্রস্তুত নয়।
policies-no-rules = প্রিভিউ করার আগে অন্তত একটি নিয়ম যোগ করুন।
policies-no-domains = আপনার একটি নিয়মে কোনো ডোমেইন নেই।
policies-no-words = আপনার একটি নিয়মে কোনো শব্দ নেই।
policies-invalid = এই নীতি বৈধ নয়।
policies-save-failed = নীতি সংরক্ষণ করা যায়নি

policies-builtin = Vector-এর ডিফল্ট
policies-builtin-running = রেইড ঢেউয়ের দিকে নজর রাখছে · চলছে
policies-builtin-replaced = নিচে আপনার নিজের সংস্করণ দিয়ে প্রতিস্থাপিত।
policies-inspect = নিয়মগুলো দেখুন
policies-active = { $count ->
    [one] { $count }টি নিয়ম · সক্রিয়
   *[other] { $count }টি নিয়ম · সক্রিয়
}
policies-paused = { $count ->
    [one] { $count }টি নিয়ম · স্থগিত
   *[other] { $count }টি নিয়ম · স্থগিত
}
policies-not-running = চলছে না: { $reason }
policies-not-running-invalid = চলছে না: অবৈধ

policies-templates = একটি টেমপ্লেট থেকে শুরু করুন
policies-catches = ধরে: { $example }
policies-after-another = শুধু অন্য নিয়ম সক্রিয় হওয়ার পর
policies-no-channels = এই কমিউনিটিতে কোনো চ্যানেল নেই।
policies-loading-channels = চ্যানেল লোড হচ্ছে…
policies-words-placeholder = প্রতি লাইনে একটি শব্দ
policies-spoiler-placeholder = স্পয়লার ফিল্টার

policies-preview-failed = প্রস্তুত নয়: { $reason }
policies-preview-head = গত ৭ দিনে এটি { $count ->
    [one] <b>{ $count }</b> জন সদস্যকে
   *[other] <b>{ $count }</b> জন সদস্যকে
} চিহ্নিত করত এবং { $cited ->
    [one] <b>{ $cited }</b>টি বার্তা
   *[other] <b>{ $cited }</b>টি বার্তা
} উদ্ধৃত করত।
policies-preview-nothing = { $count ->
    [one] { $count }টি বার্তার বিপরীতে যাচাই করা হয়েছে, এবং কিছুই এই নিয়ম সক্রিয় করেনি। সাধারণত ভালো খবর, তবে এর মানে প্রিভিউ বলতে পারে না নিয়মটি কাজ করে কি না। কেউ ব্যবহার করেছে এমন একটি শব্দ চেষ্টা করুন।
   *[other] { $count }টি বার্তার বিপরীতে যাচাই করা হয়েছে, এবং কিছুই এই নিয়ম সক্রিয় করেনি। সাধারণত ভালো খবর, তবে এর মানে প্রিভিউ বলতে পারে না নিয়মটি কাজ করে কি না। কেউ ব্যবহার করেছে এমন একটি শব্দ চেষ্টা করুন।
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count }টি বার্তা)
   *[other] { $name } ({ $count }টি বার্তা)
}
policies-shielded = { $count ->
    [one] { $count } জন বিশ্বস্ত সদস্যও এই নিয়মের সাথে মিলেছে এবং শুধু তার মর্যাদার কারণে রেহাই পেয়েছে: { $names }। এই নিয়ম রেইডারদের জন্য হলে এটি সাধারণ কথোপকথন ধরছে।
   *[other] { $count } জন বিশ্বস্ত সদস্যও এই নিয়মের সাথে মিলেছে এবং শুধু তাদের মর্যাদার কারণে রেহাই পেয়েছে: { $names }। এই নিয়ম রেইডারদের জন্য হলে এটি সাধারণ কথোপকথন ধরছে।
}
policies-unchecked = এখানে যাচাই করা হয়নি: { $rules }
policies-suspected = { $score } · সন্দেহভাজন
policies-provable = { $score } · প্রমাণযোগ্য
policies-checking = আসল ইতিহাস যাচাই হচ্ছে…
policies-preview = আসল ইতিহাসে প্রিভিউ
policies-enable = এই নীতি চালু করুন
policies-preview-first = চালু করার আগে প্রিভিউ করুন
