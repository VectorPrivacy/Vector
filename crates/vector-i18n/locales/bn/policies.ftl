### bn: machine-drafted, awaiting review by native speakers.

policies-relaxed = হালকা
    .desc = এক মেসেজে দুবার মিললে তবেই জানায়, তা-ও কম নিশ্চয়তা নিয়ে।
policies-balanced = মাঝারি
    .desc = একবার মিললেই জানায়, টেমপ্লেটের নিজের মাত্রার নিশ্চয়তা নিয়ে।
policies-strict = কড়া
    .desc = একবার মিললেই জানায়, বেশি নিশ্চয়তা নিয়ে।
policies-sensitivity = কড়াকড়ি
policies-sensitivity-intro = কতটা মিললে একটি শর্ত কাজ করবে, আর ফলাফল কতটা নিশ্চিত ধরা হবে, কড়াকড়ি তা ঠিক করে।
policies-sensitivity-relaxed = হালকা: এক মেসেজে দুবার মিললে, কম নিশ্চয়তা।
policies-sensitivity-balanced = মাঝারি: একবার মিললেই, টেমপ্লেটের নিজের মাত্রার নিশ্চয়তা।
policies-sensitivity-strict = কড়া: একবার মিললেই, বেশি নিশ্চয়তা।

policies-not-ready = নিয়মটি এখনও তৈরি হয়নি।
policies-no-rules = প্রিভিউ দেখার আগে অন্তত একটি শর্ত যোগ করুন।
policies-no-domains = আপনার একটি শর্তে কোনো ডোমেইন দেওয়া নেই।
policies-no-words = আপনার একটি শর্তে কোনো শব্দ দেওয়া নেই।
policies-invalid = নিয়মটিতে ভুল আছে।
policies-save-failed = নিয়মটি সেভ করা যায়নি

policies-builtin = Vector-এর ডিফল্ট
policies-builtin-running = দল বেঁধে রেইড হচ্ছে কি না নজর রাখছে · চলছে
policies-builtin-replaced = এর জায়গায় নিচে আপনার নিজেরটি চলছে।
policies-inspect = শর্তগুলো দেখুন
policies-active = { $count ->
    [one] { $count }টি শর্ত · চালু
   *[other] { $count }টি শর্ত · চালু
}
policies-paused = { $count ->
    [one] { $count }টি শর্ত · থামানো
   *[other] { $count }টি শর্ত · থামানো
}
policies-not-running = চলছে না: { $reason }
policies-not-running-invalid = চলছে না: ভুল আছে

policies-templates = একটি টেমপ্লেট থেকে শুরু করুন
policies-catches = যা ধরবে: { $example }
policies-after-another = শুধু অন্য কোনো শর্ত মিলে গেলে
policies-no-channels = এই কমিউনিটিতে কোনো চ্যানেল নেই।
policies-loading-channels = চ্যানেল লোড হচ্ছে…
policies-words-placeholder = প্রতি লাইনে একটি শব্দ
policies-spoiler-placeholder = স্পয়লার ফিল্টার

policies-preview-failed = এখনও তৈরি নয়: { $reason }
policies-preview-head = এটি চালু থাকলে গত ৭ দিনে { $count ->
    [one] <b>{ $count }</b> জন সদস্য
   *[other] <b>{ $count }</b> জন সদস্য
} ধরা পড়তেন, { $cited ->
    [one] <b>{ $cited }</b>টি মেসেজের
   *[other] <b>{ $cited }</b>টি মেসেজের
} কারণে।
policies-preview-nothing = { $count ->
    [one] { $count }টি মেসেজ যাচাই করা হয়েছে, একটিও এই নিয়মে ধরা পড়েনি। সাধারণত এটি ভালো খবর, তবে নিয়মটি আদৌ কাজ করে কি না তা এই প্রিভিউ থেকে বোঝা যাবে না। কেউ আগে ব্যবহার করেছেন এমন একটি শব্দ দিয়ে দেখুন।
   *[other] { $count }টি মেসেজ যাচাই করা হয়েছে, একটিও এই নিয়মে ধরা পড়েনি। সাধারণত এটি ভালো খবর, তবে নিয়মটি আদৌ কাজ করে কি না তা এই প্রিভিউ থেকে বোঝা যাবে না। কেউ আগে ব্যবহার করেছেন এমন একটি শব্দ দিয়ে দেখুন।
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count }টি মেসেজ)
   *[other] { $name } ({ $count }টি মেসেজ)
}
policies-shielded = { $count ->
    [one] { $count } জন বিশ্বস্ত সদস্যও এই নিয়মে মিলেছেন, শুধু বিশ্বস্ত বলেই ছাড় পেয়েছেন: { $names }। নিয়মটি রেইডারদের জন্য হলে, এটি সাধারণ কথাবার্তাও ধরছে।
   *[other] { $count } জন বিশ্বস্ত সদস্যও এই নিয়মে মিলেছেন, শুধু বিশ্বস্ত বলেই ছাড় পেয়েছেন: { $names }। নিয়মটি রেইডারদের জন্য হলে, এটি সাধারণ কথাবার্তাও ধরছে।
}
policies-unchecked = এখানে যাচাই হয়নি: { $rules }
policies-suspected = { $score } · সন্দেহ
policies-provable = { $score } · প্রমাণ আছে
policies-checking = আসল মেসেজ দিয়ে যাচাই হচ্ছে…
policies-preview = আসল মেসেজে প্রিভিউ
policies-enable = নিয়মটি চালু করুন
policies-preview-first = চালু করার আগে প্রিভিউ দেখুন
