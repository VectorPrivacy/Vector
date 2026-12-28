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
   *[other] { $count } জন টাইপ করছেন
}
doing-recording = <b>{ $name }</b> ভয়েস মেসেজ রেকর্ড করছেন
doing-recording-short = <b>{ $name }</b> রেকর্ড করছেন
doing-sending-file = <b>{ $name }</b> ফাইল পাঠাচ্ছেন
doing-sending-image = <b>{ $name }</b> ছবি পাঠাচ্ছেন
doing-sending-video = <b>{ $name }</b> ভিডিও পাঠাচ্ছেন
doing-sending-audio = <b>{ $name }</b> অডিও ফাইল পাঠাচ্ছেন
doing-sending-voice = <b>{ $name }</b> ভয়েস মেসেজ পাঠাচ্ছেন
doing-and-others = { $said }, { $count ->
    [one] আরও { $count } জন টাইপ করছেন
   *[other] আরও { $count } জন টাইপ করছেন
}
doing-as-yapping = <b>{ $name }</b> বকবক করছেন
doing-as-scribing = <b>{ $name }</b> কলম চালাচ্ছেন
doing-as-pondering = <b>{ $name }</b> ভাবনায় ডুবে
doing-as-waffling = <b>{ $name }</b> প্যাঁচাল পাড়ছেন
doing-as-spilling-tea = <b>{ $name }</b> গসিপ ছাড়ছেন
doing-as-ranting = <b>{ $name }</b> ঝাল ঝাড়ছেন
doing-as-cooking = <b>{ $name }</b> রান্না চড়িয়েছেন
doing-as-scheming = <b>{ $name }</b> ফন্দি আঁটছেন
doing-as-strongly-debating = <b>{ $name }</b> তুমুল তর্কে
doing-as-daydreaming = <b>{ $name }</b> দিবাস্বপ্নে
doing-as-overthinking = <b>{ $name }</b> বেশিই ভাবছেন
doing-as-typing-with-paws = <b>{ $name }</b> থাবা চালাচ্ছেন
doing-words-typing = টাইপিং
doing-words-yapping = বকবক
doing-words-scribing = কলমবাজি
doing-words-pondering = গভীর ভাবনা
doing-words-waffling = প্যাঁচাল
doing-words-spilling-tea = গসিপ
doing-words-ranting = ঝাল ঝাড়া
doing-words-cooking = রান্না চলছে
doing-words-scheming = ফন্দি আঁটা
doing-words-strongly-debating = তুমুল তর্ক
doing-words-daydreaming = দিবাস্বপ্ন
doing-words-overthinking = অতিরিক্ত ভাবনা
doing-words-typing-with-paws = থাবায় টাইপিং
doing-own-hint = বদলার ছক কষা
doing-preview-recording = ভয়েস মেসেজ রেকর্ড করা হচ্ছে...
doing-preview-file = ফাইল পাঠানো হচ্ছে...
doing-preview-image = ছবি পাঠানো হচ্ছে...
doing-preview-video = ভিডিও পাঠানো হচ্ছে...
doing-preview-audio = অডিও ফাইল পাঠানো হচ্ছে...
doing-preview-voice = ভয়েস মেসেজ পাঠানো হচ্ছে...

hidden-blocked = ব্লক করা মেসেজ
hidden-unauthorized = অনুমতি ছাড়া পাঠানো
hidden-no-send = যেখানে পাঠানোর অনুমতি নেই, সেখানে পোস্ট করা
hidden-timed-out = টাইমআউট চলাকালে পাঠানো
hidden-blocked-run = { $count ->
    [one] { $count }টি ব্লক করা মেসেজ
   *[other] { $count }টি ব্লক করা মেসেজ
}
hidden-hide = { $what } · লুকান

system-left = <b>{ $name }</b> চলে গেছেন
system-joined = <b>{ $name }</b> যোগ দিয়েছেন
system-joined-via = <b>{ $name }</b> যোগ দিয়েছেন, আমন্ত্রণ: { $link }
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
    [one] <b>{ $name }</b> পিন করা মেসেজ বদলেছেন
   *[other] <b>{ $name }</b> { $count } বার পিন করা মেসেজ বদলেছেন
}
system-hide-title = { $count ->
    [one] এই সিস্টেম মেসেজটি লুকাবেন?
   *[other] এই { $count }টি সিস্টেম মেসেজ লুকাবেন?
}
system-hide-text = { $count ->
    [one] কমিউনিটির সবার জন্য এই সিস্টেম মেসেজটি স্থায়ীভাবে লুকানো হবে। এটি আর ফেরানো যাবে না।
   *[other] কমিউনিটির সবার জন্য এই সিস্টেম মেসেজগুলো স্থায়ীভাবে লুকানো হবে। এটি আর ফেরানো যাবে না।
}
system-timer-set = <b>{ $name }</b> অটো-ডিলিট টাইমার সেট করেছেন: { $duration }
system-timer-off = <b>{ $name }</b> অটো-ডিলিট টাইমার বন্ধ করেছেন
system-via-tip = { $name }-এর আমন্ত্রণ লিংক

compose-lock-blocked = মেসেজ পাঠাতে আনব্লক করুন
compose-lock-dissolved = এই কমিউনিটি বন্ধ করে দেওয়া হয়েছে।
compose-lock-no-permission = এই চ্যানেলে আপনি মেসেজ পাঠাতে পারবেন না
compose-lock-key-pending = এই চ্যানেলের এনক্রিপশন কি এখনও এসে পৌঁছায়নি, একটু অপেক্ষা করুন
compose-lock-timed-out = { $until } পর্যন্ত আপনি টাইমআউটে আছেন

chat-end-blocked = ব্লক করা আছে: তাঁর নতুন মেসেজ আপনি পাবেন না
chat-end-dissolved = মালিক এই কমিউনিটি বন্ধ করে দিয়েছেন।
chat-end-dissolved-named = { $name }: মালিক কমিউনিটিটি বন্ধ করে দিয়েছেন।

wallpaper-remove-title = ওয়ালপেপার সরাবেন?
wallpaper-remove-text = ওয়ালপেপার সরিয়ে ডিফল্ট থিম ফিরিয়ে আনা হবে। আপনার কন্টাক্ট ও আপনার অন্য ডিভাইসেও এই পরিবর্তন দেখা যাবে।
wallpaper-uploading = আপলোড হচ্ছে…
wallpaper-uploading-percent = আপলোড হচ্ছে… { $percent }%

block-user-title = ব্যবহারকারীকে ব্লক করুন
block-user-text = এই ব্যবহারকারীকে ব্লক করবেন? তাঁর কাছ থেকে আর ডিএম পাবেন না।

chat-notify-failed = নোটিফিকেশন সেটিংস
chat-mute-failed = মিউট

unread-jump-syncing = সিঙ্ক হচ্ছে…
unread-jump-syncing-percent = সিঙ্ক হচ্ছে… { $percent }%
unread-jump-unreachable = প্রথম না পড়া মেসেজটি পর্যন্ত যাওয়া যায়নি।

emoji-unavailable-title = ইমোজি দেখানো যাচ্ছে না
emoji-unavailable-text = এই ইমোজি লোড করা যায়নি (সার্ভার অফলাইনে থাকতে পারে, অথবা ফাইলটি সরিয়ে ফেলা হয়েছে)।
emoji-unavailable-why = এই ইমোজি লোড করা যায়নি ({ $why })।

block-user-done = ব্যবহারকারীকে ব্লক করা হয়েছে
unblock-user-done = ব্যবহারকারীকে আনব্লক করা হয়েছে
unblock-user-title = ব্যবহারকারীকে আনব্লক করুন
unblock-user-text = { $name }-কে আনব্লক করবেন?
request-accept-failed = গ্রহণ করা যায়নি
wallpaper-remove-failed = ওয়ালপেপার সরানো হয়নি
self-destruct-share-failed = অটো-ডিলিট টাইমার বদলানো হয়নি
self-destruct-unshared = { $name }-এর নতুন মেসেজটি আপনাআপনি মুছে যাওয়ার জন্য সেট করা নেই। ওই অ্যাপে হয়তো টাইমারটি এখনও কাজ করে না।
wallpaper-processing = ছবি প্রসেস হচ্ছে...
wallpaper-bad-image = এই ছবিটি ব্যবহার করা যায়নি
wallpaper-edit-mode = এডিট মোড চালু হয়েছে।
wallpaper-static-title = শুধু স্থির ওয়ালপেপার
wallpaper-static-text = Vector-এর ওয়ালপেপার নড়াচড়া করে না। তাই আপনার ছবির প্রথম ফ্রেমটি নেওয়া হয়েছে।
wallpaper-hidden-title = ব্যাকগ্রাউন্ড ওয়ালপেপার
wallpaper-hidden-text = আপনার ওয়ালপেপার সেট হয়েছে। এটি দেখতে চাইলে <b>সেটিংস → ডিসপ্লে → ব্যাকগ্রাউন্ড ওয়ালপেপার</b> চালু করুন।
wallpaper-not-sent = ওয়ালপেপার পাঠানো হয়নি

chat-notes = নোট
chat-notes-subtitle = নিজের জন্য এনক্রিপ্ট করা নোট
chat-call = কল
chat-options = চ্যাট অপশন
chat-menu-self-destruct = অটো-ডিলিট টাইমার
chat-menu-auto-translate = অটো অনুবাদ
chat-menu-edit-channel = চ্যানেল এডিট করুন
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

chat-timeline = মেসেজ
day-divider = <b>{ $day }</b>, { $time }
history-loading = পুরোনো মেসেজ লোড হচ্ছে…
history-failed = পুরোনো মেসেজ লোড করা যায়নি
history-retry = আবার চেষ্টা করুন
chat-unread-divider = নতুন
chat-start-channel-title = #{ $name } চ্যানেলে স্বাগতম
chat-start-channel = চ্যানেলের শুরু এখান থেকেই।
chat-start-channel-alone = চ্যানেলের একদম শুরু এখানেই, হ্যালো বলুন! 👋
chat-start-limited = আপনার ইতিহাসের শুরু এখান থেকেই।
chat-start-notes = আপনার নোটের শুরু এখান থেকেই।
chat-start-dm = আপনাদের কথাবার্তার শুরু এখান থেকেই।
unread-jump-lots = অনেক না পড়া মেসেজ জমে আছে: আরও লোড করবেন?
unread-jump-count = { NUMBER($count) }+ নতুন মেসেজ

request-title = মেসেজের অনুরোধ
request-load-pictures = মিডিয়া ও প্রোফাইল দেখতে অনুরোধ গ্রহণ করুন
request-load = মিডিয়া দেখতে অনুরোধ গ্রহণ করুন
request-block = ব্লক করুন
request-accept = গ্রহণ করুন
emoji-why-cancelled = বাতিল হয়েছে
emoji-why-not-found = পাওয়া যায়নি
emoji-why-invalid = ছবিটি ঠিক নেই
emoji-why-too-large = ছবিটি খুব বড়
emoji-why-no-cache = ক্যাশ ফোল্ডার নেই
emoji-why-bad-url = ইমোজির URL ঠিক নেই
emoji-why-integrity = ছবিটি মাঝপথে বদলে গেছে বা নষ্ট হয়েছে
wallpaper-blur = ব্লার
wallpaper-brightness = উজ্জ্বলতা

react-by-1 = { $a } রিঅ্যাকশন দিয়েছেন
react-by-2 = { $a } ও { $b } রিঅ্যাকশন দিয়েছেন
react-by-3 = { $a }, { $b } ও { $c } রিঅ্যাকশন দিয়েছেন
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } ও আরও { $count } জন রিঅ্যাকশন দিয়েছেন
   *[other] { $a }, { $b }, { $c } ও আরও { $count } জন রিঅ্যাকশন দিয়েছেন
}
react-details = বিস্তারিত দেখতে রাইট-ক্লিক করুন

jump-present = নতুন মেসেজে যান
jump-new = { $count ->
    [one] { $count }টি নতুন মেসেজ
   *[other] { $count }টি নতুন মেসেজ
}
jump-new-many = ৯৯+ নতুন মেসেজ
share-choose-chat = কোন চ্যাটে ফরওয়ার্ড করবেন বেছে নিন
