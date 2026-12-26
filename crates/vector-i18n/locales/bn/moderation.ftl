### bn: machine-drafted, awaiting review by native speakers.

moderation-title = মডারেশন
moderation-unnamed = কমিউনিটি
moderation-epoch = এনক্রিপশন কি নং { $epoch }
moderation-close = বন্ধ করুন
moderation-tab-members = সদস্য
moderation-tab-policies = নিয়ম
moderation-search = সদস্য খুঁজুন...

moderation-ago-unknown = অজানা
moderation-ago-seconds = { $count }সে
moderation-ago-minutes = { $count }মি
moderation-ago-hours = { $count }ঘ
moderation-ago-days = { $count } দিন
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } বছর

moderation-raid = { $count ->
    [one] রেইড: { $count }টি অ্যাকাউন্ট সন্দেহজনক।
   *[other] রেইড: { $count }টি অ্যাকাউন্ট সন্দেহজনক।
}
moderation-raid-cohort = { $count } জন পোস্ট করেছেন “{ $sample }”।
moderation-raid-burst = { $span } সময়ের মধ্যে { $count } জন যোগ দিয়েছেন।
moderation-raid-unticked = এগুলোতে শুরু থেকেই টিক নেই, অর্থাৎ এগুলোই সরানো হবে।
moderation-publishing = পাঠানো হচ্ছে। শেষ না হওয়া পর্যন্ত এটি খোলা রাখুন।

moderation-stat-members = সদস্য
moderation-stat-trusted = বিশ্বস্ত
moderation-stat-staff = স্টাফ
moderation-stat-flagged = সন্দেহজনক

moderation-filter-all = সবাই
moderation-filter-removing = বাদ যাচ্ছেন
moderation-filter-staying = থাকছেন
moderation-kept-note = শুরুতে সবাইকেই রাখা হয়। কাউকে বাদ দিতে টিক তুলে দিন, পরেরবার এনক্রিপশন কি বদলালেই তিনি বাদ পড়বেন।
moderation-no-match = কোনো সদস্য পাওয়া যায়নি।
moderation-protected = সুরক্ষিত
moderation-badge-owner = মালিক
moderation-badge-you = আপনি
moderation-badge-staff = স্টাফ
moderation-badge-regular = নিয়মিত
moderation-badge-check = যাচাই দরকার
moderation-meta-here = আছেন <b>{ $age }</b>
moderation-meta-age-unknown = কত দিন আছেন জানা নেই
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b>টি মেসেজ
   *[other] <b>{ $count }</b>টি মেসেজ
}
moderation-meta-distinct = <b>{ $count }</b>টি আলাদা
moderation-meta-via = লিংক: { $label }

moderation-staying = <b>{ $count }</b> জন থাকছেন
moderation-removing = <b>{ $count }</b> জন বাদ যাচ্ছেন
moderation-banlist = ব্যান তালিকা { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count }টি আমন্ত্রণ বাতিল করুন
   *[other] { $count }টি আমন্ত্রণ বাতিল করুন
}
moderation-no-invites = কোনো আমন্ত্রণ লিংক নেই
moderation-remove-rotate = { $count } জনকে সরিয়ে এনক্রিপশন কি বদলান
moderation-rotate = এনক্রিপশন কি বদলান
moderation-ban-rotate-count = { $count } জনকে ব্যান করে এনক্রিপশন কি বদলান
moderation-ban-rotate = ব্যান করে এনক্রিপশন কি বদলান
moderation-banlist-full = { $room ->
    [one] ব্যান তালিকায় { $max } জনের জায়গা; আর মাত্র { $room }টি খালি। বরং এনক্রিপশন কি বদলান: তাতে কোনো সীমা নেই।
   *[other] ব্যান তালিকায় { $max } জনের জায়গা; আর মাত্র { $room }টি খালি। বরং এনক্রিপশন কি বদলান: তাতে কোনো সীমা নেই।
}

moderation-revoke-title = সব আমন্ত্রণ লিংক বাতিল করুন
moderation-revoke-text = { $count ->
    [one] পাবলিক আমন্ত্রণ লিংকটি বাতিল করবেন? এটি যাঁদের কাছে আছে, তাঁরা আর যোগ দিতে পারবেন না। এখনকার সদস্যদের উপর কোনো প্রভাব পড়বে না।
   *[other] { $count }টি পাবলিক আমন্ত্রণ লিংকের সবগুলো বাতিল করবেন? এগুলো যাঁদের কাছে আছে, তাঁরা আর যোগ দিতে পারবেন না। এখনকার সদস্যদের উপর কোনো প্রভাব পড়বে না।
}
moderation-remove-title = সদস্যদের সরিয়ে এনক্রিপশন কি বদলান
moderation-remove-text = { $count ->
    [one] কমিউনিটি থেকে { $count } জন সদস্যকে সরিয়ে নতুন এনক্রিপশন কি তৈরি করা হবে, যা শুধু বাকি { $kept } জন পাবেন। যাঁদের সরানো হবে, তাঁরা সবার সদস্য তালিকা থেকে মুছে যাবেন এবং আর কিছু দেখতে পারবেন না, তবে ব্যান হবেন না।
   *[other] কমিউনিটি থেকে { $count } জন সদস্যকে সরিয়ে নতুন এনক্রিপশন কি তৈরি করা হবে, যা শুধু বাকি { $kept } জন পাবেন। যাঁদের সরানো হবে, তাঁরা সবার সদস্য তালিকা থেকে মুছে যাবেন এবং আর কিছু দেখতে পারবেন না, তবে ব্যান হবেন না।
}
moderation-remove-slow = প্রত্যেক সদস্যকে আলাদা করে সরাতে হয়, তাই { $count } জনের জন্য কিছুটা সময় লাগবে।
moderation-rotate-title = এনক্রিপশন কি বদলান
moderation-rotate-text = এই মুহূর্তে কমিউনিটিতে যাঁরা আছেন, সবার জন্য নতুন এনক্রিপশন কি তৈরি করা হবে। আমন্ত্রণ লিংক ফাঁস হয়ে গেলে, অথচ সদস্যরা সবাই আসল হলে, এটি ব্যবহার করুন।
moderation-links-live = { $count ->
    [one] ১টি আমন্ত্রণ লিংক এখনও চালু আছে। এটি যাঁর কাছে আছে, তিনি এর পরপরই আবার ঢুকে পড়তে পারবেন। আগে এটি বাতিল করুন।
   *[other] { $count }টি আমন্ত্রণ লিংক এখনও চালু আছে। এগুলো যাঁদের কাছে আছে, তাঁরা এর পরপরই আবার ঢুকে পড়তে পারবেন। আগে এগুলো বাতিল করুন।
}
moderation-ban-title = ব্যান করে এনক্রিপশন কি বদলান
moderation-ban-text = { $count ->
    [one] { $count } জন সদস্যকে ব্যান করে এনক্রিপশন কি বদলে ফেলা হবে, নতুনটি তাঁরা পাবেন না। তাঁরা ব্যান তালিকায় যাবেন, তাঁদের সব রোল কেড়ে নেওয়া হবে, আর ব্যান না তোলা পর্যন্ত আবার যোগ দিতে পারবেন না।
   *[other] { $count } জন সদস্যকে ব্যান করে এনক্রিপশন কি বদলে ফেলা হবে, নতুনটি তাঁরা পাবেন না। তাঁরা ব্যান তালিকায় যাবেন, তাঁদের সব রোল কেড়ে নেওয়া হবে, আর ব্যান না তোলা পর্যন্ত আবার যোগ দিতে পারবেন না।
}

moderation-revoking = আমন্ত্রণ লিংক বাতিল হচ্ছে…
moderation-revoked = { $count ->
    [one] { $count }টি আমন্ত্রণ লিংক বাতিল হয়েছে
   *[other] { $count }টি আমন্ত্রণ লিংক বাতিল হয়েছে
}
moderation-revoked-some = { $count }টি বাতিল হয়েছে, { $failed }টি করা যায়নি
moderation-revoke-failed = বাতিল করা যায়নি
moderation-banning = { $count } জনকে ব্যান করা হচ্ছে…
moderation-removing-progress = সরানো হচ্ছে { $done }/{ $total }
moderation-removing-percent = { $percent }% — শেষ না হওয়া পর্যন্ত এটি খোলা রাখুন।
moderation-rotating = এনক্রিপশন কি বদলানো হচ্ছে…
moderation-banned = { $count } জনকে ব্যান করে এনক্রিপশন কি বদলানো হয়েছে।
moderation-removed = { $count } জনকে সরিয়ে এনক্রিপশন কি বদলানো হয়েছে।
moderation-removed-refused = { $count } জনকে সরিয়ে এনক্রিপশন কি বদলানো হয়েছে। { $refused } জনকে সরানো যায়নি।
moderation-rotated = এনক্রিপশন কি বদলানো হয়েছে।
moderation-ban-failed = ব্যান করা যায়নি
moderation-ban-unrotated = ব্যান হয়েছে, কিন্তু এনক্রিপশন কি বদলানো যায়নি
moderation-ban-unrotated-text = { $count ->
    [one] { $count }টি অ্যাকাউন্ট ব্যান হয়েছে, এখানে আর পোস্ট করতে পারবে না। তবে এখনকার এনক্রিপশন কি এখনও তাদের কাছে আছে, তাই সেটি বদলানোর আগ পর্যন্ত মেসেজ পড়তে পারবে। কাজটি শেষ করতে “এনক্রিপশন কি বদলান” চাপুন।
   *[other] { $count }টি অ্যাকাউন্ট ব্যান হয়েছে, এখানে আর পোস্ট করতে পারবে না। তবে এখনকার এনক্রিপশন কি এখনও তাদের কাছে আছে, তাই সেটি বদলানোর আগ পর্যন্ত মেসেজ পড়তে পারবে। কাজটি শেষ করতে “এনক্রিপশন কি বদলান” চাপুন।
}
moderation-remove-failed = সদস্যদের সরানোর কাজ শেষ করা যায়নি
moderation-no-data = মডারেশনের কোনো তথ্য নেই।
