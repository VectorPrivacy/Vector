### bn: machine-drafted, awaiting review by native speakers.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = আপলোড আটকে গেছে: { $server } { $seconds } সেকেন্ডে কিছুই নেয়নি ({ $total } বাইটের মধ্যে { $sent } পাঠানো হয়েছে)
core-upload-stalled-received-all-bytes = আপলোড আটকে গেছে: { $server } সব { $total } বাইট পেয়েছে, কিন্তু { $seconds } সেকেন্ডে কোনো উত্তর দেয়নি
core-upload-request-failed = আপলোডের অনুরোধ ব্যর্থ হয়েছে: { $error }
core-upload-no-upload-attempts-were = কোনো আপলোডের চেষ্টা করা হয়নি
core-upload-accepted-upload-but-blob = { $server } আপলোড নিয়েছে, কিন্তু ব্লবটি ফেরত পাওয়া যাচ্ছে না
core-upload-no-media-server-configured = কোনো মিডিয়া সার্ভার সেট করা নেই।
core-upload-accept-files = { $host } { $kind } ফাইল নেয় না।
core-upload-refused-files-before = { $host } আগেও { $size }-এর ফাইল প্রত্যাখ্যান করেছে।
core-upload-today-upload-allowance-used = { $host }-এ আজকের { $limit } আপলোডের সীমা শেষ ({ $used } এ পর্যন্ত আপলোড হয়েছে)। UTC মধ্যরাতে এটি আবার শুরু হবে।
core-upload-today-s-upload-allowance-on-is = { $host }-এ আজকের আপলোডের সীমা শেষ। UTC মধ্যরাতে এটি আবার শুরু হবে।
core-upload-storage-full-delete-some = { $host }-এ আপনার স্টোরেজ ভরে গেছে ({ $limit }-এর মধ্যে { $used })। সেখান থেকে কিছু ফাইল মুছুন, অথবা অন্য সার্ভার ব্যবহার করুন।
core-upload-storage-full = { $host }-এ আপনার স্টোরেজ ভরে গেছে।
core-upload-allows-files-up-account = { $host } আপনার অ্যাকাউন্টের জন্য { $limit } পর্যন্ত ফাইল নেয়।
core-upload-accept-file-large = { $host } এত বড় ফাইল নেবে না।
core-upload-accept-kind-file = { $host } এই ধরনের ফাইল নেয় না।
core-upload-only-takes-uploads-from = { $host } শুধু তার চেনা Vector অ্যাকাউন্টের আপলোড নেয়। { $detail }
core-upload-rate-limiting-try-again = { $host } আপনার গতি সীমিত করছে; { $seconds } সেকেন্ড পরে আবার চেষ্টা করুন।
core-upload-is-rate-limiting-you-try-again = { $host } আপনার গতি সীমিত করছে; একটু পরে আবার চেষ্টা করুন।
core-upload-out-space = { $host }-এর জায়গা শেষ।
core-upload-blocked-file = { $host } এই ফাইলটি ব্লক করেছে।
core-upload-vector-checking-time-relays = Vector আপনার রিলেগুলোর সাথে সময় মিলিয়ে দেখছে; একটু পরে আবার চেষ্টা করুন।
core-upload-turn-decentralised-clock-settings = সেটিংসে বিকেন্দ্রীভূত ঘড়ি চালু করুন, অথবা এই ডিভাইসের ঘড়ি স্বয়ংক্রিয়ভাবে আপডেট হওয়ার মতো করে দিন।
core-upload-rejected-upload-signature-timestamp = { $host } আপলোডের সিগনেচারের টাইমস্ট্যাম্প প্রত্যাখ্যান করেছে — এই ডিভাইসের ঘড়ি ভুল হতে পারে।
core-upload-rejected-upload-authorization = { $host } আপলোডের অনুমোদন প্রত্যাখ্যান করেছে ({ $detail })।
core-upload-hit-internal-error = { $host }-এ অভ্যন্তরীণ ত্রুটি হয়েছে।
core-upload-refused-vector-upload-signature = { $host } Vector-এর আপলোড সিগনেচার প্রত্যাখ্যান করেছে ({ $detail })।
core-upload-having-trouble-http = { $host }-এ সমস্যা হচ্ছে (HTTP { $status })।
core-upload-request-failed-short = আপলোডের অনুরোধ ব্যর্থ হয়েছে
core-upload-cancelled = আপলোড বাতিল হয়েছে
core-upload-stalled = আপলোড আটকে গেছে
core-upload-stopped-accepting-file-mid = { $host } ফাইলটি নেওয়া মাঝপথে বন্ধ করে দিয়েছে।
core-upload-could-not-reached = { $host }-এ পৌঁছানো যায়নি।
core-upload-altered-file-instead-storing = { $host } ফাইলটি সংরক্ষণ না করে বদলে ফেলেছে।
core-upload-no-media-server-is-configured-add = কোনো মিডিয়া সার্ভার সেট করা নেই। সেটিংস → নেটওয়ার্কে একটি যোগ করুন।
core-upload-no-media-server-accepted = কোনো মিডিয়া সার্ভার ফাইলটি নেয়নি:
core-upload-i2p-only-media-servers = শুধু-I2P চালু আছে, তাই আপনার মিডিয়া সার্ভারগুলো বন্ধ।
core-upload-take-uploads-from-account = { $host } এই অ্যাকাউন্টের আপলোড নেবে না।
core-upload-allows-files-up = { $host } { $bytes } পর্যন্ত ফাইল নেয়।
core-upload-invalid-server-url = সার্ভার URL সঠিক নয়: { $error }
core-upload-clock-slow = { $host } বলছে এই ডিভাইসের ঘড়ি প্রায় { $span } পিছিয়ে আছে। { $hint }
core-upload-clock-fast = { $host } বলছে এই ডিভাইসের ঘড়ি প্রায় { $span } এগিয়ে আছে। { $hint }
core-span-seconds = { $count ->
    [one] { $count } সেকেন্ড
   *[other] { $count } সেকেন্ড
}
core-span-minutes = { $count ->
    [one] { $count } মিনিট
   *[other] { $count } মিনিট
}
core-span-hours = { $count ->
    [one] { $count } ঘণ্টা
   *[other] { $count } ঘণ্টা
}
core-span-days = { $count ->
    [one] { $count } দিন
   *[other] { $count } দিন
}

## Adding a media server.

core-media-server-url-cannot-empty = URL খালি রাখা যাবে না
core-media-server-url-must-use-https = URL-এ https:// বা http:// ব্যবহার করতে হবে
core-media-server-url-must-include-host = URL-এ একটি হোস্ট থাকতে হবে
core-media-server-invalid-url = URL সঠিক নয়: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = এই বার্তার রিঅ্যাকশনের সীমা শেষ
core-reaction-used-all-new-reactions = এই বার্তায় আপনি নতুন রিঅ্যাকশনের সবটুকু ব্যবহার করে ফেলেছেন

## One-to-one calls.

core-call-calls-not-available = কল উপলব্ধ নয়
core-call-voice-available-platform-yet = এই প্ল্যাটফর্মে এখনো ভয়েস উপলব্ধ নয়
core-call-not-available-platform = এই প্ল্যাটফর্মে উপলব্ধ নয়
core-call-not-valid-npub = সঠিক npub নয়
core-call-leave-voice-channel-first = আগে ভয়েস চ্যানেল ছেড়ে যান
core-call-already-call = আগে থেকেই কলে আছেন
core-call-no-incoming-call-accept = রিসিভ করার মতো কোনো ইনকামিং কল নেই
core-call-no-call = কোনো কল নেই
core-call-they-cannot-receive-video = তারা ভিডিও পেতে পারবেন না
core-call-screen-recording-off-vector = সিস্টেম সেটিংসে Vector-এর জন্য স্ক্রিন রেকর্ডিং বন্ধ আছে

## Voice channels in a community.

core-voice-not-call = এই কলে নেই
core-voice-unavailable = ভয়েস উপলব্ধ নয়: { $error }
core-voice-end-call-first = আগে আপনার কল শেষ করুন
core-voice-channel = এটি ভয়েস চ্যানেল নয়
core-voice-channel-key-hasn-arrived = এই চ্যানেলের কী এখনো আসেনি
core-voice-connect-channel = আপনি এই চ্যানেলে সংযুক্ত হতে পারবেন না
core-voice-share-video-channel = আপনি এই চ্যানেলে ভিডিও শেয়ার করতে পারবেন না
core-voice-not-in-that-call = ওই কলে নেই
core-voice-moderator-muted-call = একজন মডারেটর এই কলে আপনাকে মিউট করেছেন
core-voice-moderator-deafened-call = একজন মডারেটর এই কলে আপনার শোনা বন্ধ করেছেন
core-voice-video-ready-call-yet = এই কলে ভিডিও এখনো প্রস্তুত নয়
core-voice-they-share-video-here = তারা এখানে ভিডিও শেয়ার করতে পারবেন না
core-voice-no-such-channel = এমন কোনো চ্যানেল নেই

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = একটি বার্তায় { $count ->
    [one] { $count }টি মিল
   *[other] { $count }টি মিল
}
core-preset-window = সময়সীমার মধ্যে { $count ->
    [one] { $count }টি মিল
   *[other] { $count }টি মিল
}
core-preset-trips = { $thresholds }-এ সক্রিয় হয়।
core-preset-list-matched-whole-words = তালিকায় { $count ->
    [one] { $count }টি শব্দ
   *[other] { $count }টি শব্দ
} আছে, * দিয়ে না মুড়লে পূর্ণ শব্দ হিসেবে মেলানো হয়।
core-preset-link-domains = লিংকের ডোমেইন
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count }টি ডোমেইন
   *[other] { $count }টি ডোমেইন
} ব্লক করা, সাবডোমেইনসহ।
core-preset-same-message-repeated = একই বার্তা বারবার
core-preset-one-account-posting-same = একটি অ্যাকাউন্ট { $minutes ->
    [one] { $minutes } মিনিটের
   *[other] { $minutes } মিনিটের
} মধ্যে বারবার একই জিনিস পোস্ট করছে। বড়-ছোট হাতের অক্ষর, যতিচিহ্ন ও সংখ্যা উপেক্ষা করা হয়, তাই এগুলো বদলে লাভ নেই।
core-preset-one-account-posting-the-same-thing = একটি অ্যাকাউন্ট বারবার একই জিনিস পোস্ট করছে। বড়-ছোট হাতের অক্ষর, যতিচিহ্ন ও সংখ্যা উপেক্ষা করা হয়, তাই এগুলো বদলে লাভ নেই।
core-preset-posting-too-fast = অতি দ্রুত পোস্ট করা
core-preset-one-account-messages-counted = যেকোনো { $seconds ->
    [one] { $seconds } সেকেন্ডের
   *[other] { $seconds } সেকেন্ডের
} মধ্যে একটি অ্যাকাউন্টের বার্তা গোনা হয়, তাতে যা-ই লেখা থাকুক।
core-preset-mass-tagging = গণ ট্যাগ করা
core-preset-how-many-distinct-people = একটি বার্তায় কতজন ভিন্ন ভিন্ন মানুষের নাম আছে। একই জনকে বারবার ট্যাগ করলে একবারই গোনা হয়।
core-preset-many-accounts-one-line = বহু অ্যাকাউন্ট, একই লাইন
core-preset-more-separate-accounts-posting = { $count }টি বা তার বেশি আলাদা অ্যাকাউন্ট একই সময়ে একই লাইন পোস্ট করছে। এটাই রেইডের ধরন।
core-preset-join-flood = যোগদানের বন্যা
core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $minutes } মিনিটের
   *[other] { $minutes } মিনিটের
} মধ্যে { $count }টি বা তার বেশি যোগদান।
core-preset-new-account = নতুন অ্যাকাউন্ট
core-preset-joined-less-than-hours = { $hours ->
    [one] { $hours } ঘণ্টারও
   *[other] { $hours } ঘণ্টারও
} কম আগে যোগ দিয়েছে।
core-preset-barely-posted = প্রায় কিছুই পোস্ট করেনি
core-preset-posted-most = সর্বোচ্চ { $count ->
    [one] { $count }টি বার্তা
   *[other] { $count }টি বার্তা
} পোস্ট করেছে।
core-preset-someone-posts-word-from = কেউ আপনার তালিকার একটি শব্দ পোস্ট করলে।
core-preset-words-catch = ধরার শব্দ
core-preset-one-per-line-use = প্রতি লাইনে একটি। বড় শব্দের ভেতরেও মেলাতে *শব্দ* ব্যবহার করুন।
core-preset-someone-posts-link-domain = কেউ আপনার তালিকার কোনো ডোমেইনের লিংক পোস্ট করলে।
core-preset-domains-block = ব্লক করার ডোমেইন
core-preset-one-per-line-matches = প্রতি লাইনে একটি। ডোমেইন ও তার সাবডোমেইন মেলে।
core-preset-one-account-posting-same-thing-over-over = একটি অ্যাকাউন্ট আধ ঘণ্টার মধ্যে বারবার একই জিনিস পোস্ট করছে। বড়-ছোট হাতের অক্ষর, যতিচিহ্ন ও সংখ্যা উপেক্ষা করা হয়, তাই এগুলো বদলে লাভ নেই।
core-preset-one-message-naming-crowd = একটি বার্তায় একদল মানুষের নাম। ভিন্ন ভিন্ন মানুষ গোনা হয়, তাই একজনকে কুড়িবার ট্যাগ করলেও সেটি একজনই — বিরক্তিকর, তবে রেইড নয়।
core-preset-one-account-posting-faster = একটি অ্যাকাউন্ট একজন মানুষের স্বাভাবিক টাইপের চেয়ে দ্রুত পোস্ট করছে, যা-ই লিখুক। যে স্প্যামার প্রতিবার লেখা সামান্য বদলে ভিন্ন দেখাতে চায়, তাকে ধরে।
core-preset-over-how-many-seconds = কত সেকেন্ডের মধ্যে
core-preset-span-counts-within-10 = যে সময়সীমার মধ্যে গোনা হয়। ১০ হলে হঠাৎ ঝাঁক ধরা পড়ে; ৬০ হলে দীর্ঘস্থায়ী বন্যা।
core-preset-separate-accounts-posting-same = আলাদা আলাদা অ্যাকাউন্ট একই সময়ে একই লাইন পোস্ট করছে। এটাই রেইডের ধরন।
core-preset-vector-defaults = Vector-এর ডিফল্ট
core-preset-raid-detection-running-here = রেইড শনাক্তকরণ, এখানে আগে থেকেই চলছে। সব নিয়ম পড়তে খুলুন, অথবা নিজের সংস্করণ সংরক্ষণ করুন।
core-preset-swarm-fresh-accounts-posting = একঝাঁক নতুন অ্যাকাউন্ট একই লাইন পোস্ট করছে
core-preset-built-anti-raid-policy = অন্তর্নির্মিত রেইড-বিরোধী নীতি: রেইড আগেভাগে শনাক্ত করে এবং দ্রুত ব্যবস্থা নেওয়ার জন্য সন্দেহভাজনদের তালিকাসহ আপনাকে জানায়।
core-preset-what-these-rules-do = এই নিয়মগুলো কী করে
core-preset-every-rule-runs-here = এখানে চলা প্রতিটি নিয়ম, ক্রমানুসারে।
core-preset-how-much-takes-trip = নিয়ম সক্রিয় হতে কতটা লাগে, এবং ফলাফল কতটা নিশ্চিত।
core-preset-scam-links = প্রতারণার লিংক
core-preset-blocks-link-shorteners-redirectors = প্রতারণা যার আড়ালে লুকায় সেই লিংক-সংক্ষেপক ও রিডাইরেক্টর ব্লক করে।
core-preset-claim-airdrop-bit-ly = bit.ly/… থেকে আপনার এয়ারড্রপ নিন
core-preset-only-catches-shorteners-bundled = শুধু অন্তর্ভুক্ত তালিকার সংক্ষেপকগুলো এবং আপনার যোগ করা ডোমেইন ধরে।
core-preset-also-block-these-domains = এই ডোমেইনগুলোও ব্লক করুন
core-preset-one-per-line-bundled = প্রতি লাইনে একটি। অন্তর্ভুক্ত সংক্ষেপক তালিকা সবসময় থাকে।
core-preset-never-flag-these-domains = এই ডোমেইনগুলো কখনো চিহ্নিত করবেন না
core-preset-own-links-docs-anything = আপনার নিজের লিংক, ডকুমেন্ট, বা বিশ্বাসযোগ্য যেকোনো কিছু।
core-preset-no-spam = স্প্যাম নয়
core-preset-same-message-over-over = একই বার্তা বারবার, একটি অ্যাকাউন্ট থেকে বা অনেক অ্যাকাউন্ট থেকে।
core-preset-same-pitch-twelve-times = একই প্রচার, বারোবার
core-preset-counts-shapes-not-words = শব্দ নয়, গড়ন গোনে: বড়-ছোট হাতের অক্ষর, যতিচিহ্ন বা সংখ্যা বদলে স্প্যামারের লাভ হয় না।
core-preset-word-filter = শব্দ ফিল্টার
core-preset-any-list-words-choose = আপনার পছন্দের যেকোনো শব্দের তালিকা, চ্যানেলভিত্তিক ব্যতিক্রমসহ।
core-preset-spoilers-slurs-scam-phrase = স্পয়লার, গালিগালাজ, বা প্রতারণার বাক্য
core-preset-whole-words-default-filtering = ডিফল্টে পূর্ণ শব্দ, তাই "art" ফিল্টার করলে "start" বাদ পড়ে না।
core-preset-allowed-these-channels = এই চ্যানেলগুলোতে অনুমোদিত
core-preset-filter-ignores-these-channels = ফিল্টার এই চ্যানেলগুলো পুরোপুরি উপেক্ষা করে।
core-preset-mass-tagging-name = গণ ট্যাগ করা
core-preset-one-message-names-crowd = একটি বার্তা যা একজনের বদলে একদলকে ট্যাগ করে।
core-preset-post-tagging-twelve-people = একসাথে বারোজনকে ট্যাগ করা একটি পোস্ট
core-preset-counts-distinct-people-per = প্রতি বার্তায় ভিন্ন ভিন্ন মানুষ গোনে: একজনকে কুড়িবার পিং করলে একজনই ধরা হয়, কারণ সেটাই সত্যি।
core-preset-announcement-channels-where-tagging = ঘোষণার চ্যানেল, যেখানে সবাইকে ট্যাগ করাই উদ্দেশ্য।
core-preset-rate-limit = হারের সীমা
core-preset-too-many-messages-too = একটি অ্যাকাউন্ট থেকে অতি দ্রুত অনেক বার্তা, যা-ই লিখুক।
core-preset-twelve-messages-ten-seconds = দশ সেকেন্ডে বারোটি বার্তা
core-preset-counts-messages-not-content = বার্তা গোনে, বিষয়বস্তু নয়: জমজমাট চ্যানেলে দ্রুত টাইপ করা কেউ এটি সক্রিয় করে ফেলতে পারে, তাই চালু করার আগে প্রিভিউ দেখুন।
core-preset-start-from-scratch = শূন্য থেকে শুরু করুন
core-preset-empty-policy-name-add = একটি খালি নীতি। নাম দিন, প্রয়োজনীয় নিয়ম যোগ করুন, কিছু চালানোর আগে প্রিভিউ দেখুন।
core-preset-whatever-community-actually-needs = এই কমিউনিটির যা সত্যিই দরকার
core-preset-policy-no-rules-catches = নিয়মহীন নীতি কিছুই ধরে না, আর প্রিভিউ সেটাই জানাবে।
core-preset-policy-name = নীতির নাম
core-preset-what-will-see-list = তালিকায় যা দেখতে পাবেন।
core-preset-add-many-like-any = যত খুশি যোগ করুন। যেকোনো একটিই এককভাবে দোষী সাব্যস্ত করতে পারে।
core-preset-these-channels-ignored-entirely = এই চ্যানেলগুলো পুরোপুরি উপেক্ষা করা হয়।
core-preset-new-policy = নতুন নীতি
core-preset-words = শব্দ
core-preset-patterns = প্যাটার্ন
core-preset-rules = নিয়ম
core-preset-expressions = { $count ->
    [one] { $count }টি এক্সপ্রেশন
   *[other] { $count }টি এক্সপ্রেশন
} প্রতিটি বার্তার সাথে মেলানো হয়।
core-preset-hits = { $count ->
    [one] { $count }টি মিল
   *[other] { $count }টি মিল
}
core-preset-then = { $first }, তারপর { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = আরও { $count ->
    [one] { $count } জন সদস্যের
   *[other] { $count } জন সদস্যের
} মতো একই বার্তা পোস্ট করেছে — “{ $quoted }”
core-policy-joined-burst = { $count } জনের একটি ঝাঁকে যোগ দিয়েছে
core-policy-barely-posted = প্রায় কিছুই পোস্ট করেনি
core-policy-repeated-one-message-times = একটি বার্তা { $count ->
    [one] একবার
   *[other] { $count } বার
} পুনরাবৃত্তি করেছে
core-policy-posted-flagged-link = { $count ->
    [one] { $count }টি চিহ্নিত লিংক
   *[other] { $count }টি চিহ্নিত লিংক
} পোস্ট করেছে
core-policy-posted-flagged-link-s = { $count ->
    [one] { $count }টি চিহ্নিত লিংক
   *[other] { $count }টি চিহ্নিত লিংক
} পোস্ট করেছে: { $domains }
core-policy-used-time = { $name } ব্যবহার করেছে { $count ->
    [one] (একবার)
   *[other] ({ $count } বার)
}
core-policy-matched-rule = { $rule } নিয়মের সাথে মিলেছে
core-policy-long-standing-member = দীর্ঘদিনের সদস্য
core-policy-sent-messages = { $seconds } সেকেন্ডে { $count ->
    [one] { $count }টি বার্তা
   *[other] { $count }টি বার্তা
} পাঠিয়েছে

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = কমিউনিটির মালিক
core-raid-holds-role = একটি ভূমিকা আছে
core-raid-posted-same-message-other = আরও { $count ->
    [one] { $count } জন সদস্যের
   *[other] { $count } জন সদস্যের
} মতো একই বার্তা পোস্ট করেছে
core-raid-joined-last-24h = গত ২৪ ঘণ্টায় যোগ দিয়েছে
core-raid-never-posted = কখনো পোস্ট করেনি
core-raid-only-message = মাত্র { $count ->
    [one] { $count }টি বার্তা
   *[other] { $count }টি বার্তা
}
core-raid-repeats-one-message = একই বার্তা বারবার দেয়
core-raid-long-standing-active-member = দীর্ঘদিনের সক্রিয় সদস্য
core-raid-varied-conversation-history = বৈচিত্র্যময় কথোপকথনের ইতিহাস

## Communities: permissions, roles, channels, invites and moderation. Errors start with a small letter in English because the app shows them as they are written; begin them however suits your language.

core-community-svg-supported-community-icons = কমিউনিটির আইকন বা ব্যানারে SVG সমর্থিত নয়
core-community-relay-stopped-answering = রিলে সাড়া দেওয়া বন্ধ করেছে
core-community-still-connecting-wait-moment = { $network } এখনো সংযুক্ত হচ্ছে। একটু অপেক্ষা করে আবার চেষ্টা করুন।
core-community-none-community-relays-reachable = এই কমিউনিটির কোনো রিলেই { $network }-এ পৌঁছানো যাচ্ছে না।
core-community-no-relay-accepted-event = কোনো রিলে ইভেন্টটি গ্রহণ করেনি
core-community-no-relay-accepted-the-event-within = { $seconds } সেকেন্ডের মধ্যে কোনো রিলে ইভেন্টটি গ্রহণ করেনি
core-community-only-community-staff-hold = শুধু কমিউনিটির স্টাফের কাছেই এই কমিউনিটির রাইট কী থাকে; আপনার পদোন্নতি আবার পাঠাতে অ্যাডমিনকে বলুন
core-community-already-invite-link-labeled = “{ $label }” লেবেলের একটি আমন্ত্রণ লিংক আপনার আগে থেকেই আছে। অন্য একটি লেবেল বেছে নিন।
core-community-needs-permission = { $action }-এর জন্য { $permission } অনুমতি লাগে
core-community-category-needs-name = বিভাগের একটি নাম লাগবে
core-community-holds-most-categories = একটি কমিউনিটিতে সর্বোচ্চ { $max }টি বিভাগ থাকতে পারে
core-community-no-room-another-category = আরেকটি বিভাগের জায়গা নেই
core-community-no-room-between-those = ওই বিভাগগুলোর মাঝে জায়গা নেই
core-community-no-room-between-those-channels = ওই চ্যানেলগুলোর মাঝে জায়গা নেই
core-community-category-sets-own-permissions = এই বিভাগের নিজস্ব অনুমতি আছে, তাই এর ভেতরের চ্যানেলে সেগুলোর ওপর ভূমিকা পরিচালনার অনুমতি লাগে
core-community-duplicate-private-channel-read = যে প্রাইভেট চ্যানেল আপনি পড়তে পারেন না তা কপি করা যাবে না
core-community-channel-permissions-set-above = এই চ্যানেলের অনুমতি আপনার ভূমিকার ওপরে নির্ধারিত, তাই শুধু আপনার ওপরের কেউ এটি কপি করতে পারেন
core-community-channel-made-but-not = চ্যানেলটি তৈরি হয়েছে, কিন্তু সবকিছু এতে কপি হয়নি: { $error }
core-community-no-room-order-these = এগুলো সাজানোর জায়গা নেই
core-community-making-channel-private-needs = চ্যানেল প্রাইভেট করতে কমিউনিটিকে নতুন ভূমিকা ব্যবস্থায় থাকতে হবে
core-community-only-edit-private-channel = আপনি শুধু সেই প্রাইভেট চ্যানেলই সম্পাদনা করতে পারেন যা আপনি পড়তে পারেন
core-community-channel-public-every-member = চ্যানেলটি সর্বজনীন: প্রতিটি সদস্য আগে থেকেই এটি পড়তে পারেন
core-community-channel-is-public-every-member-already = চ্যানেলটি সর্বজনীন — প্রতিটি সদস্য আগে থেকেই এটি পড়তে পারেন
core-community-not-authorized-manage-channel = এই চ্যানেলের অ্যাক্সেস পরিচালনার অনুমতি আপনার নেই
core-community-channel-no-permission-less = এই চ্যানেলে দেওয়ার মতো অনুমতিহীন অ্যাক্সেস-ভূমিকা নেই
core-community-channel-public-there-no = চ্যানেলটি সর্বজনীন — প্রত্যাহার করার মতো কোনো অ্যাক্সেস নেই
core-community-owner-supreme-cannot-removed = মালিকই সর্বোচ্চ, তাকে সরানো যায় না
core-community-channel-access-role-not = এই চ্যানেলের অ্যাক্সেস-ভূমিকা এখনো প্রয়োগ হয়নি — কন্ট্রোল প্লেন এটি পরিবেশন করলে আবার চেষ্টা করুন
core-community-we-hold-no-key = এই চ্যানেলের কোনো কী আমাদের কাছে নেই, তাই এটি রোটেট করা যাচ্ছে না
core-community-roster-read-whole-no = সদস্যতালিকা পুরোটা পড়া যায়নি, তাই এখনো কোনো চ্যানেল রোটেট করা হয়নি
core-community-the-roster-couldn-t-be-read = সদস্যতালিকা পুরোটা পড়া যায়নি, তাই এখনো কোনো চ্যানেল রোটেট করা হয়নি; পরের ফলো-তে আবার চেষ্টা হবে
core-community-too-many-invite-links = সিঙ্ক করার জন্য আমন্ত্রণ লিংক অনেক বেশি: আগে কিছু প্রত্যাহার করুন, অথবা মেয়াদ শেষ হতে দিন
core-community-private-channel-key-not = এই প্রাইভেট চ্যানেলের কী এখনো আসেনি
core-community-copy-invite-list-read = আপনার আমন্ত্রণ তালিকার একটি কপি পড়া যায়নি, তাই সেটি ওভাররাইট করা হয়নি: { $error }
core-community-channel-pins-sealed-under = এই চ্যানেলের পিনগুলো এমন একটি কী দিয়ে সিল করা যা আপনার কাছে নেই; পিন করলে সেগুলো মুছে যাবে
core-community-channel-already-holds-pins = এই চ্যানেলে আগে থেকেই { $max }টি পিন আছে; আগে একটি পিন সরিয়ে নিন
core-community-message-not-found-device = এই ডিভাইসের ইতিহাসে বার্তাটি পাওয়া যায়নি
core-community-message-wrap-no-longer = বার্তাটির র‍্যাপ আর এই কমিউনিটির রিলেগুলো থেকে পাওয়া যায় না
core-community-message-from-key-epoch = বার্তাটি এমন একটি কী ইপকের, যা এই ডিভাইসে আর নেই
core-community-message-seal-form-cannot = এই বার্তার সিল-রূপ পিন করা যায় না
core-community-message-proof-did-not = এই বার্তার প্রমাণ যাচাই হয়নি
core-community-message-from-root-epoch = বার্তাটি এমন একটি রুট ইপকের, যা এই ডিভাইসে আর নেই
core-community-no-invite-list-found = প্রত্যাহার করার মতো কোনো আমন্ত্রণ তালিকা পাওয়া যায়নি
core-community-control-plane-read-whole = কন্ট্রোল প্লেন পুরোটা পড়া যায়নি
core-community-invite-expired = এই আমন্ত্রণের মেয়াদ শেষ হয়ে গেছে
core-community-invite-link-been-revoked = এই আমন্ত্রণ লিংক প্রত্যাহার করা হয়েছে
core-community-invite-bundle-not-found = রিলেগুলোতে আমন্ত্রণ বান্ডল পাওয়া যায়নি
core-community-timed-out-here-until = { $time } পর্যন্ত এখানে আপনার সাময়িক নিষেধ চলছে
core-community-not-authorized-kick-member = এই সদস্যকে বের করে দেওয়ার অনুমতি আপনার নেই
core-community-only-time-out-members = আপনি শুধু আপনার নিচের সদস্যদের, সদস্যদের সাময়িক নিষেধ অনুমতি দিয়ে, সাময়িক নিষেধ দিতে পারেন
core-community-nickname-hold-line-breaks = ডাকনামে লাইন ব্রেক বা কন্ট্রোল ক্যারেক্টার থাকতে পারে না
core-community-nickname-most-characters = ডাকনাম সর্বোচ্চ { $max } অক্ষরের হতে পারে
core-community-change-nickname-here = আপনি এখানে আপনার ডাকনাম বদলাতে পারবেন না
core-community-only-change-nicknames-members = আপনি শুধু আপনার নিচের সদস্যদের ডাকনাম, ডাকনাম পরিচালনার অনুমতি দিয়ে, বদলাতে পারেন
core-community-do-not-outrank-member = আপনি এই সদস্যের ওপরের পদে নেই
core-community-rescuing-stranded-members-requires = আটকে পড়া সদস্যদের উদ্ধার করতে রোটেশনের অধিকার (মালিক বা BAN) লাগে
core-community-rescue-requires-split-community = উদ্ধারের জন্য বিভক্ত কমিউনিটি লাগে (কোনো কন্ট্রোল pk নেই)
core-community-dissolved-accepts-no-new = এই কমিউনিটি ভেঙে দেওয়া হয়েছে — এটি আর নতুন মডারেশন পদক্ষেপ নেয় না
core-community-hide-message-channel = আপনি এই চ্যানেলে ওই বার্তা লুকাতে পারবেন না
core-community-only-owner-dissolve-community = শুধু মালিকই কমিউনিটি ভেঙে দিতে পারেন
core-community-been-dissolved-cannot-founded = এই কমিউনিটি ভেঙে দেওয়া হয়েছে; এটি আর নতুন করে গড়া যাবে না
core-community-founding-requires-ban-permission = নতুন করে গড়তে BAN অনুমতি লাগে এবং সরানো প্রতিটি সদস্যের ওপরের পদে থাকতে হয়
core-community-control-plane-too-deep = কমিউনিটির কন্ট্রোল প্লেন এখন পুরোটা পড়ার জন্য অতি গভীর; কোনো সদস্য যেন বাদ না পড়েন তাই নতুন করে গড়া থামানো হয়েছে।
core-community-do-member = এই সদস্যের সাথে আপনি এটি করতে পারবেন না
core-community-move-them-voice-channel = তাদের একটি ভয়েস চ্যানেলে সরান
core-community-banned-from-community = আপনি এই কমিউনিটি থেকে নিষিদ্ধ
core-community-fragment-would-not-open = একটি ফ্র্যাগমেন্ট খোলেনি, এবং সেটিই সবচেয়ে নতুন কপি হতে পারে — লিখতে অস্বীকার করা হলো
core-community-no-relay-we-write = আমরা যে রিলেতে লিখি তার কোনোটিই পড়ার অনুরোধে সাড়া দেয়নি
core-community-hold-fragments-refusing-rewrite = { $total }টির মধ্যে { $count }টি ফ্র্যাগমেন্ট আছে — যে সেট পুরোটা পড়া হয়নি তা নতুন করে লিখতে অস্বীকার করা হলো
core-community-tombstone-published-but-relays = টম্বস্টোন প্রকাশিত হয়েছে, কিন্তু রিলেগুলোতে নেই
core-community-admin-rights-synced-device = আপনার অ্যাডমিন অধিকার এই ডিভাইসে এখনো সিঙ্ক হয়নি — কমিউনিটি আবার খুলে চেষ্টা করুন
core-community-founded-mid-action-epoch = পদক্ষেপ চলার মাঝে কমিউনিটি নতুন করে গড়া হয়েছে (ইপক { $old } -> { $new }); আবার চেষ্টা করুন
core-community-hold-community-staff-write = এই কমিউনিটির স্টাফ রাইট কী আপনার কাছে নেই, তাই এখনো স্টাফ পদে উন্নীত করা যাচ্ছে না
core-community-held-staff-write-key = এই কমিউনিটির স্টাফ রাইট কী নষ্ট; পদোন্নতির আগে আবার সিঙ্ক করুন
core-community-only-community-owner-grant = শুধু কমিউনিটির মালিকই @admin দিতে পারেন
core-community-only-community-owner-revoke = শুধু কমিউনিটির মালিকই @admin প্রত্যাহার করতে পারেন
core-community-managing-roles-needs-manage = ভূমিকা পরিচালনায় ভূমিকা পরিচালনার অনুমতি লাগে
core-community-role-current-state-could = এই ভূমিকার বর্তমান অবস্থা আনা যায়নি; রিলে কন্ট্রোল প্লেন পরিবেশন করলে আবার চেষ্টা করুন
core-community-holds-most-roles = একটি কমিউনিটিতে সর্বোচ্চ { $max }টি ভূমিকা থাকতে পারে
core-community-there-no-room-beneath = আপনার ভূমিকার নিচে নতুন ভূমিকার জায়গা নেই; আগে ভূমিকাগুলো নতুন করে সাজান
core-community-give-role-permissions-hold = যে অনুমতি আপনার নেই তা কোনো ভূমিকাকে দিতে পারবেন না
core-community-only-edit-roles-beneath = আপনি শুধু আপনার নিচের ভূমিকা সম্পাদনা করতে পারেন
core-community-role-channel-changed-once = কোনো ভূমিকা তৈরি হয়ে গেলে তার চ্যানেল বদলানো যায় না
core-community-move-permissions-hold = আপনি "{ $role }" সরাতে পারবেন না: এতে এমন অনুমতি আছে যা আপনার নেই
core-community-still-uses-legacy-roster = এই কমিউনিটি এখনো পুরনো সদস্যতালিকা ব্যবহার করছে
core-community-roles-read-try-again = কমিউনিটির ভূমিকাগুলো পড়া যায়নি; আবার চেষ্টা করুন
core-community-no-room-left-bottom = নিচে আর জায়গা নেই; আগে ভূমিকাগুলো নতুন করে সাজান
core-community-only-move-roles-beneath = আপনি শুধু আপনার নিচের ভূমিকা সরাতে পারেন, এবং তা আপনার নিচের কোনো জায়গায়
core-community-no-room-between-those-roles-move = ওই ভূমিকাগুলোর মাঝে জায়গা নেই; আগে পাশের একটি সরান
core-community-moving-there-would-take = "{ $role }" সেখানে সরালে এমন সদস্যদের কাছ থেকে সেটি চলে যাবে যাদের আপনি এটি দিতে পারেন না
core-community-only-delete-roles-beneath = আপনি শুধু আপনার নিচের ভূমিকা মুছতে পারেন
core-community-give-everyone-permissions-hold = যে অনুমতি আপনার নেই তা সবাইকে দিতে পারবেন না
core-community-only-channel-permissions-set = চ্যানেলভিত্তিকভাবে শুধু চ্যানেলের অনুমতি নির্ধারণ করা যায়
core-community-no-such-channel-category = এমন কোনো চ্যানেল বা বিভাগ নেই
core-community-owner-holds-every-permission = মালিকের সর্বত্র সব অনুমতি আছে
core-community-only-set-permissions-hold = আপনি শুধু আপনার নিজের থাকা অনুমতিই, আপনার নিচের ভূমিকা ও সদস্যদের জন্য, নির্ধারণ করতে পারেন
core-community-syncing-swaps-permissions-set = সিঙ্ক করলে এমন অনুমতি বদলে যায় যা আপনি নির্ধারণ করতে পারেন না; যিনি পারেন তাঁকে বলুন
core-community-change-who-see-private = এই প্রাইভেট চ্যানেল কে দেখতে পারবে তা আপনি বদলাতে পারবেন না: এতে আপনার নিজেরই অ্যাক্সেস নেই।
core-community-device-hold-channel-key = এই ডিভাইসে ওই চ্যানেলের কী নেই
core-community-active-signer-account = সক্রিয় সাইনার এই অ্যাকাউন্টের নয়
core-community-roster-read-whole-no-key-delivered = সদস্যতালিকা পুরোটা পড়া যায়নি; কোনো কী পাঠানো হয়নি
core-community-only-owner-moves-community = শুধু মালিকই কমিউনিটিকে নতুন ভূমিকা ব্যবস্থায় নিতে পারেন
core-community-already-uses-new-roles = এই কমিউনিটি আগে থেকেই নতুন ভূমিকা ব্যবস্থা ব্যবহার করছে
core-community-moves-new-roles-most = সর্বোচ্চ { $max }টি চ্যানেল থাকলে তবেই কমিউনিটিকে নতুন ভূমিকা ব্যবস্থায় নেওয়া যায়
core-community-too-many-roles-carry = স্থানান্তর করার জন্য ভূমিকা অনেক বেশি
core-community-the-control-plane-couldn-t-be = কন্ট্রোল প্লেন পুরোটা পড়া যায়নি; কিছুই বদলানো হয়নি
core-community-member-holds-permissions-their = এই সদস্যের এমন অনুমতি আছে যা আপনার নেই, তাই তাঁর সিদ্ধান্তগুলো রাখা যাচ্ছে না; যাঁর আছে তাঁকে বলুন
core-community-member-decided-more-than = এই সদস্য একটি রেকর্ডে ধরার চেয়ে বেশি সিদ্ধান্ত নিয়েছেন; কিছুই বদলানো হয়নি
core-community-member-earlier-record-being = এই সদস্যের আগের রেকর্ড পরিবেশিত হচ্ছে না; কিছুই বদলানো হয়নি, একটু পরে আবার চেষ্টা করুন
core-community-only-owner-sets-owner = শুধু মালিকই মালিকের ভূমিকা নির্ধারণ করতে পারেন
core-community-owner-holds-roles-only = মালিকের ভূমিকা শুধু নতুন ভূমিকা ব্যবস্থায়ই থাকে
core-community-only-change-roles-members = আপনি শুধু আপনার নিচের সদস্যদের ভূমিকা বদলাতে পারেন
core-community-grant-beneath-own-role = আপনি "{ $role }" দিতে পারবেন না: এটি আপনার নিজের ভূমিকার নিচে নয়
core-community-remove-beneath-own-role = আপনি "{ $role }" সরাতে পারবেন না: এটি আপনার নিজের ভূমিকার নিচে নয়
core-community-member-holds-most-roles = একজন সদস্যের সর্বোচ্চ { $max }টি ভূমিকা থাকতে পারে
core-community-give-opens-access-someone = আপনি { $what } দিতে পারবেন না: এটি { $channels } খুলে দেয় যেখানে আপনার অ্যাক্সেস নেই। অ্যাক্সেস আছে এমন কাউকে দিতে হবে, অথবা আগে অ্যাক্সেস নিন।
core-community-member-current-grant-could = এই সদস্যের বর্তমান অনুমোদন আনা যায়নি; রিলে কন্ট্রোল প্লেন পরিবেশন করলে আবার চেষ্টা করুন
core-community-editing-banlist-needs-ban = নিষিদ্ধ তালিকা সম্পাদনায় BAN অনুমতি লাগে
core-community-you-do-not-outrank-a-member = এই নিষেধাজ্ঞা যে সদস্যকে লক্ষ্য করে, আপনি তাঁর ওপরের পদে নেই
core-community-private-channel-details-sealed = এই প্রাইভেট চ্যানেলের বিবরণ এমন একটি কী দিয়ে সিল করা যা এই ডিভাইসে নেই
core-community-history-read-full-try = এই কমিউনিটির ইতিহাস পুরোটা পড়া যায়নি; একটু পরে আবার চেষ্টা করুন

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } কোনো রিলে ঠিকানা নয়
core-move-community-needs-least-one = একটি কমিউনিটির অন্তত একটি রিলে লাগে
core-move-community-lists-most-relays = একটি কমিউনিটি সর্বোচ্চ { $max }টি রিলে তালিকাভুক্ত করতে পারে
core-move-answer = { $relay } সাড়া দেয়নি
core-move-account-changed-during-move = স্থানান্তরের সময় অ্যাকাউন্ট বদলে গেছে
core-move-accept-which-concord-community = { $relay } { $what } গ্রহণ করে না, অথচ Concord কমিউনিটির এটি লাগে, তাই কিছুই বদলানো হয়নি। সে বলেছে: { $error }
core-move-rate-limiting-check-relay = এটি যাচাইয়ের গতি সীমিত করছিল, আর যে রিলে ব্যস্ত সময়ে গ্রহণ করা জিনিস ফেলে দেয় তা ব্যস্ত থাকলে এই কমিউনিটির পোস্ট হারিয়ে ফেলবে।
core-move-said-saved-test-but = { $relay } বলেছে সে একটি পরীক্ষামূলক { $what } সংরক্ষণ করেছে, কিন্তু ফেরত দিচ্ছে না, তাই কিছুই বদলানো হয়নি।{ $load }
core-move-only-reached-over-device = { $relay }-এ শুধু { $kind } দিয়ে পৌঁছানো যায়, আর এই ডিভাইস এখন { $kind } ব্যবহার করছে না, তাই যাচাই করা যায়নি এবং কিছুই বদলানো হয়নি।
core-move-checking = { $relay } যাচাই করা হচ্ছে
core-move-checking-relays = { $count ->
    [one] { $count }টি রিলে
   *[other] { $count }টি রিলে
} যাচাই করা হচ্ছে
core-move-copying-message-history-far = বার্তার ইতিহাস কপি হচ্ছে (এ পর্যন্ত { $count })
core-move-refused-some-message-history = { $relay } কিছু বার্তার ইতিহাস প্রত্যাখ্যান করেছে ({ $error })
core-move-catching-up-anything-posted = ইতিমধ্যে যা পোস্ট হয়েছে তা ধরা হচ্ছে
core-move-channel-histories-read-whole = পুরনো রিলেগুলো থেকে { $count ->
    [one] { $count }টি চ্যানেলের ইতিহাস
   *[other] { $count }টি চ্যানেলের ইতিহাস
} পুরোটা পড়া যায়নি, তাই নতুনগুলোতে কিছু পুরনো পোস্ট নাও থাকতে পারে
core-move-reading-community-from-relays = রিলে থেকে কমিউনিটি পড়া হচ্ছে
core-move-none-relays-could-read = এর কোনো রিলেই পড়া যায়নি
core-move-read-end = { $relay } শেষ পর্যন্ত পড়া যায়নি
core-move-read-whole = এটি পুরোটা পড়া যায়নি
core-move-community-rules-read-full = এই কমিউনিটির নিয়মগুলো পুরোটা পড়া যায়নি ({ $error }), তাই কিছুই বদলানো হয়নি।
core-move-parts-community-history-read = কমিউনিটির ইতিহাসের { $count ->
    [one] { $count }টি অংশ
   *[other] { $count }টি অংশ
} পুরনো রিলেগুলো থেকে পুরোটা পড়া যায়নি
core-move-copying-community-structure = কমিউনিটির কাঠামো কপি হচ্ছে
core-move-accept-all-community-events = { $relay } কমিউনিটির সব ইভেন্ট গ্রহণ করেনি, তাই কিছুই বদলানো হয়নি। সে বলেছে: { $error }
core-move-confirming-holds = { $relay }-এ আছে কি না নিশ্চিত করা হচ্ছে
core-move-accepted-community-events-but = { $relay } কমিউনিটির ইভেন্টগুলো গ্রহণ করেছে, কিন্তু সবগুলো ফেরত দিচ্ছে না, তাই কিছুই বদলানো হয়নি।
core-move-announcing-move = স্থানান্তরের ঘোষণা দেওয়া হচ্ছে
core-move-community-no-longer-held = এই কমিউনিটি আর আপনার কাছে নেই
core-move-community-relays-changed-while = এই স্থানান্তর চলার সময় কমিউনিটির রিলে বদলে গেছে, তাই কিছুই ঘোষণা করা হয়নি; আবার চেষ্টা করুন
core-move-none-current-relays-took = বর্তমান কোনো রিলেই ঘোষণা নেয়নি, তাই সদস্যরা স্থানান্তরের কথা জানতে পারতেন না এবং কিছুই বদলানো হয়নি ({ $error })
core-move-take-announcement = { $relay } ঘোষণা নেয়নি ({ $error })
core-move-updating-community-list = আপনার কমিউনিটি তালিকা হালনাগাদ হচ্ছে

## Posting in a community channel.

core-channel-join-calls-channel = আপনি এই চ্যানেলের কলে যোগ দিতে পারবেন না
core-channel-only-channel-writers-post = এখানে শুধু এই চ্যানেলের লেখকরাই পোস্ট করতে পারেন

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = লেখার আগে অ্যাকাউন্ট বদলে গেছে; এর কী আর আনলক করা নেই
core-crypto-decryption-failed-wrong-key = ডিক্রিপশন ব্যর্থ হয়েছে (ভুল কী বা নষ্ট ডেটা)
core-crypto-account-key-derivation-from = এই অ্যাকাউন্টের কী ডেরিভেশন Vector-এর একটি নতুন সংস্করণের; আনলক করতে আপডেট করুন
core-crypto-account-key-derivation-record = এই অ্যাকাউন্টের কী ডেরিভেশন রেকর্ড নষ্ট হয়ে গেছে
core-crypto-account-encryption-changed-while = আনলক করার সময় এই অ্যাকাউন্টের এনক্রিপশন বদলে গেছে; আবার আপনার পিন কোড দিন
core-crypto-incorrect-password = পাসওয়ার্ড ভুল
core-crypto-encryption-failed = এনক্রিপশন ব্যর্থ হয়েছে: { $error }
core-crypto-file-too-large-encrypt = একটি সংযুক্তি হিসেবে এনক্রিপ্ট করার জন্য ফাইল অতি বড় (৬৪ GiB-এর বেশি)
core-crypto-refusing-download-name-outside = ডাউনলোড ফোল্ডারের বাইরের ডাউনলোড নাম প্রত্যাখ্যান করা হলো
core-crypto-file-changed-while-being = পাঠানোর সময় ফাইলটি বদলে গেছে। পাঠাতে আবার সংযুক্ত করুন।

## Deleting messages.

core-delete-account-changed-before-deletion = মুছে ফেলা সাইন হওয়ার আগে অ্যাকাউন্ট বদলে গেছে

## Emoji packs.

core-emoji-pack-not-found-any = কোনো রিলেতে প্যাক পাওয়া যায়নি
core-emoji-equip-most-packs-remove = আপনি সর্বোচ্চ { $max }টি প্যাক ব্যবহার করতে পারেন। আরেকটি যোগ করতে একটি সরান।
core-emoji-pack-hold-most-emojis = একটি প্যাকে সর্বোচ্চ { $max }টি ইমোজি থাকতে পারে।
core-emoji-cannot-delete-pack-own = যে প্যাকের মালিক আপনি নন তা মোছা যাবে না
core-emoji-account-swapped-during-reorder = সাজানোর সময় অ্যাকাউন্ট বদলে গেছে — বাতিল করা হয়েছে

## Sending messages and files.

core-send-too-large-send-once = পাঠানোর জন্য অতি বড়: এনক্রিপ্ট হওয়ার পর { $size }, অথচ রিলে সর্বোচ্চ ৬৪ KB নেয়
core-send-read-file = ফাইলটি পড়া যায়নি: { $error }
core-send-upload-failed = আপলোড ব্যর্থ হয়েছে:
core-send-upload-failed-error = আপলোড ব্যর্থ হয়েছে: { $error }
core-send-no-relay-accepted-message = কোনো রিলে বার্তাটি গ্রহণ করেনি।
core-send-failed-send-dm-after = { $max }বার চেষ্টার পরও ডিএম পাঠানো যায়নি (কোনো রিলে গিফট-র‍্যাপ গ্রহণ করেনি)
core-send-invalid-npub = npub সঠিক নয়: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = { $port } পোর্টের সার্ভিসটি I2P SAM ব্রিজ নয়।
core-i2p-sam-port = { $port } পোর্টে SAM { $version }
core-i2p-not-answering = সাড়া দিচ্ছে না
core-i2p-building = তৈরি হচ্ছে… { $seconds } সে.
core-i2p-off-i2p-only = বন্ধ (শুধু-I2P)
core-i2p-no-outproxy-answering = কোনো আউটপ্রক্সি সাড়া দিচ্ছে না
core-i2p-through = { $name } দিয়ে
core-i2p-not-used-yet = এখনো ব্যবহার হয়নি
core-i2p-reach-i2p-router-127 = 127.0.0.1:{ $port }-এ আপনার I2P রাউটারে পৌঁছানো যাচ্ছে না।
core-i2p-router-open-session = আপনার রাউটার সেশন খুলতে পারেনি: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P সেশন হারিয়ে গেছে। আবার সংযুক্ত হচ্ছে।
core-i2p-refused-port = { $port } পোর্ট প্রত্যাখ্যান করেছে ({ $code })
core-i2p-busy = ব্যস্ত ({ $code })
core-i2p-router-closed-session = রাউটার সেশন বন্ধ করে দিয়েছে
core-i2p-router-closed-connection = রাউটার সংযোগ বন্ধ করে দিয়েছে
core-i2p-no-router-answered-port = { $port } পোর্টে কোনো রাউটার সাড়া দেয়নি
core-i2p-found-router-sam = একটি রাউটার পাওয়া গেছে। SAM { $version }।
core-i2p-no-router-answered-on-this-port = এই পোর্টে কোনো রাউটার সাড়া দেয়নি।
core-i2p-port-sam-bridge = এই পোর্টটি SAM ব্রিজ নয়।
core-i2p-router-asks-sam-username = আপনার রাউটার SAM ইউজারনেম ও পাসওয়ার্ড চাইছে।
core-i2p-router-turned-down-sam = আপনার রাউটার SAM ইউজারনেম বা পাসওয়ার্ড প্রত্যাখ্যান করেছে।
core-i2p-router-sam-too-old = আপনার রাউটারের SAM অতি পুরনো। Vector-এর ৩.২ বা নতুন লাগে।
core-i2p-router-speaks-sam-vector = আপনার রাউটার SAM { $version } বোঝে। Vector-এর ৩.২ বা নতুন লাগে।
core-i2p-looking = খোঁজা হচ্ছে…
core-i2p-tunnels = টানেল
core-i2p-ready = প্রস্তুত
core-i2p-waiting = অপেক্ষা করা হচ্ছে…

## Preparing an image to send.

core-image-svg-images-supported-use = SVG ছবি সমর্থিত নয়; PNG, JPEG, GIF বা WebP ব্যবহার করুন
core-image-not-image-vector-read = Vector পড়তে পারে এমন ছবি নয় (PNG, JPEG, GIF বা WebP)
core-image-read-strip-metadata = মেটাডেটা মুছতে এই { $format } পড়া যায়নি
core-image-x-too-many-pixels = এই ছবিটি { $width }x{ $height }: পুনরায় এনকোড করার জন্য পিক্সেল অনেক বেশি
core-image-brought-under-kb = এই ছবিটি { $size } KB-এর নিচে আনা যায় না
core-image-gif-declares-x-canvas = এই GIF { $width }x{ $height } ক্যানভাস ঘোষণা করেছে; সর্বোচ্চ ৪০৯৬x৪০৯৬

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = শুধু-I2P চালু আছে, তাই তাদের ইনবক্স রিলেগুলো বন্ধ।
core-inbox-their-inbox-relays-only = তাদের ইনবক্স রিলেগুলোতে শুধু { $network } দিয়ে পৌঁছানো যায়।
core-inbox-none-their-inbox-relays = তাদের কোনো ইনবক্স রিলেই এই নেটওয়ার্কে পৌঁছানো যাচ্ছে না।
core-inbox-i2p-only-vector-find = শুধু-I2P চালু আছে, তাই Vector তাদের ইনবক্স রিলে খুঁজে পাচ্ছে না।
core-inbox-vector-find-their-inbox = এই নেটওয়ার্কে Vector তাদের ইনবক্স রিলে খুঁজে পাচ্ছে না।

## Communities, files and messages.

core-app-dms-no-per-message = ডিএম-এ প্রতিটি বার্তার আলাদা মেয়াদ নেই
core-app-only-own-author-withdraw = শুধু রিঅ্যাকশনের নিজের লেখকই সেটি প্রত্যাহার করতে পারেন
core-app-empty-image-file = ছবির ফাইল খালি
core-app-no-blossom-servers-configured = কোনো Blossom সার্ভার সেট করা নেই
core-app-not-vector-invite-link = এটি Vector আমন্ত্রণ লিংক নয়
core-app-community-been-dissolved-invite = এই কমিউনিটি ভেঙে দেওয়া হয়েছে — আমন্ত্রণ সরানো হয়েছে
core-app-npub-hex-pubkey = { $bot } কোনো npub বা হেক্স পাবলিক কী নয়
core-app-empty-file = ফাইল খালি
core-app-community-been-dissolved = এই কমিউনিটি ভেঙে দেওয়া হয়েছে
core-app-reacted-message-not-found = যে বার্তায় রিঅ্যাক্ট করা হয়েছিল তা পাওয়া যায়নি
core-app-message-not-found-already = বার্তা পাওয়া যায়নি (আগেই মুছে গেছে?)
core-app-no-such-channel-community = এই কমিউনিটিতে এমন কোনো চ্যানেল নেই
core-app-private-channel-no-key = এই প্রাইভেট চ্যানেলের এখনো কোনো কী নেই (রিকী পাঠানোর অপেক্ষায়)
core-app-moderation-tools-require-concord = মডারেশন টুলের জন্য Concord v2 কমিউনিটি লাগে
core-app-policies-require-concord-v2 = নীতির জন্য Concord v2 কমিউনিটি লাগে
core-app-policy-exceeds-maximum-document = নীতিটি ডকুমেন্টের সর্বোচ্চ আকার ছাড়িয়ে গেছে
core-app-none-relays-answered = আপনার কোনো রিলেই সাড়া দেয়নি
core-app-founding-requires-concord-v2 = নতুন করে গড়তে Concord v2 কমিউনিটি লাগে
core-app-kicking-requires-concord-v2 = বের করে দিতে Concord v2 কমিউনিটি লাগে
core-app-pins-only-available-concord = পিন শুধু Concord v2 কমিউনিটিতে পাওয়া যায়
core-app-message-not-pinned = ওই বার্তা পিন করা নেই
core-app-pin-carries-no-attachment = এই পিনে কোনো সংযুক্তি নেই
core-app-roles-need-concord-v2 = ভূমিকার জন্য Concord v2 কমিউনিটি লাগে
core-app-new-roles-channel-access = নতুন ভূমিকা ব্যবস্থায় চ্যানেলের অ্যাক্সেস চ্যানেলেই নির্ধারণ করা হয়
core-app-needs-concord-v2-community = এর জন্য Concord v2 কমিউনিটি লাগে
core-app-rescuing-requires-concord-v2 = উদ্ধারের জন্য Concord v2 কমিউনিটি লাগে
core-app-community-image-url-refused = কমিউনিটির ছবির URL প্রত্যাখ্যাত হয়েছে: { $error }
core-app-community-image-too-large = কমিউনিটির ছবি অতি বড়
core-app-community-image-failed-integrity = কমিউনিটির ছবি অখণ্ডতা যাচাইয়ে ব্যর্থ হয়েছে
core-app-relay-address = { $relay } কোনো রিলে ঠিকানা নয়
core-app-voice-relay-https-address = { $relay }: ভয়েস রিলে একটি https:// ঠিকানা
core-app-most-voice-relays = সর্বোচ্চ { $max }টি ভয়েস রিলে
core-app-join-leave-messages-go = যোগদান ও প্রস্থানের বার্তা একটি চ্যাট চ্যানেলে যায়
core-app-new-members-start-public = নতুন সদস্যরা একটি সর্বজনীন টেক্সট বা ফোরাম চ্যানেলে শুরু করেন
core-app-send-uncompressed-share = { $error }; যেমন আছে তেমন শেয়ার করতে এটি সংকুচিত না করে পাঠান
core-app-invalid-nsec = nsec সঠিক নয়: { $error }

## Files kept on this device.

core-media-file-changed-while-being = ভেতরে আনার সময় ফাইলটি বদলে গেছে
core-media-keep-file = ফাইলটি রাখা যায়নি: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = শুধু HTTP(S) URL অনুমোদিত
core-net-private-internal-ip-addresses = প্রাইভেট/অভ্যন্তরীণ IP ঠিকানা অনুমোদিত নয়
core-net-local-hostnames-not-allowed = লোকাল হোস্টনেম অনুমোদিত নয়
core-net-vector-open-local-proxy = Vector তার লোকাল প্রক্সি খুলতে পারেনি।
core-net-network-changed = নেটওয়ার্ক বদলে গেছে।

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = পোস্ট, নিবন্ধ বা ভিডিওর রেফারেন্স নয়
core-embed-not-found-any-relay = কোনো রিলেতে পাওয়া যায়নি
core-embed-repost-say-what-reposted = এই রিপোস্ট কী রিপোস্ট করা হয়েছে তা বলে না
core-embed-reposted-post-wasn-found = রিপোস্ট করা পোস্ট পাওয়া যায়নি
core-embed-unsupported-nostr-event-kind = অসমর্থিত Nostr ইভেন্ট (kind { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = একটি বার্তা পাঠিয়েছে
core-notify-sent-you-a-message = আপনাকে একটি বার্তা পাঠিয়েছে
core-notify-new-message = নতুন বার্তা
core-notify-received-message = আপনি একটি বার্তা পেয়েছেন

## Pinned chats.

core-pins-pin-up-chats-unpin = আপনি সর্বোচ্চ { $max }টি চ্যাট পিন করতে পারেন — আগে একটি পিন সরিয়ে নিন
core-pins-chat-not-pinned = ওই চ্যাট পিন করা নেই

## Your profile.

core-profile-relays-one-vector-read = রিলেগুলোতে থাকা আপনার প্রোফাইল Vector পড়তে পারে এমন নয়, তাই যেমন ছিল তেমনই রাখা হয়েছে
core-profile-find-profile-relays = আপনার রিলেগুলোতে আপনার প্রোফাইল পাওয়া যায়নি
core-profile-read-profile-from-relays = আপনার রিলেগুলো থেকে আপনার প্রোফাইল পড়া যায়নি

## The community rail and its folders.

core-rail-arranged-newer-version-vector = এই রেইল Vector-এর একটি নতুন সংস্করণে সাজানো হয়েছে
core-rail-holds-most-folders = একটি রেইলে সর্বোচ্চ { $max }টি ফোল্ডার থাকতে পারে
core-rail-no-such-folder = এমন কোনো ফোল্ডার নেই
core-rail-no-such-row = এমন কোনো সারি নেই
core-rail-no-such-community = এমন কোনো কমিউনিটি নেই

## Downloading files.

core-download-file-exceeds-maximum-download = ফাইল ডাউনলোডের সর্বোচ্চ আকার ছাড়িয়ে গেছে
core-download-cancelled = ডাউনলোড বাতিল হয়েছে
core-download-failed-prepare-download = ডাউনলোড প্রস্তুত করা যায়নি
core-download-failed-save-download = ডাউনলোড সংরক্ষণ করা যায়নি

## Disappearing messages.

core-expiry-message-already-expired = ওই বার্তার মেয়াদ আগেই শেষ হয়ে গেছে

## Remote signers.

core-signer-network-changed-try-again = নেটওয়ার্ক বদলে গেছে। আবার চেষ্টা করুন।
core-signer-connected-yet = আপনার সাইনার এখনো সংযুক্ত হয়নি।
core-signer-invalid-bunker-url = বাঙ্কার URL সঠিক নয়: { $error }

## Start menu pins.

core-start-pinned = এটি পিন করা যায় না
core-start-pins-were-arranged-newer = আপনার পিনগুলো Vector-এর একটি নতুন সংস্করণে সাজানো হয়েছে; বদলাতে আপডেট করুন
core-start-holds-up-pins = স্টার্টে সর্বোচ্চ { $max }টি পিন রাখা যায়

## Settings synced between your devices.

core-sync-archive-full-chats = আর্কাইভ ভরে গেছে ({ $max }টি চ্যাট)
core-sync-still-syncing-settings-try = আপনার সেটিংস এখনো সিঙ্ক হচ্ছে, একটু পরে আবার চেষ্টা করুন
core-sync-list-full-would-no = এই তালিকা ভরে গেছে: এটি আর একটি ইভেন্টে ধরবে না

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = এই সার্ভারে পৌঁছাতে Tor এক্সিটের সময় শেষ হয়ে গেছে।
core-tor-timed-out-building-path = পথ তৈরি করতে Tor-এর সময় শেষ হয়ে গেছে। আবার চেষ্টা করুন।
core-tor-server-refused-connection-from = এই সার্ভার Tor থেকে আসা সংযোগ প্রত্যাখ্যান করেছে।
core-tor-no-tor-exit-allows = কোনো Tor এক্সিট এই পোর্টের অনুমতি দেয় না।
core-tor-exit-find-server = Tor এক্সিট এই সার্ভার খুঁজে পায়নি।
core-tor-exit-reach-server = Tor এক্সিট এই সার্ভারে পৌঁছাতে পারেনি।
core-tor-server-closed-connection = এই সার্ভার সংযোগ বন্ধ করে দিয়েছে।
core-tor-relays-busy-try-again = Tor রিলেগুলো ব্যস্ত। আবার চেষ্টা করুন।
core-tor-onion-service-found = এই অনিয়ন সার্ভিস খুঁজে পাওয়া যাচ্ছে না।
core-tor-onion-service-online-right = এই অনিয়ন সার্ভিস এখন অনলাইনে নেই।
core-tor-reach-onion-service = এই অনিয়ন সার্ভিসে পৌঁছানো যায়নি।
core-tor-onion-service-answered-incorrectly = এই অনিয়ন সার্ভিস ভুল উত্তর দিয়েছে।
core-tor-onion-service-needs-key = এই অনিয়ন সার্ভিসের এমন একটি কী লাগে যা Vector-এর কাছে নেই।
core-tor-onion-address-valid = ওই অনিয়ন ঠিকানা সঠিক নয়।
core-tor-reach-server = Tor এই সার্ভারে পৌঁছাতে পারেনি।
core-tor-needs-data-directories = Tor-এর ডেটা ডিরেক্টরি লাগে।
core-tor-timed-out-after = { $seconds } সেকেন্ড পর Tor-এর সময় শেষ হয়ে গেছে।
core-tor-closed-connection = Tor সংযোগ বন্ধ করে দিয়েছে।
core-tor-program-port-tor = এই পোর্টের প্রোগ্রামটি Tor নয়।
core-tor-refused-vector-connection = Tor Vector-এর সংযোগ প্রত্যাখ্যান করেছে।
core-tor-answered-incorrectly = Tor ভুল উত্তর দিয়েছে।
core-tor-exit-policy-refused-connection = Tor-এর এক্সিট নীতি এই সংযোগ প্রত্যাখ্যান করেছে।
core-tor-exit-reach-server-network = Tor এক্সিট এই সার্ভারের নেটওয়ার্কে পৌঁছাতে পারেনি।
core-tor-onion-service-descriptor-invalid = এই অনিয়ন সার্ভিসের ডেস্ক্রিপটর সঠিক নয়।
core-tor-waiting-tor-port-open = { $port } পোর্টে Tor-এর অপেক্ষা করা হচ্ছে। Tor Browser খুলুন বা tor চালু করুন।
core-tor-waiting-tor-open-tor = Tor-এর অপেক্ষা করা হচ্ছে। Tor Browser খুলুন বা tor চালু করুন।
core-tor-vector-built-without-tor = Vector `tor` ফিচার ছাড়া বানানো হয়েছে।
core-tor-install-via-brew-install = `brew install obfs4proxy` দিয়ে ইনস্টল করুন।
core-tor-install-via-apt-install = `apt install obfs4proxy` দিয়ে ইনস্টল করুন (বা আপনার ডিস্ট্রোর প্যাকেজ ম্যানেজার দিয়ে)।
core-tor-download-obfs4proxy-exe-from = torproject.org থেকে `obfs4proxy.exe` ডাউনলোড করে PATH-এ যোগ করুন।
core-tor-obfs4-supported-android-yet = Android-এ এখনো Obfs4 সমর্থিত নয়।
core-tor-install-obfs4proxy-platform-add = আপনার প্ল্যাটফর্মের জন্য `obfs4proxy` ইনস্টল করে PATH-এ যোগ করুন।
core-tor-obfs4-bridges-configured-but = Obfs4 ব্রিজ সেট করা আছে, কিন্তু `obfs4proxy` (বা `lyrebird`) পাওয়া যায়নি। { $hint }
core-tor-not-running = Tor চলছে না

## Moving your account to another device.

core-transfer-code-look-right-number = কোডটি ঠিক মনে হচ্ছে না। এটি একটি সংখ্যা ও তিনটি শব্দ, যেমন 7-orbit-lemon-stage।
core-transfer-one-code-words-check = "{ $word }" কোডের শব্দগুলোর একটি নয়। বানান দেখে নিন।
core-transfer-account-no-key-device = এই ডিভাইসে সরানোর মতো এই অ্যাকাউন্টের কোনো কী নেই
core-transfer-newer-transfer-replaced-one = একটি নতুন স্থানান্তর এটিকে প্রতিস্থাপন করেছে
core-transfer-no-transfer-running = কোনো স্থানান্তর চলছে না
core-transfer-codes-match-check-code = কোড মেলেনি। কোডটি দেখে আবার চেষ্টা করুন।
core-transfer-another-device-tried-use = অন্য একটি ডিভাইস এই কোড ব্যবহার করতে চেয়েছিল, তাই স্থানান্তর থেমে গেছে। নতুন কোড দিয়ে আবার শুরু করুন।
core-transfer-both-devices-signed-new = দুটি ডিভাইসেই সাইন ইন করা আছে। নতুন ডিভাইসে সাইন ইন স্ক্রিনে "অন্য ডিভাইস দিয়ে সাইন ইন" বেছে নিন।
core-transfer-neither-device-signed-signed = কোনো ডিভাইসেই সাইন ইন করা নেই। আপনার সাইন ইন করা ডিভাইসে সেটিংস খুলে "অন্য ডিভাইসে সাইন ইন" বেছে নিন।
core-transfer-other-device-running-different = অন্য ডিভাইসে Vector-এর ভিন্ন সংস্করণ চলছে। দুটোই আপডেট করে আবার চেষ্টা করুন।
core-transfer-declined-other-device = আপনার অন্য ডিভাইসে স্থানান্তর প্রত্যাখ্যান করা হয়েছে।
core-transfer-account-arrive-intact-nothing = অ্যাকাউন্ট অক্ষত অবস্থায় পৌঁছায়নি, তাই কিছুই সংরক্ষণ হয়নি। আবার চেষ্টা করুন।
core-transfer-number-entered-wrong-too = সংখ্যাটি অনেকবার ভুল দেওয়া হয়েছে। আবার শুরু করুন।
core-transfer-something-went-wrong-between = ডিভাইস দুটির মধ্যে কিছু ভুল হয়েছে। আবার চেষ্টা করুন।
core-transfer-both-devices-same-side = দুটি ডিভাইসই স্থানান্তরের একই দিকে আছে। একটিতে সাইন ইন করা এবং অন্যটি নতুন হতে হবে।
core-transfer-the-number-was-entered-wrong-too = আপনার অন্য ডিভাইসে সংখ্যাটি অনেকবার ভুল দেওয়া হয়েছে। আবার শুরু করুন।
core-transfer-other-device-stopped-waiting = আপনার অন্য ডিভাইস অপেক্ষা থামিয়ে দিয়েছে। আবার শুরু করুন।
core-transfer-cancelled-other-device = আপনার অন্য ডিভাইসে স্থানান্তর বাতিল করা হয়েছে।
core-transfer-lost-connection-relays-check = রিলেগুলোর সাথে সংযোগ হারিয়েছে। আপনার সংযোগ এবং ডিভাইসের ঘড়ি ঠিক আছে কি না দেখুন।
core-transfer-nothing-happened-while-transfer = কিছুক্ষণ কিছুই ঘটেনি, তাই স্থানান্তর থেমে গেছে। প্রস্তুত হলে আবার শুরু করুন।
core-transfer-code-expired-start-again = কোডের মেয়াদ শেষ। নতুন কোডের জন্য আবার শুরু করুন।
core-transfer-reach-relays-check-connection = রিলেগুলোতে পৌঁছানো যায়নি। আপনার সংযোগ দেখে আবার চেষ্টা করুন।

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = এটি সঠিক সার্ভার ঠিকানা নয়।
core-network-enter-b32-i2p-address = একটি .b32.i2p ঠিকানা দিন।
core-network-enter-onion-address = একটি .onion ঠিকানা দিন।
core-network-addresses-supported-yet = { $kind } ঠিকানা এখনো সমর্থিত নয়।
core-network-already-running = একটি নেটওয়ার্ক আগে থেকেই চলছে।
core-network-add-up-8-outproxies = আপনি সর্বোচ্চ ৮টি আউটপ্রক্সি যোগ করতে পারেন।
core-network-enter-name-up-32 = সর্বোচ্চ ৩২ অক্ষরের একটি নাম দিন।
core-network-enter-b32-i2p-i2p = একটি .b32.i2p বা .i2p ঠিকানা দিন।
core-network-outproxy-already-list = এই আউটপ্রক্সি তালিকায় আগে থেকেই আছে।
core-network-keep-one-outproxy-turn = একটি আউটপ্রক্সি চালু রাখুন, অথবা শুধু-I2P চালু করুন।
core-network-save-applies-until-vector = এটি সংরক্ষণ করা যায়নি। Vector পুনরায় চালু না হওয়া পর্যন্ত এটি প্রযোজ্য থাকবে।
core-network-i2p-address = I2P ঠিকানা
core-network-vector-still-connecting = Vector এখনো সংযুক্ত হচ্ছে।
core-network-still-connecting = { $network } এখনো সংযুক্ত হচ্ছে।
core-network-cant-reach-tor = 127.0.0.1:{ $port }-এ Tor-এ পৌঁছানো যাচ্ছে না।
core-network-i2p-name-router-address = এই I2P নাম আপনার রাউটারের অ্যাড্রেস বুকে নেই। এর .b32.i2p ঠিকানা ব্যবহার করুন।
core-network-i2p-address-online-right = এই I2P ঠিকানা এখন অনলাইনে নেই।
core-network-outproxy-reach-server = { $name } আউটপ্রক্সি এই সার্ভারে পৌঁছাতে পারেনি।
core-network-no-outproxy-here-allows = এখানকার কোনো আউটপ্রক্সি { $port } পোর্টের অনুমতি দেয় না।
core-network-timed-out = সময় শেষ।
core-network-use-wss-ws-i2p = wss:// ব্যবহার করুন, অথবা .i2p বা .onion ঠিকানার জন্য ws://।
core-network-relay-url-must-include = রিলে URL-এ একটি হোস্ট থাকতে হবে
core-network-server-only-reachable-over = এই সার্ভারে শুধু { $network } দিয়ে পৌঁছানো যায়।
core-network-vector-reach-addresses-yet = Vector এখনো { $network } ঠিকানায় পৌঁছাতে পারে না।
core-network-i2p-only-server-off = শুধু-I2P চালু আছে, তাই এই সার্ভার বন্ধ।
core-network-i2p-reach-bare-ip = I2P সরাসরি IP ঠিকানায় পৌঁছাতে পারে না।
core-network-local-addresses-reachable-over = লোকাল ঠিকানায় I2P দিয়ে পৌঁছানো যায় না।
core-network-blocked = ব্লক করা: { $detail }
core-network-inside = { $network }-এর ভেতরে
core-network-through = এর { $address } দিয়ে
core-network-through-tor = Tor দিয়ে
core-network-through-outproxy = { $name } আউটপ্রক্সি দিয়ে
core-network-through-an-outproxy = একটি আউটপ্রক্সি দিয়ে
core-network-build-include = এই বিল্ডে { $network } নেই।
core-network-look-up-i2p-only = শুধু-I2P মোডে এটি খোঁজা যায় না।
core-network-relay-list = এই রিলে কোনো { $noun } তালিকাভুক্ত করেনি।
core-network-relay-lists = এই রিলে একটি { $noun } তালিকাভুক্ত করেছে।
core-network-checked-serves = যাচাই হয়েছে। এটি { $host } পরিবেশন করে।
core-network-address-serve-vector-use = এই ঠিকানা { $host } পরিবেশন করে না। Vector এটি ব্যবহার করবে না।
core-network-connect-check-address = এই ঠিকানা যাচাই করতে { $network }-এ সংযুক্ত হন।
core-network-server-no-yet = এই সার্ভারে এখনো কোনো { $address } নেই।
core-network-cancelled = বাতিল হয়েছে।

## Chat wallpapers.

core-wallpaper-image-too-large-mb = ছবি অতি বড় ({ $size } MB)। ওয়ালপেপার সর্বোচ্চ { $max } MB হতে পারে।
core-wallpaper-wallpapers-must-image-files = ওয়ালপেপার ছবির ফাইল হতে হবে।
core-wallpaper-svg-too-complex-use = ওয়ালপেপার হিসেবে ব্যবহারের জন্য ওই SVG অতি জটিল।
core-wallpaper-no-wallpaper-preview-publish = প্রকাশ করার মতো কোনো ওয়ালপেপার প্রিভিউ নেই। আগে একটি ছবি বেছে নিন।
core-wallpaper-upload-failed = ওয়ালপেপার আপলোড ব্যর্থ হয়েছে: { $error }
core-wallpaper-send-wallpaper-check-relays = ওয়ালপেপার পাঠানো যায়নি। আপনি ও আপনার পরিচিতের অভিন্ন রিলেগুলো পৌঁছানো যাচ্ছে কি না দেখে আবার চেষ্টা করুন। ({ $error })
core-wallpaper-download-failed = ওয়ালপেপার ডাউনলোড ব্যর্থ হয়েছে: { $error }
core-wallpaper-remove-wallpaper-check-relays = ওয়ালপেপার সরানো যায়নি। আপনি ও আপনার পরিচিতের অভিন্ন রিলেগুলো পৌঁছানো যাচ্ছে কি না দেখে আবার চেষ্টা করুন। ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = ক্লিপবোর্ড পড়া
core-permission-write-clipboard = ক্লিপবোর্ডে লেখা
core-permission-autoplay-media = মিডিয়া স্বয়ংক্রিয়ভাবে চালানো
core-permission-screen-capture = স্ক্রিন ক্যাপচার
core-permission-midi-devices = MIDI ডিভাইস
core-permission-keep-screen = স্ক্রিন চালু রাখা
core-permission-speaker-selection = স্পিকার নির্বাচন
core-permission-light-sensor = আলো সেন্সর
core-permission-access-microphone-voice-chat = ভয়েস চ্যাট বা রেকর্ডিংয়ের জন্য আপনার মাইক্রোফোন ব্যবহার
core-permission-access-camera-video-calls = ভিডিও কল বা ছবির জন্য আপনার ক্যামেরা ব্যবহার
core-permission-access-device-location = আপনার ডিভাইসের অবস্থান জানা
core-permission-read-text-from-clipboard = আপনার ক্লিপবোর্ড থেকে টেক্সট পড়া
core-permission-copy-text-clipboard = আপনার ক্লিপবোর্ডে টেক্সট কপি করা
core-permission-enter-fullscreen-mode = ফুলস্ক্রিন মোডে যাওয়া
core-permission-automatically-play-audio-video = অডিও ও ভিডিও স্বয়ংক্রিয়ভাবে চালানো
core-permission-capture-screen-window = আপনার স্ক্রিন বা উইন্ডো ক্যাপচার করা
core-permission-connect-midi-instruments-controllers = MIDI যন্ত্র ও কন্ট্রোলারে সংযুক্ত হওয়া
core-permission-play-video-floating-window = ভাসমান উইন্ডোতে ভিডিও চালানো
core-permission-prevent-screen-from-sleeping = আপনার স্ক্রিনকে ঘুমিয়ে পড়া থেকে আটকানো
core-permission-choose-which-speaker-use = অডিওর জন্য কোন স্পিকার ব্যবহার হবে তা বাছাই
core-permission-detect-device-acceleration-movement = ডিভাইসের ত্বরণ ও নড়াচড়া শনাক্ত করা
core-permission-detect-device-rotation-orientation = ডিভাইসের ঘূর্ণন ও অভিমুখ শনাক্ত করা
core-permission-access-compass-magnetic-field = কম্পাস ও চৌম্বকক্ষেত্রের ডেটা জানা
core-permission-detect-ambient-light-levels = পরিবেশের আলোর মাত্রা শনাক্ত করা
core-permission-connect-bluetooth-devices = ব্লুটুথ ডিভাইসে সংযুক্ত হওয়া
core-permission-camera = ক্যামেরা
core-permission-location = অবস্থান
core-permission-fullscreen = ফুলস্ক্রিন
core-permission-accelerometer = অ্যাক্সেলেরোমিটার
core-permission-gyroscope = জাইরোস্কোপ
core-permission-magnetometer = ম্যাগনেটোমিটার
core-permission-bluetooth = ব্লুটুথ

## Mini Apps.

core-miniapp-listing-keeps-app-id = একটি তালিকাভুক্তি তার অ্যাপ আইডি বজায় রাখে
core-miniapp-only-publisher-edit-listing = শুধু এর প্রকাশকই এই তালিকাভুক্তি সম্পাদনা করতে পারেন
core-miniapp-realtime-unavailable = রিয়েলটাইম উপলব্ধ নয়: { $error }
core-miniapp-not-community-channel = কমিউনিটি চ্যানেল নয়
core-miniapp-invalid-mini-app = মিনি অ্যাপ সঠিক নয়: { $error }
core-miniapp-invalid-manifest-too-large = ম্যানিফেস্ট সঠিক নয়: অতি বড়
core-miniapp-invalid-manifest = ম্যানিফেস্ট সঠিক নয়: { $error }
core-search-prepare-failed = সার্চ কোয়েরি প্রস্তুত করা যায়নি: { $error }
core-search-query-failed = সার্চ কোয়েরি চালানো যায়নি: { $error }
