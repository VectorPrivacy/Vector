### bn: machine-drafted, awaiting review by native speakers.

day-today = আজ
day-yesterday = গতকাল

typing-dm = টাইপ করছেন...

typing-group = { $count ->
    [1] { $first } টাইপ করছেন...
    [2] { $first } ও { $second } টাইপ করছেন...
    [3] { $first }, { $second } ও { $third } টাইপ করছেন...
   *[other] কয়েকজন টাইপ করছেন...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> টাইপ করছেন
    [2] <b>{ $first }</b> ও <b>{ $second }</b> টাইপ করছেন
    [3] <b>{ $first }</b>, <b>{ $second }</b> ও <b>{ $third }</b> টাইপ করছেন
   *[other] কয়েকজন টাইপ করছেন
}

hidden-blocked = ব্লক করা বার্তা
hidden-unauthorized = অননুমোদিত প্রেরক
hidden-no-send = যেখানে পাঠানোর অনুমতি নেই সেখানে পোস্ট করা
hidden-timed-out = সাময়িক নিষেধ থাকা অবস্থায় পাঠানো
hidden-blocked-run = { $count ->
    [one] { $count }টি ব্লক করা বার্তা
   *[other] { $count }টি ব্লক করা বার্তা
}
hidden-hide = { $what } · লুকান

system-left = <b>{ $name }</b> চলে গেছেন
system-joined = <b>{ $name }</b> যোগ দিয়েছেন
system-joined-via = <b>{ $name }</b> { $link } দিয়ে যোগ দিয়েছেন
system-removed = <b>{ $name }</b>-কে সরিয়ে দেওয়া হয়েছে
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> ওয়ালপেপার বদলেছেন
   *[other] <b>{ $name }</b> { $count } বার ওয়ালপেপার বদলেছেন
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> ওয়ালপেপার সরিয়েছেন
   *[other] <b>{ $name }</b> { $count } বার ওয়ালপেপার সরিয়েছেন
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> পিনগুলো বদলেছেন
   *[other] <b>{ $name }</b> { $count } বার পিনগুলো বদলেছেন
}
system-timer-set = <b>{ $name }</b> স্বয়ংক্রিয় মুছে ফেলার টাইমার { $duration } করেছেন
system-timer-off = <b>{ $name }</b> স্বয়ংক্রিয় মুছে ফেলার টাইমার বন্ধ করেছেন
system-via-tip = { $name }-এর আমন্ত্রণ লিংক

compose-lock-blocked = বার্তা পাঠাতে আনব্লক করুন
compose-lock-dissolved = এই কমিউনিটি বিলুপ্ত করা হয়েছে।
compose-lock-no-permission = এই চ্যানেলে বার্তা পাঠানোর অনুমতি আপনার নেই
compose-lock-key-pending = এখানে পোস্ট করার কী আসছে
compose-lock-timed-out = { $until } পর্যন্ত আপনার সাময়িক নিষেধ রয়েছে

chat-end-blocked = ব্লক করা হয়েছে: তাদের কাছ থেকে নতুন বার্তা পাবেন না
chat-end-dissolved = মালিক এই কমিউনিটি বিলুপ্ত করেছেন।
chat-end-dissolved-named = { $name } মালিক কর্তৃক বিলুপ্ত করা হয়েছে।

wallpaper-remove-title = ওয়ালপেপার সরাবেন?
wallpaper-remove-text = এটি ওয়ালপেপার সরিয়ে ডিফল্ট থিমে ফিরিয়ে দেবে। এই পরিবর্তন আপনার কন্টাক্ট ও অন্যান্য ডিভাইসের সাথে সিঙ্ক হয়।
wallpaper-uploading = আপলোড হচ্ছে…
wallpaper-uploading-percent = আপলোড হচ্ছে… { $percent }%

block-user-title = ব্যবহারকারীকে ব্লক করুন
block-user-text = আপনি কি নিশ্চিত যে এই ব্যবহারকারীকে ব্লক করতে চান? তাদের কাছ থেকে আর ডিএম পাবেন না।

chat-notify-failed = নোটিফিকেশন সেটিংস
chat-mute-failed = মিউট

unread-jump-syncing = সিঙ্ক হচ্ছে…
unread-jump-syncing-percent = সিঙ্ক হচ্ছে… { $percent }%
unread-jump-unreachable = প্রথম না-পড়া বার্তায় পৌঁছানো যায়নি।

emoji-unavailable-title = ইমোজি পাওয়া যাচ্ছে না
emoji-unavailable-text = এই ইমোজি লোড করা যায়নি (হোস্ট অফলাইনে থাকতে পারে, অথবা ফাইলটি সরানো হয়েছে)।
emoji-unavailable-why = এই ইমোজি লোড করা যায়নি ({ $why })।

block-user-done = ব্যবহারকারী ব্লক হয়েছে
unblock-user-done = ব্যবহারকারী আনব্লক হয়েছে
unblock-user-title = ব্যবহারকারীকে আনব্লক করুন
unblock-user-text = আপনি কি নিশ্চিত যে { $name }-কে আনব্লক করতে চান?
request-accept-failed = গ্রহণ করা যায়নি
wallpaper-remove-failed = ওয়ালপেপার সরানো হয়নি
wallpaper-processing = ছবি প্রসেস হচ্ছে...
wallpaper-bad-image = এই ছবিটি ব্যবহার করা যায়নি
wallpaper-edit-mode = এডিট মোড চালু আছে।
wallpaper-static-title = শুধু স্থির ওয়ালপেপার
wallpaper-static-text = Vector-এর ওয়ালপেপার অ্যানিমেট হয় না। তাই আপনার ছবির প্রথম ফ্রেমটি ব্যবহার করা হয়েছে।
wallpaper-hidden-title = ব্যাকগ্রাউন্ড ওয়ালপেপার
wallpaper-hidden-text = আপনার ওয়ালপেপার সেট করা হয়েছে। এটি দেখতে চাইলে <b>সেটিংস → ডিসপ্লে → ব্যাকগ্রাউন্ড ওয়ালপেপার</b> চালু করুন।
wallpaper-not-sent = ওয়ালপেপার পাঠানো হয়নি

chat-notes = নোট
chat-notes-subtitle = নিজের জন্য এনক্রিপ্টেড নোট
chat-call = কল
chat-options = চ্যাট অপশন
chat-menu-self-destruct = স্বয়ংক্রিয় মুছে ফেলার টাইমার
chat-menu-auto-translate = স্বয়ংক্রিয় অনুবাদ
chat-menu-edit-channel = চ্যানেল সম্পাদনা
chat-menu-wallpaper-change = ওয়ালপেপার বদলান
chat-menu-wallpaper-remove = ওয়ালপেপার সরান

self-destruct-permanent = স্থায়ী
self-destruct-channel = চ্যানেলের টাইমার ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } বছর
   *[other] { $count } বছর
}
self-destruct-weeks = { $count ->
    [one] { $count } সপ্তাহ
   *[other] { $count } সপ্তাহ
}
self-destruct-days = { $count ->
    [one] { $count } দিন
   *[other] { $count } দিন
}
self-destruct-hours = { $count ->
    [one] { $count } ঘণ্টা
   *[other] { $count } ঘণ্টা
}
self-destruct-minutes = { $count ->
    [one] { $count } মিনিট
   *[other] { $count } মিনিট
}
self-destruct-seconds = { $count ->
    [one] { $count } সেকেন্ড
   *[other] { $count } সেকেন্ড
}

chat-timeline = বার্তা
day-divider = <b>{ $day }</b>, { $time }
history-loading = পুরোনো বার্তা লোড হচ্ছে…
history-failed = পুরোনো বার্তা লোড করা যায়নি
history-retry = আবার চেষ্টা করুন
chat-unread-divider = নতুন
chat-start-channel-title = #{ $name }-এ স্বাগতম
chat-start-channel = এটি চ্যানেলের শুরু।
chat-start-channel-alone = এটি চ্যানেলের একদম শুরু, হ্যালো বলুন! 👋
chat-start-limited = এটি আপনার ইতিহাসের শুরু।
chat-start-notes = এটি আপনার নোটের শুরু।
chat-start-dm = এটি আপনাদের কথোপকথনের শুরু।
unread-jump-lots = অনেক না-পড়া ইতিহাস রয়েছে: লোড করতে থাকবেন?
unread-jump-count = { NUMBER($count) }+ নতুন বার্তা

request-title = বার্তার অনুরোধ
request-load-pictures = মিডিয়া ও প্রোফাইল লোড করতে গ্রহণ করুন
request-load = মিডিয়া লোড করতে গ্রহণ করুন
request-block = ব্লক
request-accept = গ্রহণ করুন
emoji-why-cancelled = বাতিল হয়েছে
emoji-why-not-found = পাওয়া যায়নি
emoji-why-invalid = অবৈধ ছবি
emoji-why-too-large = ছবি অনেক বড়
emoji-why-no-cache = ক্যাশ ডিরেক্টরি নেই
emoji-why-bad-url = অবৈধ ইমোজি URL
emoji-why-integrity = ছবিটি অখণ্ডতা যাচাইয়ে ব্যর্থ হয়েছে
wallpaper-blur = ব্লার
wallpaper-brightness = উজ্জ্বলতা

react-by-1 = { $a } রিঅ্যাক্ট করেছেন
react-by-2 = { $a } ও { $b } রিঅ্যাক্ট করেছেন
react-by-3 = { $a }, { $b } ও { $c } রিঅ্যাক্ট করেছেন
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } ও আরও { $count } জন রিঅ্যাক্ট করেছেন
   *[other] { $a }, { $b }, { $c } ও আরও { $count } জন রিঅ্যাক্ট করেছেন
}
react-details = বিস্তারিত জানতে রাইট-ক্লিক করুন

jump-present = সর্বশেষ বার্তায় যান
jump-new = { $count ->
    [one] { $count }টি নতুন বার্তা
   *[other] { $count }টি নতুন বার্তা
}
jump-new-many = ৯৯+ নতুন বার্তা
share-choose-chat = ফরওয়ার্ড করার জন্য একটি চ্যাট বেছে নিন
