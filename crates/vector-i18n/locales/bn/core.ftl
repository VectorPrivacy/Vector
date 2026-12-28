### bn: machine-drafted, awaiting review by native speakers.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = আপলোড আটকে গেছে: { $server } { $seconds } সেকেন্ড ধরে কিছু নিচ্ছে না ({ $total } বাইটের মধ্যে { $sent } বাইট গেছে)
core-upload-stalled-received-all-bytes = আপলোড আটকে গেছে: পুরো { $total } বাইট পাওয়ার পরও { $server } { $seconds } সেকেন্ডে কোনো উত্তর দেয়নি
core-upload-request-failed = আপলোড করা যায়নি: { $error }
core-upload-no-upload-attempts-were = আপলোড শুরুই হয়নি
core-upload-accepted-upload-but-blob = { $server } ফাইলটি নিয়েছে, কিন্তু সেখান থেকে আর নামানো যাচ্ছে না
core-upload-no-media-server-configured = কোনো মিডিয়া সার্ভার সেট করা নেই।
core-upload-accept-files = { $host } এই ধরনের ফাইল নেয় না: { $kind }
core-upload-refused-files-before = { $host } এর আগে { $size } আকারের ফাইল ফিরিয়ে দিয়েছে।
core-upload-today-upload-allowance-used = { $host } সার্ভারে আজকের { $limit } আপলোডের সীমা শেষ (এ পর্যন্ত { $used })। UTC সময় রাত ১২টায় আবার আপলোড করা যাবে।
core-upload-today-s-upload-allowance-on-is = { $host } সার্ভারে আজকের আপলোডের সীমা শেষ। UTC সময় রাত ১২টায় আবার আপলোড করা যাবে।
core-upload-storage-full-delete-some = { $host } সার্ভারে আপনার জায়গা ভরে গেছে ({ $used } / { $limit })। সেখান থেকে কিছু ফাইল মুছুন, অথবা অন্য সার্ভার ব্যবহার করুন।
core-upload-storage-full = { $host } সার্ভারে আপনার জায়গা ভরে গেছে।
core-upload-allows-files-up-account = { $host } আপনার অ্যাকাউন্ট থেকে সর্বোচ্চ { $limit } আকারের ফাইল নেয়।
core-upload-accept-file-large = { $host } এত বড় ফাইল নেবে না।
core-upload-accept-kind-file = { $host } এই ধরনের ফাইল নেয় না।
core-upload-only-takes-uploads-from = { $host } শুধু নিজের চেনা Vector অ্যাকাউন্ট থেকে আপলোড নেয়। { $detail }
core-upload-rate-limiting-try-again = আপনি খুব দ্রুত আপলোড করছেন, তাই { $host } থামিয়ে রেখেছে। { $seconds } সেকেন্ড পরে আবার চেষ্টা করুন।
core-upload-is-rate-limiting-you-try-again = আপনি খুব দ্রুত আপলোড করছেন, তাই { $host } থামিয়ে রেখেছে। একটু পরে আবার চেষ্টা করুন।
core-upload-out-space = { $host } সার্ভারে আর জায়গা নেই।
core-upload-blocked-file = { $host } এই ফাইলটি ব্লক করেছে।
core-upload-vector-checking-time-relays = Vector আপনার রিলেগুলোর সাথে সময় মিলিয়ে নিচ্ছে। একটু পরে আবার চেষ্টা করুন।
core-upload-turn-decentralised-clock-settings = সেটিংসে “রিলে থেকে সময় নিন” চালু করুন, অথবা এই ডিভাইসের ঘড়ি নিজে থেকে আপডেট হওয়ার অপশনটি চালু করুন।
core-upload-rejected-upload-signature-timestamp = সময় না মেলায় { $host } আপলোডটি নেয়নি। এই ডিভাইসের ঘড়ি ভুল থাকতে পারে।
core-upload-rejected-upload-authorization = { $host } আপলোডের অনুমতি দেয়নি ({ $detail })।
core-upload-hit-internal-error = { $host } সার্ভারের ভেতরে সমস্যা হয়েছে।
core-upload-refused-vector-upload-signature = { $host } Vector-এর আপলোড স্বাক্ষর মেনে নেয়নি ({ $detail })।
core-upload-having-trouble-http = { $host } সার্ভারে সমস্যা চলছে (HTTP { $status })।
core-upload-request-failed-short = আপলোড করা যায়নি
core-upload-cancelled = আপলোড বাতিল করা হয়েছে
core-upload-stalled = আপলোড আটকে গেছে
core-upload-stopped-accepting-file-mid = { $host } মাঝপথে ফাইল নেওয়া বন্ধ করে দিয়েছে।
core-upload-could-not-reached = { $host } সার্ভারের সাথে যোগাযোগ করা যায়নি।
core-upload-altered-file-instead-storing = { $host } ফাইলটি যেমন ছিল তেমন না রেখে বদলে ফেলেছে।
core-upload-no-media-server-is-configured-add = কোনো মিডিয়া সার্ভার সেট করা নেই। সেটিংস → নেটওয়ার্ক থেকে একটি যোগ করুন।
core-upload-no-media-server-accepted = কোনো মিডিয়া সার্ভার ফাইলটি নেয়নি:
core-upload-i2p-only-media-servers = শুধু I2P চালু আছে, তাই আপনার মিডিয়া সার্ভারগুলো বন্ধ।
core-upload-take-uploads-from-account = { $host } এই অ্যাকাউন্টের আপলোড নেবে না।
core-upload-allows-files-up = { $host } সর্বোচ্চ { $bytes } আকারের ফাইল নেয়।
core-upload-invalid-server-url = সার্ভারের URL ঠিক নেই: { $error }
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

core-media-server-url-cannot-empty = URL ফাঁকা রাখা যাবে না
core-media-server-url-must-use-https = URL অবশ্যই https:// বা http:// দিয়ে শুরু হতে হবে
core-media-server-url-must-include-host = URL-এ সার্ভারের নাম থাকতে হবে
core-media-server-invalid-url = URL ঠিক নেই: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = এই মেসেজে আর নতুন রিঅ্যাকশন যোগ করা যাবে না
core-reaction-used-all-new-reactions = এই মেসেজে আপনার নতুন রিঅ্যাকশনের সীমা শেষ

## One-to-one calls.

core-call-calls-not-available = এখানে কল করা যায় না
core-call-voice-available-platform-yet = এই প্ল্যাটফর্মে এখনও ভয়েস চালু হয়নি
core-call-not-available-platform = এই প্ল্যাটফর্মে এটি চলে না
core-call-not-valid-npub = npub ঠিক নেই
core-call-leave-voice-channel-first = আগে ভয়েস চ্যানেল ছেড়ে যান
core-call-already-call = আপনি আগে থেকেই একটি কলে আছেন
core-call-no-incoming-call-accept = ধরার মতো কোনো ইনকামিং কল নেই
core-call-no-call = কোনো কল নেই
core-call-they-cannot-receive-video = তিনি ভিডিও দেখতে পারবেন না
core-call-their-vector-cannot-play = তাঁর Vector আপনার ভিডিও চালাতে পারছে না। নতুন সংস্করণে চলবে।
core-call-screen-recording-off-vector = সিস্টেম সেটিংসে Vector-এর জন্য স্ক্রিন রেকর্ডিং বন্ধ করা আছে

## Voice channels in a community.

core-voice-not-call = আপনি এই কলে নেই
core-voice-unavailable = ভয়েস চালু করা যাচ্ছে না: { $error }
core-voice-end-call-first = আগে চলতি কলটি শেষ করুন
core-voice-channel = এটি ভয়েস চ্যানেল নয়
core-voice-channel-key-hasn-arrived = এই চ্যানেলের এনক্রিপশন কি এখনও এসে পৌঁছায়নি
core-voice-connect-channel = আপনি এই চ্যানেলের কলে যোগ দিতে পারবেন না
core-voice-share-video-channel = আপনি এই চ্যানেলে ভিডিও শেয়ার করতে পারবেন না
core-voice-not-in-that-call = আপনি ওই কলে নেই
core-voice-moderator-muted-call = একজন মডারেটর এই কলে আপনাকে মিউট করেছেন
core-voice-moderator-deafened-call = একজন মডারেটর এই কলে আপনার সাউন্ড বন্ধ করেছেন
core-voice-video-ready-call-yet = এই কলে ভিডিও এখনও তৈরি হয়নি
core-voice-they-share-video-here = তিনি এখানে ভিডিও শেয়ার করতে পারবেন না
core-voice-no-such-channel = এমন কোনো চ্যানেল নেই

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = এক মেসেজে { $count ->
    [one] { $count }টি মিল
   *[other] { $count }টি মিল
}
core-preset-window = নির্দিষ্ট সময়ের মধ্যে { $count ->
    [one] { $count }টি মিল
   *[other] { $count }টি মিল
}
core-preset-trips = যখন ধরা পড়বে: { $thresholds }।
core-preset-list-matched-whole-words = তালিকায় { $count ->
    [one] { $count }টি শব্দ
   *[other] { $count }টি শব্দ
} আছে। আস্ত শব্দ মিললেই ধরা হয়; শব্দের অংশও ধরতে চাইলে দুই পাশে * দিন।
core-preset-link-domains = লিংকের ডোমেইন
core-preset-blocked-subdomains-included = সাবডোমেইনসহ { $count ->
    [one] { $count }টি ডোমেইন
   *[other] { $count }টি ডোমেইন
} ব্লক করা আছে।
core-preset-same-message-repeated = একই মেসেজ বারবার
core-preset-one-account-posting-same = { $minutes ->
    [one] { $minutes } মিনিটের
   *[other] { $minutes } মিনিটের
} মধ্যে এক অ্যাকাউন্ট থেকে একই জিনিস বারবার পোস্ট। ছোট-বড় হাতের অক্ষর, যতিচিহ্ন বা সংখ্যা ধরা হয় না, তাই এগুলো বদলেও লাভ নেই।
core-preset-one-account-posting-the-same-thing = এক অ্যাকাউন্ট থেকে একই জিনিস বারবার পোস্ট। ছোট-বড় হাতের অক্ষর, যতিচিহ্ন বা সংখ্যা ধরা হয় না, তাই এগুলো বদলেও লাভ নেই।
core-preset-posting-too-fast = খুব দ্রুত পোস্ট করা
core-preset-one-account-messages-counted = যা-ই লেখা থাকুক, { $seconds ->
    [one] { $seconds } সেকেন্ডের
   *[other] { $seconds } সেকেন্ডের
} মধ্যে এক অ্যাকাউন্ট থেকে কয়টি মেসেজ এসেছে তা গোনা হয়।
core-preset-mass-tagging = একসাথে অনেককে ট্যাগ করা
core-preset-how-many-distinct-people = এক মেসেজে কতজন আলাদা মানুষকে ট্যাগ করা হয়েছে। একজনকে বারবার ট্যাগ করলেও একবারই গোনা হয়।
core-preset-many-accounts-one-line = অনেক অ্যাকাউন্ট, একই লেখা
core-preset-more-separate-accounts-posting = একই সময়ে { $count }টি বা তার বেশি আলাদা অ্যাকাউন্ট থেকে একই লেখা পোস্ট। রেইড হলে ঠিক এমনটাই দেখা যায়।
core-preset-join-flood = হঠাৎ অনেকের যোগ দেওয়া
core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $minutes } মিনিটের
   *[other] { $minutes } মিনিটের
} মধ্যে { $count } জন বা তার বেশি যোগ দিলে।
core-preset-new-account = নতুন অ্যাকাউন্ট
core-preset-joined-less-than-hours = { $hours ->
    [one] { $hours } ঘণ্টাও
   *[other] { $hours } ঘণ্টাও
} হয়নি যোগ দিয়েছেন।
core-preset-barely-posted = প্রায় কিছুই পোস্ট করেননি
core-preset-posted-most = এ পর্যন্ত সর্বোচ্চ { $count ->
    [one] { $count }টি মেসেজ
   *[other] { $count }টি মেসেজ
} পোস্ট করেছেন।
core-preset-someone-posts-word-from = কেউ আপনার তালিকার কোনো শব্দ পোস্ট করলে।
core-preset-words-catch = যেসব শব্দ ধরা হবে
core-preset-one-per-line-use = প্রতি লাইনে একটি। বড় শব্দের ভেতরের অংশও ধরতে চাইলে *শব্দ* এভাবে লিখুন।
core-preset-someone-posts-link-domain = কেউ আপনার তালিকার কোনো ডোমেইনের লিংক পোস্ট করলে।
core-preset-domains-block = যেসব ডোমেইন ব্লক হবে
core-preset-one-per-line-matches = প্রতি লাইনে একটি। ডোমেইনের সাথে তার সাবডোমেইনও ধরা হয়।
core-preset-one-account-posting-same-thing-over-over = আধা ঘণ্টার মধ্যে এক অ্যাকাউন্ট থেকে একই জিনিস বারবার পোস্ট। ছোট-বড় হাতের অক্ষর, যতিচিহ্ন বা সংখ্যা ধরা হয় না, তাই এগুলো বদলেও লাভ নেই।
core-preset-one-message-naming-crowd = এক মেসেজে একগাদা মানুষকে ট্যাগ করা। আলাদা কতজন, সেটাই গোনা হয়। তাই একজনকে বিশবার পিং করলেও একজনই ধরা হয়: বিরক্তিকর, কিন্তু রেইড নয়।
core-preset-one-account-posting-faster = যা-ই লেখা হোক, একজন মানুষের পক্ষে যত দ্রুত লেখা সম্ভব তার চেয়েও দ্রুত পোস্ট। যে স্প্যামার প্রতিবার লেখা একটু বদলে আলাদা দেখানোর চেষ্টা করে, এটি তাকেও ধরে।
core-preset-over-how-many-seconds = কত সেকেন্ডের মধ্যে
core-preset-span-counts-within-10 = যতটা সময়ের মধ্যে গোনা হবে। ১০ দিলে হঠাৎ আসা একঝাঁক মেসেজ ধরা পড়ে, ৬০ দিলে একটানা চলতে থাকা স্প্যাম।
core-preset-separate-accounts-posting-same = একই সময়ে আলাদা আলাদা অ্যাকাউন্ট থেকে একই লেখা পোস্ট। রেইড হলে ঠিক এমনটাই দেখা যায়।
core-preset-vector-defaults = Vector-এর ডিফল্ট নিয়ম
core-preset-raid-detection-running-here = রেইড ধরার নিয়ম, এখানে আগে থেকেই চালু আছে। সব শর্ত পড়তে খুলুন, অথবা নিজের মতো করে সেভ করুন।
core-preset-swarm-fresh-accounts-posting = একঝাঁক নতুন অ্যাকাউন্ট একই লেখা পোস্ট করছে
core-preset-built-anti-raid-policy = রেইড ঠেকানোর বিল্ট-ইন নিয়ম: রেইড শুরু হলেই ধরে ফেলে, আর সন্দেহভাজনদের তালিকা দিয়ে আপনাকে জানায়, যাতে দ্রুত ব্যবস্থা নিতে পারেন।
core-preset-what-these-rules-do = এই শর্তগুলো কী করে
core-preset-every-rule-runs-here = এখানে যেসব শর্ত চলে, পরপর সাজানো।
core-preset-how-much-takes-trip = কতটা হলে শর্তটি পূরণ হবে, আর ফলাফল কতটা নিশ্চিত।
core-preset-scam-links = প্রতারণার লিংক
core-preset-blocks-link-shorteners-redirectors = যেসব লিংক শর্টনার ও রিডাইরেক্টের আড়ালে প্রতারকরা লুকায়, সেগুলো ব্লক করে।
core-preset-claim-airdrop-bit-ly = bit.ly/… থেকে আপনার এয়ারড্রপ নিন
core-preset-only-catches-shorteners-bundled = শুধু সাথে দেওয়া তালিকার শর্টনার আর আপনার যোগ করা ডোমেইনগুলোই ধরে।
core-preset-also-block-these-domains = এই ডোমেইনগুলোও ব্লক করুন
core-preset-one-per-line-bundled = প্রতি লাইনে একটি। শর্টনারের বিল্ট-ইন তালিকাটি সব সময়ই থাকে।
core-preset-never-flag-these-domains = এই ডোমেইনগুলো কখনও ধরবেন না
core-preset-own-links-docs-anything = আপনার নিজের লিংক, ডকুমেন্ট বা যেগুলোতে আপনার ভরসা আছে।
core-preset-no-spam = স্প্যাম বন্ধ
core-preset-same-message-over-over = এক বা অনেক অ্যাকাউন্ট থেকে বারবার একই মেসেজ।
core-preset-same-pitch-twelve-times = একই প্রচার, বারোবার
core-preset-counts-shapes-not-words = শব্দ নয়, লেখার ধাঁচ দেখে: ছোট-বড় হাতের অক্ষর, যতিচিহ্ন বা সংখ্যা বদলে স্প্যামারের কোনো লাভ হয় না।
core-preset-word-filter = শব্দ ফিল্টার
core-preset-any-list-words-choose = আপনার পছন্দমতো শব্দের তালিকা। চাইলে কিছু চ্যানেল বাদ রাখা যায়।
core-preset-spoilers-slurs-scam-phrase = স্পয়লার, গালিগালাজ বা প্রতারণার কোনো কথা
core-preset-whole-words-default-filtering = এমনিতে আস্ত শব্দই ধরে, তাই “art” ফিল্টার করলে “start” আটকায় না।
core-preset-allowed-these-channels = যেসব চ্যানেলে ছাড় থাকবে
core-preset-filter-ignores-these-channels = এই চ্যানেলগুলোতে ফিল্টার একেবারেই কাজ করবে না।
core-preset-mass-tagging-name = একসাথে অনেককে ট্যাগ করা
core-preset-one-message-names-crowd = যে মেসেজে একজনের বদলে একগাদা মানুষকে ট্যাগ করা হয়।
core-preset-post-tagging-twelve-people = একসাথে বারোজনকে ট্যাগ করা একটি পোস্ট
core-preset-counts-distinct-people-per = প্রতি মেসেজে আলাদা কতজনকে ট্যাগ করা হলো, সেটাই গোনে। একজনকে বিশবার পিং করলেও একজনই ধরা হয়।
core-preset-announcement-channels-where-tagging = ঘোষণার চ্যানেল, যেখানে সবাইকে ট্যাগ করাই আসল কাজ।
core-preset-rate-limit = মেসেজের গতিসীমা
core-preset-too-many-messages-too = যা-ই লেখা থাকুক, এক অ্যাকাউন্ট থেকে খুব অল্প সময়ে অনেক বেশি মেসেজ।
core-preset-twelve-messages-ten-seconds = দশ সেকেন্ডে বারোটি মেসেজ
core-preset-counts-messages-not-content = কী লেখা আছে তা নয়, কয়টি মেসেজ তা-ই গোনে। জমজমাট চ্যানেলে কেউ দ্রুত টাইপ করলেও ধরা পড়তে পারেন, তাই চালু করার আগে প্রিভিউ দেখে নিন।
core-preset-start-from-scratch = একদম নতুন করে শুরু করুন
core-preset-empty-policy-name-add = একটি খালি নিয়ম। নাম দিন, দরকারি শর্ত যোগ করুন, আর চালু করার আগে প্রিভিউ দেখে নিন।
core-preset-whatever-community-actually-needs = এই কমিউনিটির আসলে যা দরকার
core-preset-policy-no-rules-catches = শর্ত ছাড়া কোনো নিয়ম কিছুই ধরে না, প্রিভিউতেও সেটাই দেখবেন।
core-preset-policy-name = নিয়মের নাম
core-preset-what-will-see-list = তালিকায় এই নামটিই দেখবেন।
core-preset-add-many-like-any = যত খুশি যোগ করুন। যেকোনো একটি মিললেই মেসেজ ধরা পড়বে।
core-preset-these-channels-ignored-entirely = এই চ্যানেলগুলো পুরোপুরি বাদ থাকবে।
core-preset-new-policy = নতুন নিয়ম
core-preset-words = শব্দ
core-preset-patterns = প্যাটার্ন
core-preset-rules = শর্ত
core-preset-expressions = প্রতিটি মেসেজ { $count ->
    [one] { $count }টি এক্সপ্রেশনের
   *[other] { $count }টি এক্সপ্রেশনের
} সাথে মিলিয়ে দেখা হয়।
core-preset-hits = { $count ->
    [one] { $count }টি মিল
   *[other] { $count }টি মিল
}
core-preset-then = { $first }, তারপর { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = আরও { $count ->
    [one] { $count } জন সদস্যের
   *[other] { $count } জন সদস্যের
} মতো একই মেসেজ পোস্ট করেছেন: “{ $quoted }”
core-policy-joined-burst = { $count } জনের একটি দলের সাথে প্রায় একই সময়ে যোগ দিয়েছেন
core-policy-barely-posted = প্রায় কিছুই পোস্ট করেননি
core-policy-repeated-one-message-times = একই মেসেজ আরও { $count ->
    [one] একবার
   *[other] { $count } বার
} পাঠিয়েছেন
core-policy-posted-flagged-link = { $count ->
    [one] { $count }টি সন্দেহজনক লিংক
   *[other] { $count }টি সন্দেহজনক লিংক
} পোস্ট করেছেন
core-policy-posted-flagged-link-s = { $count ->
    [one] { $count }টি সন্দেহজনক লিংক
   *[other] { $count }টি সন্দেহজনক লিংক
} পোস্ট করেছেন: { $domains }
core-policy-used-time = { $name } ব্যবহার করেছেন { $count ->
    [one] (একবার)
   *[other] ({ $count } বার)
}
core-policy-matched-rule = এই শর্তের সাথে মিলেছে: { $rule }
core-policy-long-standing-member = পুরোনো সদস্য
core-policy-sent-messages = { $seconds } সেকেন্ডে { $count ->
    [one] { $count }টি মেসেজ
   *[other] { $count }টি মেসেজ
} পাঠিয়েছেন

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = কমিউনিটির মালিক
core-raid-holds-role = রোল আছে
core-raid-posted-same-message-other = আরও { $count ->
    [one] { $count } জন সদস্যের
   *[other] { $count } জন সদস্যের
} মতো একই মেসেজ পোস্ট করেছেন
core-raid-joined-last-24h = গত ২৪ ঘণ্টায় যোগ দিয়েছেন
core-raid-never-posted = কখনও কিছু পোস্ট করেননি
core-raid-only-message = মাত্র { $count ->
    [one] { $count }টি মেসেজ
   *[other] { $count }টি মেসেজ
}
core-raid-repeats-one-message = একই মেসেজ বারবার পাঠান
core-raid-long-standing-active-member = পুরোনো ও সক্রিয় সদস্য
core-raid-varied-conversation-history = নানা বিষয়ে কথা বলেছেন

## Communities: permissions, roles, channels, invites and moderation. Errors start with a small letter in English because the app shows them as they are written; begin them however suits your language.

core-community-svg-supported-community-icons = কমিউনিটির আইকন বা ব্যানারে SVG দেওয়া যায় না
core-community-relay-stopped-answering = রিলে থেকে আর সাড়া আসছে না
core-community-still-connecting-wait-moment = { $network } এখনও সংযুক্ত হচ্ছে। একটু অপেক্ষা করে আবার চেষ্টা করুন।
core-community-none-community-relays-reachable = { $network } দিয়ে এই কমিউনিটির কোনো রিলেতেই যাওয়া যাচ্ছে না।
core-community-no-relay-accepted-event = কোনো রিলে এটি নেয়নি
core-community-no-relay-accepted-the-event-within = { $seconds } সেকেন্ডের মধ্যে কোনো রিলে এটি নেয়নি
core-community-only-community-staff-hold = এই কমিউনিটি চালাতে যে এনক্রিপশন কি লাগে, তা শুধু স্টাফের কাছে থাকে। কোনো অ্যাডমিনকে বলুন আপনাকে আবার স্টাফ করতে।
core-community-already-invite-link-labeled = আপনার একটি আমন্ত্রণ লিংকের নাম আগে থেকেই “{ $label }”। অন্য কোনো নাম দিন।
core-community-needs-permission = এর জন্য “{ $permission }” অনুমতি লাগবে ({ $action })
core-community-category-needs-name = ক্যাটাগরির একটি নাম দিন
core-community-holds-most-categories = একটি কমিউনিটিতে সর্বোচ্চ { $max }টি ক্যাটাগরি রাখা যায়
core-community-no-room-another-category = আর কোনো ক্যাটাগরি যোগ করার জায়গা নেই
core-community-no-room-between-those = ওই ক্যাটাগরিগুলোর মাঝখানে আর জায়গা নেই
core-community-no-room-between-those-channels = ওই চ্যানেলগুলোর মাঝখানে আর জায়গা নেই
core-community-category-sets-own-permissions = এই ক্যাটাগরির নিজের আলাদা অনুমতি আছে, তাই এর ভেতরে চ্যানেল রাখতে “রোল পরিচালনা” অনুমতি লাগবে
core-community-duplicate-private-channel-read = যে প্রাইভেট চ্যানেল আপনি পড়তে পারেন না, সেটি কপি করা যাবে না
core-community-channel-permissions-set-above = এই চ্যানেলের কিছু অনুমতি আপনার চেয়ে উপরের কেউ ঠিক করেছেন, তাই শুধু আপনার উপরের কেউ এটি কপি করতে পারেন
core-community-channel-made-but-not = চ্যানেল তৈরি হয়েছে, তবে সবকিছু কপি হয়নি: { $error }
core-community-no-room-order-these = এগুলো সাজানোর মতো জায়গা নেই
core-community-making-channel-private-needs = চ্যানেল প্রাইভেট করতে হলে কমিউনিটিতে নতুন রোল সিস্টেম চালু থাকতে হবে
core-community-only-edit-private-channel = যে প্রাইভেট চ্যানেল আপনি পড়তে পারেন, শুধু সেটিই এডিট করতে পারবেন
core-community-turn-view-channel-back = এই চ্যানেলটি পাবলিক করার আগে সবার জন্য “চ্যানেল দেখা” আবার চালু করুন
core-community-channel-public-every-member = চ্যানেলটি পাবলিক: সব সদস্যই এটি পড়তে পারেন
core-community-channel-is-public-every-member-already = চ্যানেলটি পাবলিক, সব সদস্যই এটি পড়তে পারেন
core-community-not-authorized-manage-channel = এই চ্যানেলে কে ঢুকতে পারবেন, তা ঠিক করার অনুমতি আপনার নেই
core-community-channel-no-permission-less = এই চ্যানেলে শুধু ঢোকার অনুমতি দেওয়ার মতো কোনো রোল নেই
core-community-channel-public-there-no = চ্যানেলটি পাবলিক, তাই কারও ঢোকা বন্ধ করা যায় না
core-community-owner-supreme-cannot-removed = কমিউনিটির মালিককে সরানো যায় না
core-community-channel-access-role-not = এই চ্যানেলে ঢোকার রোল এখনও তৈরি হয়নি। একটু পরে আবার চেষ্টা করুন।
core-community-we-hold-no-key = এই ডিভাইসে এই চ্যানেলের এনক্রিপশন কি নেই, তাই সেটি বদলানো যাচ্ছে না
core-community-roster-read-whole-no = সদস্যদের রোলের তালিকা পুরোটা পড়া যায়নি, তাই কোনো চ্যানেলের এনক্রিপশন কি বদলানো হয়নি
core-community-the-roster-couldn-t-be-read = সদস্যদের রোলের তালিকা পুরোটা পড়া যায়নি, তাই কোনো চ্যানেলের এনক্রিপশন কি বদলানো হয়নি। Vector নিজে থেকেই আবার চেষ্টা করবে।
core-community-too-many-invite-links = আমন্ত্রণ লিংক এত বেশি যে সিঙ্ক করা যাচ্ছে না। আগে কিছু লিংক বাতিল করুন, অথবা মেয়াদ শেষ হতে দিন।
core-community-private-channel-key-not = এই প্রাইভেট চ্যানেলের এনক্রিপশন কি এখনও এসে পৌঁছায়নি
core-community-copy-invite-list-read = আপনার আমন্ত্রণ তালিকার একটি কপি পড়া যায়নি, তাই সেটি বদলানো হয়নি: { $error }
core-community-channel-pins-sealed-under = এই চ্যানেলের পিনগুলো খোলার এনক্রিপশন কি আপনার কাছে নেই। এখন পিন করলে সেগুলো মুছে যাবে।
core-community-channel-already-holds-pins = এই চ্যানেলে আগে থেকেই { $max }টি পিন আছে। আগে একটি সরান।
core-dm-already-holds-pins = এই চ্যাটে আগে থেকেই { $max }টি পিন আছে। আগে একটি সরান।
core-community-message-not-found-device = মেসেজটি এই ডিভাইসে পাওয়া যায়নি
core-community-message-wrap-no-longer = এই কমিউনিটির রিলেগুলোতে মেসেজটি আর নেই
core-community-message-from-key-epoch = মেসেজটি পুরোনো একটি এনক্রিপশন কি দিয়ে লেখা, যা এই ডিভাইসে আর নেই
core-community-message-seal-form-cannot = এই ধরনের মেসেজ পিন করা যায় না
core-community-message-proof-did-not = মেসেজটি আসল কি না যাচাই করা যায়নি
core-community-message-from-root-epoch = মেসেজটি কমিউনিটির পুরোনো এনক্রিপশন কি দিয়ে লেখা, যা এই ডিভাইসে আর নেই
core-community-no-invite-list-found = বাতিল করার মতো কোনো আমন্ত্রণ তালিকা পাওয়া যায়নি
core-community-control-plane-read-whole = কমিউনিটির তথ্য পুরোটা পড়া যায়নি
core-community-invite-expired = এই আমন্ত্রণের মেয়াদ শেষ
core-community-invite-link-been-revoked = এই আমন্ত্রণ লিংক বাতিল করা হয়েছে
core-community-invite-bundle-not-found = রিলেগুলোতে আমন্ত্রণটি পাওয়া যায়নি
core-community-timed-out-here-until = { $time } পর্যন্ত আপনি এখানে টাইমআউটে আছেন
core-community-not-authorized-kick-member = এই সদস্যকে বের করে দেওয়ার অনুমতি আপনার নেই
core-community-only-time-out-members = “সদস্যদের টাইমআউট দেওয়া” অনুমতি থাকলে শুধু আপনার নিচের সদস্যদেরই টাইমআউট দিতে পারবেন
core-community-nickname-hold-line-breaks = ডাকনামে নতুন লাইন বা বিশেষ কন্ট্রোল ক্যারেক্টার রাখা যায় না
core-community-nickname-most-characters = ডাকনাম সর্বোচ্চ { $max } অক্ষরের হতে পারে
core-community-change-nickname-here = এখানে আপনি নিজের ডাকনাম বদলাতে পারবেন না
core-community-only-change-nicknames-members = “ডাকনাম পরিচালনা” অনুমতি থাকলে শুধু আপনার নিচের সদস্যদেরই ডাকনাম বদলাতে পারবেন
core-community-do-not-outrank-member = এই সদস্যের রোল আপনার নিচে নয়
core-community-rescuing-stranded-members-requires = আটকে পড়া সদস্যদের ফিরিয়ে আনতে পারেন শুধু মালিক, অথবা যাঁর “সদস্যদের ব্যান করা” অনুমতি আছে
core-community-rescue-requires-split-community = এই কমিউনিটির স্টাফের এনক্রিপশন কি এই ডিভাইসে নেই, তাই আটকে পড়া সদস্যদের ফিরিয়ে আনা যাচ্ছে না
core-community-dissolved-accepts-no-new = এই কমিউনিটি বন্ধ করে দেওয়া হয়েছে, এখানে আর মডারেশন করা যাবে না
core-community-hide-message-channel = এই চ্যানেলে আপনি ওই মেসেজটি লুকাতে পারবেন না
core-community-hide-system-channel = এই চ্যানেলে আপনি সিস্টেম মেসেজ লুকাতে পারবেন না
core-community-only-owner-dissolve-community = শুধু মালিকই কমিউনিটি বন্ধ করে দিতে পারেন
core-community-been-dissolved-cannot-founded = এই কমিউনিটি বন্ধ করে দেওয়া হয়েছে, এর এনক্রিপশন কি আর বদলানো যাবে না
core-community-founding-requires-ban-permission = কমিউনিটির এনক্রিপশন কি বদলাতে “সদস্যদের ব্যান করা” অনুমতি লাগে, আর যাঁদের সরানো হচ্ছে তাঁদের সবার উপরে আপনার রোল থাকতে হবে
core-community-control-plane-too-deep = কমিউনিটির তথ্য এত বেশি যে এখন পুরোটা পড়া যাচ্ছে না। কোনো সদস্য যেন বাদ না পড়েন, তাই এনক্রিপশন কি বদলানো থামানো হয়েছে।
core-community-do-member = এই সদস্যের ক্ষেত্রে আপনি এটি করতে পারবেন না
core-community-move-them-voice-channel = তাঁকে একটি ভয়েস চ্যানেলে নিন
core-community-banned-from-community = আপনাকে এই কমিউনিটি থেকে ব্যান করা হয়েছে
core-community-fragment-would-not-open = তালিকার একটি অংশ খোলা যায়নি, আর সেটিই সবচেয়ে নতুন হতে পারে। তাই কিছু বদলানো হয়নি।
core-community-no-relay-we-write = আপনার রিলেগুলোর কোনোটি থেকেই সাড়া আসেনি
core-community-hold-fragments-refusing-rewrite = তালিকার { $total }টি অংশের মধ্যে { $count }টি পড়া গেছে। পুরোটা না পড়ে বদলানো হবে না।
core-community-tombstone-published-but-relays = বন্ধ করার ঘোষণা পাঠানো হয়েছে, কিন্তু রিলেগুলোতে সেটি পাওয়া যাচ্ছে না
core-community-admin-rights-synced-device = আপনার অ্যাডমিন অনুমতি এই ডিভাইসে এখনও সিঙ্ক হয়নি। কমিউনিটি আবার খুলে চেষ্টা করুন।
core-community-founded-mid-action-epoch = কাজ চলার মাঝখানে কমিউনিটির এনক্রিপশন কি বদলে গেছে ({ $old } → { $new })। আবার চেষ্টা করুন।
core-community-hold-community-staff-write = স্টাফের এনক্রিপশন কি আপনার কাছে নেই, তাই এখনই কাউকে স্টাফ করতে পারবেন না
core-community-held-staff-write-key = এই ডিভাইসে থাকা স্টাফের এনক্রিপশন কি নষ্ট হয়ে গেছে। কাউকে স্টাফ করার আগে আবার সিঙ্ক করুন।
core-community-only-community-owner-grant = শুধু কমিউনিটির মালিকই @admin দিতে পারেন
core-community-only-community-owner-revoke = শুধু কমিউনিটির মালিকই @admin ফিরিয়ে নিতে পারেন
core-community-managing-roles-needs-manage = রোল নিয়ে কাজ করতে “রোল পরিচালনা” অনুমতি লাগবে
core-community-role-current-state-could = এই রোলের এখনকার তথ্য পাওয়া যায়নি। একটু পরে আবার চেষ্টা করুন।
core-community-holds-most-roles = একটি কমিউনিটিতে সর্বোচ্চ { $max }টি রোল রাখা যায়
core-community-there-no-room-beneath = আপনার রোলের নিচে নতুন রোল রাখার জায়গা নেই। আগে রোলগুলো নতুন করে সাজান।
core-community-give-role-permissions-hold = যে অনুমতি আপনার নিজের নেই, তা কোনো রোলকে দিতে পারবেন না
core-community-only-edit-roles-beneath = শুধু আপনার নিচের রোলগুলোই এডিট করতে পারবেন
core-community-role-channel-changed-once = রোল তৈরি হয়ে গেলে তার চ্যানেল আর বদলানো যায় না
core-community-move-permissions-hold = “{ $role }” সরাতে পারবেন না: এতে এমন অনুমতি আছে যা আপনার নেই
core-community-still-uses-legacy-roster = এই কমিউনিটিতে এখনও পুরোনো রোল সিস্টেম চলছে
core-community-roles-read-try-again = কমিউনিটির রোলগুলো পড়া যায়নি। আবার চেষ্টা করুন।
core-community-no-room-left-bottom = একদম নিচে আর জায়গা নেই। আগে রোলগুলো নতুন করে সাজান।
core-community-only-move-roles-beneath = শুধু আপনার নিচের রোলগুলো সরাতে পারবেন, আর রাখতেও হবে আপনার রোলের নিচে
core-community-no-room-between-those-roles-move = ওই রোলগুলোর মাঝখানে জায়গা নেই। আগে পাশের একটি সরান।
core-community-moving-there-would-take = “{ $role }” ওখানে নিলে কিছু সদস্য এটি হারাবেন, আর আপনি তাঁদের এটি ফিরিয়ে দিতে পারবেন না
core-community-only-delete-roles-beneath = শুধু আপনার নিচের রোলগুলোই মুছতে পারবেন
core-community-give-everyone-permissions-hold = যে অনুমতি আপনার নিজের নেই, তা সবাইকে দিতে পারবেন না
core-community-only-channel-permissions-set = আলাদা চ্যানেলে শুধু চ্যানেলের অনুমতিগুলোই ঠিক করা যায়
core-community-no-such-channel-category = এমন কোনো চ্যানেল বা ক্যাটাগরি নেই
core-community-owner-holds-every-permission = মালিকের সব জায়গায় সব অনুমতি থাকে
core-community-only-set-permissions-hold = আপনার নিজের যে অনুমতি আছে শুধু সেটিই দিতে পারবেন, আর শুধু আপনার নিচের রোল ও সদস্যদের
core-community-syncing-swaps-permissions-set = সিঙ্ক করলে এমন অনুমতি বদলে যাবে যা আপনি ঠিক করতে পারেন না। যিনি পারেন, তাঁকে বলুন।
core-community-change-who-see-private = এই প্রাইভেট চ্যানেল কে দেখতে পাবেন, তা আপনি বদলাতে পারবেন না: আপনার নিজেরই এটি দেখার অনুমতি নেই।
core-community-device-hold-channel-key = এই ডিভাইসে ওই চ্যানেলের এনক্রিপশন কি নেই
core-community-active-signer-account = যে সাইনার এখন চালু আছে, সেটি এই অ্যাকাউন্টের নয়
core-community-roster-read-whole-no-key-delivered = সদস্যদের রোলের তালিকা পুরোটা পড়া যায়নি, তাই কাউকে এনক্রিপশন কি পাঠানো হয়নি
core-community-only-owner-moves-community = শুধু মালিকই কমিউনিটিতে নতুন রোল সিস্টেম চালু করতে পারেন
core-community-already-uses-new-roles = এই কমিউনিটিতে নতুন রোল সিস্টেম আগে থেকেই চালু আছে
core-community-moves-new-roles-most = নতুন রোল সিস্টেম চালু করতে কমিউনিটিতে সর্বোচ্চ { $max }টি চ্যানেল থাকতে পারে
core-community-too-many-roles-carry = রোল এত বেশি যে সব একসাথে নতুন সিস্টেমে নেওয়া যাচ্ছে না
core-community-the-control-plane-couldn-t-be = কমিউনিটির তথ্য পুরোটা পড়া যায়নি, তাই কিছুই বদলানো হয়নি
core-community-member-holds-permissions-their = এই সদস্যের এমন অনুমতি আছে যা আপনার নেই, তাই তাঁর নেওয়া সিদ্ধান্তগুলো আপনি রাখতে পারবেন না। যাঁর ওই অনুমতি আছে, তাঁকে বলুন।
core-community-member-decided-more-than = এই সদস্যের নেওয়া সিদ্ধান্ত এত বেশি যে একসাথে রাখা যাচ্ছে না, তাই কিছুই বদলানো হয়নি
core-community-member-earlier-record-being = এই সদস্যের আগের তথ্য এখন পাওয়া যাচ্ছে না, তাই কিছুই বদলানো হয়নি। একটু পরে আবার চেষ্টা করুন।
core-community-only-owner-sets-owner = মালিকের রোল শুধু মালিকই ঠিক করতে পারেন
core-community-owner-holds-roles-only = মালিক শুধু নতুন রোল সিস্টেমেই রোল নিতে পারেন
core-community-only-change-roles-members = শুধু আপনার নিচের সদস্যদেরই রোল বদলাতে পারবেন
core-community-grant-beneath-own-role = “{ $role }” দিতে পারবেন না: এটি আপনার নিজের রোলের নিচে নয়
core-community-remove-beneath-own-role = “{ $role }” সরাতে পারবেন না: এটি আপনার নিজের রোলের নিচে নয়
core-community-member-holds-most-roles = একজন সদস্যের সর্বোচ্চ { $max }টি রোল থাকতে পারে
core-community-give-opens-access-someone = এটি দিতে পারবেন না: { $what }। এতে এমন চ্যানেল খুলে যাবে যেখানে আপনার নিজেরই ঢোকার অনুমতি নেই ({ $channels })। যাঁর অনুমতি আছে তাঁকে দিতে বলুন, অথবা আগে নিজে অনুমতি নিন।
core-community-member-current-grant-could = এই সদস্যের এখনকার রোল জানা যায়নি। একটু পরে আবার চেষ্টা করুন।
core-community-editing-banlist-needs-ban = ব্যান তালিকা বদলাতে “সদস্যদের ব্যান করা” অনুমতি লাগবে
core-community-you-do-not-outrank-a-member = যাঁদের ব্যান করতে চাইছেন, তাঁদের একজনের রোল আপনার নিচে নয়
core-community-private-channel-details-sealed = এই প্রাইভেট চ্যানেলের তথ্য খোলার এনক্রিপশন কি এই ডিভাইসে নেই
core-community-history-read-full-try = এই কমিউনিটির ইতিহাস পুরোটা পড়া যায়নি। একটু পরে আবার চেষ্টা করুন।

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } কোনো রিলের ঠিকানা নয়
core-move-community-needs-least-one = কমিউনিটির অন্তত একটি রিলে লাগবে
core-move-community-lists-most-relays = একটি কমিউনিটিতে সর্বোচ্চ { $max }টি রিলে রাখা যায়
core-move-answer = { $relay } সাড়া দেয়নি
core-move-account-changed-during-move = সরানোর সময় অ্যাকাউন্ট বদলে গেছে
core-move-accept-which-concord-community = Concord কমিউনিটির যা লাগে, { $relay } তার সব নেয় না ({ $what }), তাই কিছুই বদলানো হয়নি। রিলের উত্তর: { $error }
core-move-rate-limiting-check-relay = যাচাইয়ের সময় রিলেটি গতি কমিয়ে দিচ্ছিল। যে রিলে চাপ বাড়লে মেসেজ হারিয়ে ফেলে, ব্যস্ত সময়ে সেখানে এই কমিউনিটির পোস্ট হারিয়ে যাবে।
core-move-said-saved-test-but = { $relay } জানিয়েছে পরীক্ষামূলক তথ্যটি সেভ হয়েছে ({ $what }), কিন্তু চাইলে আর ফেরত দিচ্ছে না, তাই কিছুই বদলানো হয়নি।{ $load }
core-move-only-reached-over-device = { $relay } রিলেতে শুধু { $kind } দিয়ে যাওয়া যায়, আর এই ডিভাইসে এখন { $kind } চালু নেই। তাই যাচাই করা যায়নি, কিছুই বদলানো হয়নি।
core-move-checking = { $relay } যাচাই করা হচ্ছে
core-move-checking-relays = { $count ->
    [one] { $count }টি রিলে
   *[other] { $count }টি রিলে
} যাচাই করা হচ্ছে
core-move-copying-message-history-far = মেসেজের ইতিহাস কপি হচ্ছে (এ পর্যন্ত { $count }টি)
core-move-refused-some-message-history = { $relay } কিছু পুরোনো মেসেজ নেয়নি ({ $error })
core-move-catching-up-anything-posted = এর মধ্যে নতুন যা পোস্ট হয়েছে, সেগুলো আনা হচ্ছে
core-move-channel-histories-read-whole = পুরোনো রিলে থেকে { $count ->
    [one] { $count }টি চ্যানেলের ইতিহাস
   *[other] { $count }টি চ্যানেলের ইতিহাস
} পুরোটা পড়া যায়নি, তাই নতুন রিলেতে কিছু পুরোনো পোস্ট না-ও থাকতে পারে
core-move-reading-community-from-relays = রিলে থেকে কমিউনিটির তথ্য পড়া হচ্ছে
core-move-none-relays-could-read = এর কোনো রিলে থেকেই কিছু পড়া যায়নি
core-move-read-end = { $relay } থেকে শেষ পর্যন্ত পড়া যায়নি
core-move-read-whole = পুরোটা পড়া যায়নি
core-move-community-rules-read-full = এই কমিউনিটির নিয়মগুলো পুরোটা পড়া যায়নি ({ $error }), তাই কিছুই বদলানো হয়নি।
core-move-parts-community-history-read = পুরোনো রিলে থেকে কমিউনিটির ইতিহাসের { $count ->
    [one] { $count }টি অংশ
   *[other] { $count }টি অংশ
} পুরোটা পড়া যায়নি
core-move-copying-community-structure = কমিউনিটির চ্যানেল ও রোল কপি হচ্ছে
core-move-accept-all-community-events = { $relay } কমিউনিটির সব তথ্য নেয়নি, তাই কিছুই বদলানো হয়নি। রিলের উত্তর: { $error }
core-move-confirming-holds = { $relay } রিলেতে সব পৌঁছেছে কি না দেখা হচ্ছে
core-move-accepted-community-events-but = { $relay } কমিউনিটির তথ্য নিয়েছে, কিন্তু চাইলে সবটা ফেরত দিচ্ছে না, তাই কিছুই বদলানো হয়নি।
core-move-announcing-move = নতুন রিলের কথা সবাইকে জানানো হচ্ছে
core-move-community-no-longer-held = এই কমিউনিটি আর আপনার ডিভাইসে নেই
core-move-community-relays-changed-while = সরানোর মাঝখানে কমিউনিটির রিলে বদলে গেছে, তাই কাউকে কিছু জানানো হয়নি। আবার চেষ্টা করুন।
core-move-none-current-relays-took = এখনকার কোনো রিলেই ঘোষণাটি নেয়নি। সদস্যরা সরানোর খবর পেতেন না, তাই কিছুই বদলানো হয়নি ({ $error })
core-move-take-announcement = { $relay } ঘোষণাটি নেয়নি ({ $error })
core-move-updating-community-list = আপনার কমিউনিটির তালিকা আপডেট হচ্ছে

## Posting in a community channel.

core-channel-join-calls-channel = আপনি এই চ্যানেলের কলে যোগ দিতে পারবেন না
core-channel-only-channel-writers-post = এই চ্যানেলে শুধু যাঁদের লেখার অনুমতি আছে, তাঁরাই পোস্ট করতে পারেন

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = সেভ হওয়ার আগেই অ্যাকাউন্ট বদলে গেছে, আগের অ্যাকাউন্টটি এখন লক করা
core-crypto-decryption-failed-wrong-key = খোলা যায়নি (এনক্রিপশন কি ভুল, অথবা ডেটা নষ্ট হয়ে গেছে)
core-crypto-account-key-derivation-from = এই অ্যাকাউন্ট নতুন সংস্করণের Vector দিয়ে লক করা হয়েছে। খুলতে Vector আপডেট করুন।
core-crypto-account-key-derivation-record = এই অ্যাকাউন্ট খোলার জন্য দরকারি তথ্য নষ্ট হয়ে গেছে
core-crypto-account-encryption-changed-while = আনলক করার সময় এই অ্যাকাউন্টের এনক্রিপশন বদলে গেছে। পিন আবার দিন।
core-crypto-incorrect-password = পাসওয়ার্ড ভুল হয়েছে
core-crypto-encryption-failed = এনক্রিপ্ট করা যায়নি: { $error }
core-crypto-file-too-large-encrypt = ফাইলটি এত বড় (৬৪ GiB-এর বেশি) যে একসাথে এনক্রিপ্ট করে পাঠানো যাবে না
core-crypto-refusing-download-name-outside = ফাইলের নামটি ডাউনলোড ফোল্ডারের বাইরে নিয়ে যাচ্ছে, তাই ডাউনলোড আটকানো হয়েছে
core-crypto-file-changed-while-being = পাঠানোর সময় ফাইলটি বদলে গেছে। পাঠাতে চাইলে আবার অ্যাটাচ করুন।

## Deleting messages.

core-delete-account-changed-before-deletion = মুছে ফেলার কাজ শেষ হওয়ার আগেই অ্যাকাউন্ট বদলে গেছে

## Emoji packs.

core-emoji-pack-not-found-any = কোনো রিলেতেই প্যাকটি পাওয়া যায়নি
core-emoji-equip-most-packs-remove = সর্বোচ্চ { $max }টি প্যাক ব্যবহার করা যায়। নতুন একটি যোগ করতে আগে একটি সরান।
core-emoji-pack-hold-most-emojis = একটি প্যাকে সর্বোচ্চ { $max }টি ইমোজি রাখা যায়।
core-emoji-cannot-delete-pack-own = অন্যের প্যাক মোছা যায় না
core-emoji-account-swapped-during-reorder = সাজানোর সময় অ্যাকাউন্ট বদলে গেছে, তাই কিছু সেভ হয়নি

## Sending messages and files.

core-send-too-large-send-once = মেসেজটি পাঠানোর জন্য খুব বড়: এনক্রিপ্ট করার পর { $size }, অথচ রিলে সর্বোচ্চ ৬৪ KB নেয়
core-send-read-file = ফাইলটি পড়া যায়নি: { $error }
core-send-upload-failed = আপলোড করা যায়নি:
core-send-upload-failed-error = আপলোড করা যায়নি: { $error }
core-send-no-relay-accepted-message = কোনো রিলে মেসেজটি নেয়নি।
core-send-failed-send-dm-after = { $max } বার চেষ্টা করেও ডিএম পাঠানো যায়নি (কোনো রিলে মেসেজটি নেয়নি)
core-send-invalid-npub = npub ঠিক নেই: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = { $port } পোর্টে যা চলছে, সেটি I2P SAM ব্রিজ নয়।
core-i2p-sam-port = SAM { $version }, পোর্ট { $port }
core-i2p-not-answering = সাড়া দিচ্ছে না
core-i2p-building = তৈরি হচ্ছে… { $seconds } সে.
core-i2p-off-i2p-only = বন্ধ (শুধু I2P)
core-i2p-no-outproxy-answering = কোনো আউটপ্রক্সি সাড়া দিচ্ছে না
core-i2p-through = { $name } দিয়ে
core-i2p-not-used-yet = এখনও ব্যবহার হয়নি
core-i2p-reach-i2p-router-127 = 127.0.0.1:{ $port } ঠিকানায় আপনার I2P রাউটার পাওয়া যাচ্ছে না।
core-i2p-router-open-session = আপনার রাউটার সেশন চালু করতে পারেনি: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P সেশন কেটে গেছে। আবার সংযুক্ত হচ্ছে।
core-i2p-refused-port = { $port } পোর্টে সংযোগ করতে দেয়নি ({ $code })
core-i2p-busy = ব্যস্ত ({ $code })
core-i2p-router-closed-session = রাউটার সেশনটি বন্ধ করে দিয়েছে
core-i2p-router-closed-connection = রাউটার সংযোগ কেটে দিয়েছে
core-i2p-no-router-answered-port = { $port } পোর্টে কোনো রাউটার থেকে সাড়া আসেনি
core-i2p-found-router-sam = একটি রাউটার পাওয়া গেছে। SAM { $version }।
core-i2p-no-router-answered-on-this-port = এই পোর্টে কোনো রাউটার থেকে সাড়া আসেনি।
core-i2p-port-sam-bridge = এই পোর্টটি SAM ব্রিজ নয়।
core-i2p-router-asks-sam-username = আপনার রাউটার SAM ইউজারনেম ও পাসওয়ার্ড চাইছে।
core-i2p-router-turned-down-sam = আপনার রাউটার SAM ইউজারনেম বা পাসওয়ার্ড মেনে নেয়নি।
core-i2p-router-sam-too-old = আপনার রাউটারের SAM খুব পুরোনো। Vector-এর জন্য ৩.২ বা তার পরের সংস্করণ লাগবে।
core-i2p-router-speaks-sam-vector = আপনার রাউটারে SAM { $version } চলছে। Vector-এর জন্য ৩.২ বা তার পরের সংস্করণ লাগবে।
core-i2p-looking = খোঁজা হচ্ছে…
core-i2p-tunnels = টানেল
core-i2p-ready = তৈরি
core-i2p-waiting = অপেক্ষা চলছে…

## Preparing an image to send.

core-image-svg-images-supported-use = SVG ছবি দেওয়া যায় না। PNG, JPEG, GIF বা WebP দিন।
core-image-not-image-vector-read = Vector এই ছবি খুলতে পারে না (PNG, JPEG, GIF বা WebP দিন)
core-image-read-strip-metadata = এই { $format } ফাইল পড়া যায়নি, তাই এর লুকানো তথ্য (মেটাডেটা) মোছা যায়নি
core-image-x-too-many-pixels = ছবিটি { $width }x{ $height }, এত বড় ছবি প্রসেস করা যাবে না
core-image-brought-under-kb = ছবিটি { $size } KB-এর নিচে নামানো যাচ্ছে না
core-image-gif-declares-x-canvas = এই GIF-এর মাপ { $width }x{ $height }, সর্বোচ্চ ৪০৯৬x৪০৯৬ হতে পারে

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = শুধু I2P চালু আছে, তাই তাঁর ইনবক্স রিলেগুলো বন্ধ।
core-inbox-their-inbox-relays-only = তাঁর ইনবক্স রিলেগুলোতে শুধু { $network } দিয়ে যাওয়া যায়।
core-inbox-none-their-inbox-relays = এই নেটওয়ার্ক থেকে তাঁর কোনো ইনবক্স রিলেতেই যাওয়া যাচ্ছে না।
core-inbox-i2p-only-vector-find = শুধু I2P চালু আছে, তাই Vector তাঁর ইনবক্স রিলে খুঁজে পাচ্ছে না।
core-inbox-vector-find-their-inbox = এই নেটওয়ার্কে Vector তাঁর ইনবক্স রিলে খুঁজে পাচ্ছে না।

## Communities, files and messages.

core-app-dms-no-per-message = ডিএমে প্রতিটি মেসেজের জন্য আলাদা মেয়াদ দেওয়া যায় না
core-app-only-own-author-withdraw = রিঅ্যাকশন শুধু যিনি দিয়েছেন তিনিই সরাতে পারেন
core-app-empty-image-file = ছবির ফাইলটি খালি
core-app-no-blossom-servers-configured = কোনো Blossom সার্ভার সেট করা নেই
core-app-not-vector-invite-link = এটি Vector-এর আমন্ত্রণ লিংক নয়
core-app-community-been-dissolved-invite = এই কমিউনিটি বন্ধ করে দেওয়া হয়েছে, তাই আমন্ত্রণটি সরানো হয়েছে
core-app-npub-hex-pubkey = { $bot } কোনো npub বা hex পাবলিক কি নয়
core-app-empty-file = ফাইলটি খালি
core-app-community-been-dissolved = এই কমিউনিটি বন্ধ করে দেওয়া হয়েছে
core-app-reacted-message-not-found = যে মেসেজে রিঅ্যাকশন দেওয়া হয়েছিল, সেটি পাওয়া যায়নি
core-app-message-not-found-already = মেসেজটি পাওয়া যায়নি (হয়তো আগেই মোছা হয়েছে)
core-app-no-such-channel-community = এই কমিউনিটিতে এমন কোনো চ্যানেল নেই
core-app-private-channel-no-key = এই প্রাইভেট চ্যানেলের এনক্রিপশন কি এখনও এসে পৌঁছায়নি
core-app-moderation-tools-require-concord = মডারেশন টুল শুধু Concord v2 কমিউনিটিতে চলে
core-app-policies-require-concord-v2 = নিয়ম শুধু Concord v2 কমিউনিটিতে চলে
core-app-policy-exceeds-maximum-document = নিয়মটি খুব বড় হয়ে গেছে
core-app-none-relays-answered = আপনার কোনো রিলে থেকেই সাড়া আসেনি
core-app-founding-requires-concord-v2 = এনক্রিপশন কি এভাবে শুধু Concord v2 কমিউনিটিতেই বদলানো যায়
core-app-kicking-requires-concord-v2 = সদস্যকে বের করে দেওয়া শুধু Concord v2 কমিউনিটিতেই যায়
core-app-pins-only-available-concord = পিন শুধু Concord v2 কমিউনিটিতে আছে
core-app-message-not-pinned = ওই মেসেজটি পিন করা নেই
core-app-pin-carries-no-attachment = এই পিন করা মেসেজে কোনো ফাইল নেই
core-app-roles-need-concord-v2 = রোল শুধু Concord v2 কমিউনিটিতে আছে
core-app-new-roles-channel-access = নতুন রোল সিস্টেমে কে চ্যানেলে ঢুকতে পারবেন, তা চ্যানেল থেকেই ঠিক করতে হয়
core-app-needs-concord-v2-community = এটি শুধু Concord v2 কমিউনিটিতে চলে
core-app-rescuing-requires-concord-v2 = আটকে পড়া সদস্যদের ফিরিয়ে আনা শুধু Concord v2 কমিউনিটিতেই যায়
core-app-community-image-url-refused = কমিউনিটির ছবির URL ব্যবহার করা যায়নি: { $error }
core-app-community-image-too-large = কমিউনিটির ছবি খুব বড়
core-app-community-image-failed-integrity = কমিউনিটির ছবিটি মাঝপথে বদলে গেছে বা নষ্ট হয়েছে
core-app-relay-address = { $relay } কোনো রিলের ঠিকানা নয়
core-app-voice-relay-https-address = { $relay }: ভয়েস রিলের ঠিকানা https:// দিয়ে শুরু হতে হবে
core-app-most-voice-relays = সর্বোচ্চ { $max }টি ভয়েস রিলে দেওয়া যায়
core-app-join-leave-messages-go = যোগ দেওয়া ও ছেড়ে যাওয়ার মেসেজের জন্য একটি চ্যাট চ্যানেল বেছে নিন
core-app-new-members-start-public = নতুন সদস্যদের শুরুর জন্য একটি পাবলিক টেক্সট বা ফোরাম চ্যানেল বেছে নিন
core-app-send-uncompressed-share = { $error }। যেমন আছে তেমনই পাঠাতে কমপ্রেস না করে পাঠান।
core-app-invalid-nsec = nsec ঠিক নেই: { $error }

## Files kept on this device.

core-media-file-changed-while-being = Vector-এ আনার সময় ফাইলটি বদলে গেছে
core-media-keep-file = ফাইলটি Vector-এ রাখা যায়নি: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = শুধু HTTP(S) লিংক দেওয়া যায়
core-net-private-internal-ip-addresses = প্রাইভেট বা ভেতরের নেটওয়ার্কের IP ঠিকানা দেওয়া যায় না
core-net-local-hostnames-not-allowed = লোকাল নেটওয়ার্কের নাম দেওয়া যায় না
core-net-vector-open-local-proxy = Vector নিজের লোকাল প্রক্সি চালু করতে পারেনি।
core-net-network-changed = নেটওয়ার্ক বদলে গেছে।

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = এটি কোনো পোস্ট, আর্টিকেল বা ভিডিওর লিংক নয়
core-embed-not-found-any-relay = কোনো রিলেতেই পাওয়া যায়নি
core-embed-repost-say-what-reposted = কোন পোস্ট রিপোস্ট করা হয়েছে, তা এতে নেই
core-embed-reposted-post-wasn-found = মূল পোস্টটি পাওয়া যায়নি
core-embed-unsupported-nostr-event-kind = Vector এই ধরনের Nostr ইভেন্ট দেখাতে পারে না (kind { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = একটি মেসেজ পাঠিয়েছেন
core-notify-sent-you-a-message = আপনাকে একটি মেসেজ পাঠিয়েছেন
core-notify-new-message = নতুন মেসেজ
core-notify-received-message = আপনার একটি মেসেজ এসেছে

## Pinned chats.

core-pins-pin-up-chats-unpin = সর্বোচ্চ { $max }টি চ্যাট পিন করা যায়। আগে একটির পিন সরান।
core-pins-chat-not-pinned = ওই চ্যাট পিন করা নেই

## Your profile.

core-profile-relays-one-vector-read = রিলেতে আপনার যে প্রোফাইল আছে, Vector সেটি পড়তে পারে না, তাই কিছু বদলানো হয়নি
core-profile-find-profile-relays = আপনার রিলেগুলোতে আপনার প্রোফাইল পাওয়া যায়নি
core-profile-read-profile-from-relays = আপনার রিলেগুলো থেকে আপনার প্রোফাইল পড়া যায়নি

## The community rail and its folders.

core-rail-arranged-newer-version-vector = কমিউনিটি বারটি নতুন সংস্করণের Vector-এ সাজানো হয়েছে
core-rail-holds-most-folders = কমিউনিটি বারে সর্বোচ্চ { $max }টি ফোল্ডার রাখা যায়
core-rail-no-such-folder = এমন কোনো ফোল্ডার নেই
core-rail-no-such-row = এমন কোনো সারি নেই
core-rail-no-such-community = এমন কোনো কমিউনিটি নেই

## Downloading files.

core-download-file-exceeds-maximum-download = ফাইলটি এত বড় যে ডাউনলোড করা যাবে না
core-download-cancelled = ডাউনলোড বাতিল করা হয়েছে
core-download-failed-prepare-download = ডাউনলোড শুরু করা যায়নি
core-download-failed-save-download = ডাউনলোড করা ফাইল সেভ করা যায়নি

## Disappearing messages.

core-expiry-message-already-expired = ওই মেসেজের মেয়াদ আগেই শেষ হয়ে গেছে

## Remote signers.

core-signer-network-changed-try-again = নেটওয়ার্ক বদলে গেছে। আবার চেষ্টা করুন।
core-signer-connected-yet = আপনার সাইনার এখনও সংযুক্ত হয়নি।
core-signer-invalid-bunker-url = বাঙ্কার URL ঠিক নেই: { $error }

## Start menu pins.

core-start-pinned = এটি পিন করা যায় না
core-start-pins-were-arranged-newer = আপনার পিনগুলো নতুন সংস্করণের Vector-এ সাজানো হয়েছে। বদলাতে চাইলে আপডেট করুন।
core-start-holds-up-pins = প্রধান মেনুতে সর্বোচ্চ { $max }টি পিন রাখা যায়

## Settings synced between your devices.

core-sync-archive-full-chats = আর্কাইভ ভরে গেছে ({ $max }টি চ্যাট)
core-sync-still-syncing-settings-try = আপনার সেটিংস এখনও সিঙ্ক হচ্ছে, একটু পরে আবার চেষ্টা করুন
core-sync-list-full-would-no = এই তালিকা ভরে গেছে, আর কিছু যোগ করা যাবে না

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = Tor এক্সিট সময়মতো এই সার্ভারে পৌঁছাতে পারেনি।
core-tor-timed-out-building-path = Tor সময়মতো পথ তৈরি করতে পারেনি। আবার চেষ্টা করুন।
core-tor-server-refused-connection-from = এই সার্ভার Tor থেকে আসা সংযোগ নেয় না।
core-tor-no-tor-exit-allows = কোনো Tor এক্সিট দিয়েই এই পোর্টে যাওয়া যায় না।
core-tor-exit-find-server = Tor এক্সিট এই সার্ভার খুঁজে পায়নি।
core-tor-exit-reach-server = Tor এক্সিট এই সার্ভারে পৌঁছাতে পারেনি।
core-tor-server-closed-connection = এই সার্ভার সংযোগ কেটে দিয়েছে।
core-tor-relays-busy-try-again = Tor রিলেগুলো ব্যস্ত। আবার চেষ্টা করুন।
core-tor-onion-service-found = এই onion সার্ভিসটি খুঁজে পাওয়া যাচ্ছে না।
core-tor-onion-service-online-right = এই onion সার্ভিসটি এখন অনলাইনে নেই।
core-tor-reach-onion-service = এই onion সার্ভিসে পৌঁছানো যায়নি।
core-tor-onion-service-answered-incorrectly = এই onion সার্ভিস থেকে ভুল উত্তর এসেছে।
core-tor-onion-service-needs-key = এই onion সার্ভিসে ঢুকতে একটি প্রাইভেট কি লাগে, যা Vector-এর কাছে নেই।
core-tor-onion-address-valid = Onion ঠিকানাটি ঠিক নেই।
core-tor-reach-server = Tor এই সার্ভারে পৌঁছাতে পারেনি।
core-tor-needs-data-directories = ডেটা রাখার ফোল্ডার না থাকলে Tor চলবে না।
core-tor-timed-out-after = { $seconds } সেকেন্ডেও Tor থেকে সাড়া আসেনি।
core-tor-closed-connection = Tor সংযোগ কেটে দিয়েছে।
core-tor-program-port-tor = এই পোর্টে যা চলছে, সেটি Tor নয়।
core-tor-refused-vector-connection = Tor Vector-কে সংযোগ করতে দেয়নি।
core-tor-answered-incorrectly = Tor থেকে ভুল উত্তর এসেছে।
core-tor-exit-policy-refused-connection = Tor-এর এক্সিট নীতি এই সংযোগের অনুমতি দেয় না।
core-tor-exit-reach-server-network = Tor এক্সিট এই সার্ভারের নেটওয়ার্কে পৌঁছাতে পারেনি।
core-tor-onion-service-descriptor-invalid = এই onion সার্ভিসের তথ্য ঠিক নেই।
core-tor-waiting-tor-port-open = { $port } পোর্টে Tor-এর জন্য অপেক্ষা চলছে। Tor Browser খুলুন বা tor চালু করুন।
core-tor-waiting-tor-open-tor = Tor-এর জন্য অপেক্ষা চলছে। Tor Browser খুলুন বা tor চালু করুন।
core-tor-vector-built-without-tor = Vector-এর এই সংস্করণে `tor` ফিচারটি নেই।
core-tor-install-via-brew-install = `brew install obfs4proxy` দিয়ে ইনস্টল করুন।
core-tor-install-via-apt-install = `apt install obfs4proxy` দিয়ে ইনস্টল করুন (বা আপনার ডিস্ট্রোর প্যাকেজ ম্যানেজার দিয়ে)।
core-tor-download-obfs4proxy-exe-from = torproject.org থেকে `obfs4proxy.exe` ডাউনলোড করে PATH-এ যোগ করুন।
core-tor-obfs4-supported-android-yet = Android-এ এখনও Obfs4 চলে না।
core-tor-install-obfs4proxy-platform-add = আপনার প্ল্যাটফর্মের জন্য `obfs4proxy` ইনস্টল করে PATH-এ যোগ করুন।
core-tor-obfs4-bridges-configured-but = Obfs4 ব্রিজ সেট করা আছে, কিন্তু `obfs4proxy` (বা `lyrebird`) পাওয়া যায়নি। { $hint }
core-tor-not-running = Tor চলছে না

## Moving your account to another device.

core-transfer-code-look-right-number = কোডটি ঠিক মনে হচ্ছে না। এতে একটি সংখ্যা ও তিনটি শব্দ থাকে, যেমন 7-orbit-lemon-stage।
core-transfer-one-code-words-check = “{ $word }” কোডের শব্দ নয়। বানান দেখে নিন।
core-transfer-account-no-key-device = এই অ্যাকাউন্টের কোনো প্রাইভেট কি এই ডিভাইসে নেই, তাই সরানোর মতো কিছু নেই
core-transfer-newer-transfer-replaced-one = নতুন করে অ্যাকাউন্ট পাঠানো শুরু হওয়ায় এটি বাতিল হয়েছে
core-transfer-no-transfer-running = এখন কোনো অ্যাকাউন্ট পাঠানো হচ্ছে না
core-transfer-codes-match-check-code = কোড মেলেনি। কোডটি দেখে আবার চেষ্টা করুন।
core-transfer-another-device-tried-use = অন্য একটি ডিভাইস এই কোড ব্যবহারের চেষ্টা করেছে, তাই অ্যাকাউন্ট পাঠানো থামানো হয়েছে। নতুন কোড দিয়ে আবার শুরু করুন।
core-transfer-both-devices-signed-new = দুটি ডিভাইসেই সাইন ইন করা আছে। নতুন ডিভাইসের সাইন ইন স্ক্রিনে “অন্য ডিভাইস দিয়ে সাইন ইন করুন” বেছে নিন।
core-transfer-neither-device-signed-signed = কোনো ডিভাইসেই সাইন ইন করা নেই। যে ডিভাইসে সাইন ইন করা আছে, সেখানে সেটিংস খুলে “অন্য ডিভাইসে সাইন ইন করুন” বেছে নিন।
core-transfer-other-device-running-different = অন্য ডিভাইসে Vector-এর আলাদা সংস্করণ চলছে। দুটোই আপডেট করে আবার চেষ্টা করুন।
core-transfer-declined-other-device = আপনার অন্য ডিভাইসে অ্যাকাউন্ট পাঠানোর অনুমতি দেওয়া হয়নি।
core-transfer-account-arrive-intact-nothing = অ্যাকাউন্টটি ঠিকমতো এসে পৌঁছায়নি, তাই কিছুই সেভ হয়নি। আবার চেষ্টা করুন।
core-transfer-number-entered-wrong-too = অনেকবার ভুল সংখ্যা দেওয়া হয়েছে। আবার শুরু করুন।
core-transfer-something-went-wrong-between = ডিভাইস দুটির মধ্যে কোনো সমস্যা হয়েছে। আবার চেষ্টা করুন।
core-transfer-both-devices-same-side = দুটি ডিভাইসই একই কাজ করছে। একটিতে সাইন ইন করা থাকতে হবে, অন্যটি হতে হবে নতুন।
core-transfer-the-number-was-entered-wrong-too = আপনার অন্য ডিভাইসে অনেকবার ভুল সংখ্যা দেওয়া হয়েছে। আবার শুরু করুন।
core-transfer-other-device-stopped-waiting = আপনার অন্য ডিভাইস আর অপেক্ষা করছে না। আবার শুরু করুন।
core-transfer-cancelled-other-device = আপনার অন্য ডিভাইসে অ্যাকাউন্ট পাঠানো বাতিল করা হয়েছে।
core-transfer-lost-connection-relays-check = রিলের সাথে সংযোগ কেটে গেছে। ইন্টারনেট আর ডিভাইসের ঘড়ি ঠিক আছে কি না দেখুন।
core-transfer-nothing-happened-while-transfer = অনেকক্ষণ কিছু না হওয়ায় অ্যাকাউন্ট পাঠানো থেমে গেছে। তৈরি হলে আবার শুরু করুন।
core-transfer-code-expired-start-again = কোডের মেয়াদ শেষ। নতুন কোডের জন্য আবার শুরু করুন।
core-transfer-reach-relays-check-connection = রিলের সাথে যোগাযোগ করা যায়নি। ইন্টারনেট ঠিক আছে কি না দেখে আবার চেষ্টা করুন।

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = সার্ভারের ঠিকানাটি ঠিক নেই।
core-network-enter-b32-i2p-address = একটি .b32.i2p ঠিকানা দিন।
core-network-enter-onion-address = একটি .onion ঠিকানা দিন।
core-network-addresses-supported-yet = { $kind } ঠিকানা এখনও ব্যবহার করা যায় না।
core-network-already-running = একটি নেটওয়ার্ক আগে থেকেই চলছে।
core-network-add-up-8-outproxies = সর্বোচ্চ ৮টি আউটপ্রক্সি যোগ করা যায়।
core-network-enter-name-up-32 = সর্বোচ্চ ৩২ অক্ষরের একটি নাম দিন।
core-network-enter-b32-i2p-i2p = একটি .b32.i2p বা .i2p ঠিকানা দিন।
core-network-outproxy-already-list = এই আউটপ্রক্সি তালিকায় আগে থেকেই আছে।
core-network-keep-one-outproxy-turn = অন্তত একটি আউটপ্রক্সি চালু রাখুন, অথবা “শুধু I2P” চালু করুন।
core-network-save-applies-until-vector = এটি সেভ করা যায়নি। Vector আবার চালু করার আগ পর্যন্ত কাজ করবে।
core-network-vector-still-connecting = Vector এখনও সংযুক্ত হচ্ছে।
core-network-still-connecting = { $network } এখনও সংযুক্ত হচ্ছে।
core-network-cant-reach-tor = 127.0.0.1:{ $port } ঠিকানায় Tor পাওয়া যাচ্ছে না।
core-network-i2p-name-router-address = এই I2P নাম আপনার রাউটারের অ্যাড্রেস বুকে নেই। এর .b32.i2p ঠিকানা ব্যবহার করুন।
core-network-i2p-address-online-right = এই I2P ঠিকানাটি এখন অনলাইনে নেই।
core-network-outproxy-reach-server = { $name } আউটপ্রক্সি এই সার্ভারে পৌঁছাতে পারেনি।
core-network-no-outproxy-here-allows = এখানকার কোনো আউটপ্রক্সি দিয়েই { $port } পোর্টে যাওয়া যায় না।
core-network-timed-out = সময়মতো সাড়া আসেনি।
core-network-use-wss-ws-i2p = wss:// ব্যবহার করুন, আর .i2p বা .onion ঠিকানার জন্য ws://।
core-network-relay-url-must-include = রিলের URL-এ সার্ভারের নাম থাকতে হবে
core-network-server-only-reachable-over = এই সার্ভারে শুধু { $network } দিয়ে যাওয়া যায়।
core-network-vector-reach-addresses-yet = Vector এখনও { $network } ঠিকানায় যেতে পারে না।
core-network-i2p-only-server-off = শুধু I2P চালু আছে, তাই এই সার্ভার বন্ধ।
core-network-i2p-reach-bare-ip = I2P দিয়ে সরাসরি IP ঠিকানায় যাওয়া যায় না।
core-network-local-addresses-reachable-over = I2P দিয়ে লোকাল ঠিকানায় যাওয়া যায় না।
core-network-blocked = আটকানো হয়েছে: { $detail }
core-network-inside = { $network } নেটওয়ার্কের ভেতরে
core-network-through-onion-address = এর onion ঠিকানা দিয়ে
core-network-through-i2p-address = এর I2P ঠিকানা দিয়ে
core-network-through-tor = Tor দিয়ে
core-network-through-outproxy = { $name } আউটপ্রক্সি দিয়ে
core-network-through-an-outproxy = একটি আউটপ্রক্সি দিয়ে
core-network-build-include = Vector-এর এই সংস্করণে { $network } নেই।
core-network-look-up-i2p-only = শুধু I2P চালু থাকলে এটি খোঁজা যায় না।
core-network-relay-no-onion-address = এই রিলের তথ্যে কোনো onion ঠিকানা দেওয়া নেই।
core-network-relay-no-i2p-address = এই রিলের তথ্যে কোনো I2P ঠিকানা দেওয়া নেই।
core-network-relay-onion-address = এই রিলের তথ্যে একটি onion ঠিকানা দেওয়া আছে।
core-network-relay-i2p-address = এই রিলের তথ্যে একটি I2P ঠিকানা দেওয়া আছে।
core-network-checked-serves = যাচাই হয়েছে। এটি { $host } সার্ভারেরই ঠিকানা।
core-network-address-serve-vector-use = এটি { $host } সার্ভারের ঠিকানা নয়। Vector এটি ব্যবহার করবে না।
core-network-connect-check-address = এই ঠিকানা যাচাই করতে { $network } নেটওয়ার্কে সংযুক্ত হোন।
core-network-server-no-onion-address = এই সার্ভারের এখনও কোনো onion ঠিকানা নেই।
core-network-server-no-i2p-address = এই সার্ভারের এখনও কোনো I2P ঠিকানা নেই।
core-network-cancelled = বাতিল করা হয়েছে।

## Chat wallpapers.

core-wallpaper-image-too-large-mb = ছবিটি খুব বড় ({ $size } MB)। ওয়ালপেপার সর্বোচ্চ { $max } MB হতে পারে।
core-wallpaper-wallpapers-must-image-files = ওয়ালপেপার হিসেবে শুধু ছবি দেওয়া যায়।
core-wallpaper-svg-too-complex-use = ওই SVG এত জটিল যে ওয়ালপেপার বানানো যাবে না।
core-wallpaper-no-wallpaper-preview-publish = পাঠানোর মতো কোনো ওয়ালপেপার নেই। আগে একটি ছবি বেছে নিন।
core-wallpaper-upload-failed = ওয়ালপেপার আপলোড করা যায়নি: { $error }
core-wallpaper-send-wallpaper-check-relays = ওয়ালপেপার পাঠানো যায়নি। আপনার ও আপনার কন্টাক্টের দুজনেরই আছে এমন রিলেগুলো চালু আছে কি না দেখে আবার চেষ্টা করুন। ({ $error })
core-wallpaper-download-failed = ওয়ালপেপার ডাউনলোড করা যায়নি: { $error }
core-wallpaper-remove-wallpaper-check-relays = ওয়ালপেপার সরানো যায়নি। আপনার ও আপনার কন্টাক্টের দুজনেরই আছে এমন রিলেগুলো চালু আছে কি না দেখে আবার চেষ্টা করুন। ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = ক্লিপবোর্ড পড়া
core-permission-write-clipboard = ক্লিপবোর্ডে লেখা
core-permission-autoplay-media = মিডিয়া নিজে থেকে চালানো
core-permission-screen-capture = স্ক্রিন ক্যাপচার
core-permission-midi-devices = MIDI ডিভাইস
core-permission-keep-screen = স্ক্রিন চালু রাখা
core-permission-speaker-selection = স্পিকার বাছাই
core-permission-light-sensor = লাইট সেন্সর
core-permission-access-microphone-voice-chat = ভয়েস চ্যাট বা রেকর্ডিংয়ের জন্য আপনার মাইক্রোফোন ব্যবহার করা
core-permission-access-camera-video-calls = ভিডিও কল বা ছবি তোলার জন্য আপনার ক্যামেরা ব্যবহার করা
core-permission-access-device-location = আপনার ডিভাইস কোথায় আছে তা জানা
core-permission-read-text-from-clipboard = আপনার ক্লিপবোর্ডের লেখা পড়া
core-permission-copy-text-clipboard = আপনার ক্লিপবোর্ডে লেখা কপি করা
core-permission-enter-fullscreen-mode = ফুল স্ক্রিনে যাওয়া
core-permission-automatically-play-audio-video = অডিও ও ভিডিও নিজে থেকে চালানো
core-permission-capture-screen-window = আপনার স্ক্রিন বা উইন্ডো ক্যাপচার করা
core-permission-connect-midi-instruments-controllers = MIDI বাদ্যযন্ত্র ও কন্ট্রোলারে সংযুক্ত হওয়া
core-permission-play-video-floating-window = ভাসমান উইন্ডোতে ভিডিও চালানো
core-permission-prevent-screen-from-sleeping = স্ক্রিন যেন নিজে থেকে বন্ধ না হয়
core-permission-choose-which-speaker-use = অডিও কোন স্পিকারে বাজবে তা বেছে নেওয়া
core-permission-detect-device-acceleration-movement = ডিভাইসের নড়াচড়া ও গতি বোঝা
core-permission-detect-device-rotation-orientation = ডিভাইস কোন দিকে ঘুরে আছে তা বোঝা
core-permission-access-compass-magnetic-field = কম্পাস ও চৌম্বকক্ষেত্রের তথ্য জানা
core-permission-detect-ambient-light-levels = চারপাশের আলো কতটা তা বোঝা
core-permission-connect-bluetooth-devices = ব্লুটুথ ডিভাইসে সংযুক্ত হওয়া
core-permission-camera = ক্যামেরা
core-permission-location = লোকেশন
core-permission-fullscreen = ফুল স্ক্রিন
core-permission-accelerometer = অ্যাক্সেলেরোমিটার
core-permission-gyroscope = জাইরোস্কোপ
core-permission-magnetometer = ম্যাগনেটোমিটার
core-permission-bluetooth = ব্লুটুথ

## Mini Apps.

core-miniapp-listing-keeps-app-id = স্টোরে থাকা অ্যাপের আইডি বদলানো যায় না
core-miniapp-only-publisher-edit-listing = শুধু অ্যাপটির প্রকাশকই এর স্টোরের তথ্য এডিট করতে পারেন
core-miniapp-realtime-unavailable = রিয়েলটাইম চালু করা যাচ্ছে না: { $error }
core-miniapp-not-community-channel = এটি কমিউনিটির চ্যানেল নয়
core-miniapp-invalid-mini-app = মিনি অ্যাপটি ঠিক নেই: { $error }
core-miniapp-invalid-manifest-too-large = ম্যানিফেস্ট ঠিক নেই: খুব বড়
core-miniapp-invalid-manifest = ম্যানিফেস্ট ঠিক নেই: { $error }
core-search-prepare-failed = সার্চ করা যায়নি: { $error }
core-search-query-failed = সার্চ করার সময় সমস্যা হয়েছে: { $error }
core-signer-not-answering = আপনার সাইনার সাড়া দিচ্ছে না। সেটি খোলা ও অনলাইনে আছে কিনা দেখুন।
core-signer-undecided = আপনার সাইনার সময়মতো উত্তর পায়নি। সেখানে অনুরোধটি অনুমোদন করে আবার চেষ্টা করুন।
core-signer-relays-unreachable = আপনার সাইনারের কোনো রিলেতে পৌঁছানো যায়নি। আপনার সংযোগ দেখে নিন।
core-signer-declined = আপনার সাইনার এটি প্রত্যাখ্যান করেছে।
core-signer-dismissed = উত্তর দেওয়ার আগেই আপনার সাইনার বন্ধ হয়ে গেছে।
core-signer-needs-foreground = আপনার সাইনারের আপনার অনুমোদন দরকার। Vector খুলে আবার চেষ্টা করুন।
core-signer-missing = আপনার সাইনার অ্যাপটি আর ইনস্টল করা নেই। আবার ইনস্টল করে চেষ্টা করুন।
