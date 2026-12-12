### bn: machine-drafted, awaiting review by native speakers.

moderation-title = মডারেশন
moderation-unnamed = কমিউনিটি
moderation-epoch = ইপক { $epoch }
moderation-close = বন্ধ করুন
moderation-tab-members = সদস্য
moderation-tab-policies = নীতিমালা
moderation-search = সদস্য খুঁজুন...

moderation-ago-unknown = অজানা
moderation-ago-seconds = { $count }সে
moderation-ago-minutes = { $count }মি
moderation-ago-hours = { $count }ঘ
moderation-ago-days = { $count }দি
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }ব

moderation-raid = { $count ->
    [one] রেইড: { $count }টি অ্যাকাউন্ট চিহ্নিত।
   *[other] রেইড: { $count }টি অ্যাকাউন্ট চিহ্নিত।
}
moderation-raid-cohort = { $count } জন পোস্ট করেছে “{ $sample }”।
moderation-raid-burst = { $count } জন একে অপরের { $span }-এর মধ্যে যোগ দিয়েছে।
moderation-raid-unticked = তারা টিকহীন অবস্থায় শুরু হয়, তাই তাদেরই সরানো হচ্ছে।
moderation-publishing = প্রকাশ হচ্ছে। শেষ না হওয়া পর্যন্ত এটি খোলা রাখুন।

moderation-stat-members = সদস্য
moderation-stat-trusted = বিশ্বস্ত
moderation-stat-staff = স্টাফ
moderation-stat-flagged = চিহ্নিত

moderation-filter-all = সবাই
moderation-filter-removing = সরানো হচ্ছে
moderation-filter-staying = থাকছে
moderation-kept-note = ডিফল্টভাবে সবাই থাকে। পরের রোটেশনে কাউকে বাদ দিতে তার টিক তুলে দিন।
moderation-no-match = কোনো সদস্য মেলেনি।
moderation-protected = সুরক্ষিত
moderation-badge-owner = মালিক
moderation-badge-you = আপনি
moderation-badge-staff = স্টাফ
moderation-badge-regular = নিয়মিত
moderation-badge-check = যাচাই
moderation-meta-here = এখানে <b>{ $age }</b>
moderation-meta-age-unknown = বয়স অজানা
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b>টি বার্তা
   *[other] <b>{ $count }</b>টি বার্তা
}
moderation-meta-distinct = <b>{ $count }</b>টি ভিন্ন
moderation-meta-via = { $label } দিয়ে

moderation-staying = <b>{ $count }</b> জন থাকছে
moderation-removing = <b>{ $count }</b> জনকে সরানো হচ্ছে
moderation-banlist = নিষেধাজ্ঞা তালিকা { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count }টি আমন্ত্রণ বাতিল করুন
   *[other] { $count }টি আমন্ত্রণ বাতিল করুন
}
moderation-no-invites = কোনো আমন্ত্রণ লিংক নেই
moderation-remove-rotate = { $count } জনকে সরিয়ে রোটেট করুন
moderation-rotate = কী রোটেট করুন
moderation-ban-rotate-count = { $count } জনকে নিষিদ্ধ করে রোটেট করুন
moderation-ban-rotate = নিষিদ্ধ করে রোটেট করুন
moderation-banlist-full = { $room ->
    [one] নিষেধাজ্ঞা তালিকায় { $max } জন ধরে; মাত্র { $room }টি জায়গা খালি। বরং রোটেট করুন: এর কোনো সীমা নেই।
   *[other] নিষেধাজ্ঞা তালিকায় { $max } জন ধরে; মাত্র { $room }টি জায়গা খালি। বরং রোটেট করুন: এর কোনো সীমা নেই।
}

moderation-revoke-title = সব আমন্ত্রণ লিংক বাতিল করুন
moderation-revoke-text = { $count ->
    [one] পাবলিক আমন্ত্রণ লিংকটি অকার্যকর করবেন? এটি যার কাছে আছে সে আর যোগ দিতে পারবে না। বিদ্যমান সদস্যরা প্রভাবিত হবেন না।
   *[other] সব { $count }টি পাবলিক আমন্ত্রণ লিংক অকার্যকর করবেন? এগুলোর যেকোনোটি যার কাছে আছে সে আর যোগ দিতে পারবে না। বিদ্যমান সদস্যরা প্রভাবিত হবেন না।
}
moderation-remove-title = সদস্য সরিয়ে রোটেট করুন
moderation-remove-text = { $count ->
    [one] কমিউনিটি থেকে { $count } জন সদস্যকে সরান, তারপর একটি নতুন ইপক তৈরি করুন যা শুধু বাকি { $kept } জন অনুসরণ করতে পারবে। তাদের সবার সদস্য তালিকা থেকে বাদ দেওয়া হয় এবং প্রবেশাধিকার হারায়, নিষিদ্ধ না হয়েই।
   *[other] কমিউনিটি থেকে { $count } জন সদস্যকে সরান, তারপর একটি নতুন ইপক তৈরি করুন যা শুধু বাকি { $kept } জন অনুসরণ করতে পারবে। তাদের সবার সদস্য তালিকা থেকে বাদ দেওয়া হয় এবং প্রবেশাধিকার হারায়, নিষিদ্ধ না হয়েই।
}
moderation-remove-slow = এটি প্রতি সদস্যের জন্য একটি করে অপসারণ প্রকাশ করে, তাই { $count } জনের জন্য কিছুটা সময় লাগবে।
moderation-rotate-title = কী রোটেট করুন
moderation-rotate-text = এই মুহূর্তে কমিউনিটিতে থাকা সবার জন্য একটি নতুন ইপক তৈরি করুন। কোনো আমন্ত্রণ লিংক ফাঁস হলেও সদস্যরা সবাই আসল হলে এটি ব্যবহার করুন।
moderation-links-live = { $count ->
    [one] ১টি আমন্ত্রণ লিংক এখনও সচল। এটি যার কাছে আছে সে এর ঠিক পরেই আবার যোগ দিতে পারবে। আগে এটি বাতিল করুন।
   *[other] { $count }টি আমন্ত্রণ লিংক এখনও সচল। এগুলোর কোনোটি যার কাছে আছে সে এর ঠিক পরেই আবার যোগ দিতে পারবে। আগে এগুলো বাতিল করুন।
}
moderation-ban-title = নিষিদ্ধ করে রোটেট করুন
moderation-ban-text = { $count ->
    [one] { $count } জন সদস্যকে নিষিদ্ধ করে তাদের বাদ দিয়ে কী রোটেট করুন। তাদের নিষেধাজ্ঞা তালিকায় যোগ করা হয়, সব ভূমিকা কেড়ে নেওয়া হয়, এবং নিষেধাজ্ঞা না তোলা পর্যন্ত তারা আবার যোগ দিতে পারে না।
   *[other] { $count } জন সদস্যকে নিষিদ্ধ করে তাদের বাদ দিয়ে কী রোটেট করুন। তাদের নিষেধাজ্ঞা তালিকায় যোগ করা হয়, সব ভূমিকা কেড়ে নেওয়া হয়, এবং নিষেধাজ্ঞা না তোলা পর্যন্ত তারা আবার যোগ দিতে পারে না।
}

moderation-revoking = আমন্ত্রণ লিংক বাতিল হচ্ছে…
moderation-revoked = { $count ->
    [one] { $count }টি আমন্ত্রণ লিংক বাতিল হয়েছে
   *[other] { $count }টি আমন্ত্রণ লিংক বাতিল হয়েছে
}
moderation-revoked-some = { $count }টি বাতিল হয়েছে, { $failed }টি ব্যর্থ
moderation-revoke-failed = বাতিল করা যায়নি
moderation-banning = { $count } জনকে নিষিদ্ধ করা হচ্ছে…
moderation-removing-progress = সরানো হচ্ছে { $done }/{ $total }
moderation-removing-percent = { $percent }% — শেষ না হওয়া পর্যন্ত এটি খোলা রাখুন।
moderation-rotating = কী রোটেট হচ্ছে…
moderation-banned = { $count } জনকে নিষিদ্ধ করে রোটেট করা হয়েছে।
moderation-removed = { $count } জনকে সরিয়ে রোটেট করা হয়েছে।
moderation-removed-refused = { $count } জনকে সরিয়ে রোটেট করা হয়েছে। { $refused } জন প্রত্যাখ্যান করেছে।
moderation-rotated = কী রোটেট হয়েছে।
moderation-ban-failed = নিষিদ্ধ করা যায়নি
moderation-ban-unrotated = নিষিদ্ধ করা হয়েছে, কিন্তু কী রোটেট হয়নি
moderation-ban-unrotated-text = { $count ->
    [one] { $count }টি অ্যাকাউন্ট নিষিদ্ধ এবং পোস্ট করতে পারবে না। রোটেশন না হওয়া পর্যন্ত তার কাছে বর্তমান কী আছে এবং সে পড়তে পারবে। শেষ করতে কী রোটেট করুন ব্যবহার করুন।
   *[other] { $count }টি অ্যাকাউন্ট নিষিদ্ধ এবং পোস্ট করতে পারবে না। রোটেশন না হওয়া পর্যন্ত তাদের কাছে বর্তমান কী আছে এবং তারা পড়তে পারবে। শেষ করতে কী রোটেট করুন ব্যবহার করুন।
}
moderation-remove-failed = অপসারণ সম্পন্ন করা যায়নি
moderation-no-data = কোনো মডারেশন ডেটা নেই।
