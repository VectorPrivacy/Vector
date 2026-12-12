### bn: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = ওভারভিউ
community-settings-page-relays = রিলে
community-settings-page-roles = ভূমিকা
community-settings-page-bans = নিষেধাজ্ঞা
community-settings-page-audit = অডিট লগ

community-settings-section-identity = আইকন ও নাম
    .keys = আইকন অ্যাভাটার লোগো ছবি নাম শিরোনাম নাম বদল icon avatar logo picture image name title rename
community-settings-section-banner = ব্যানার
    .keys = ব্যানার কভার হেডার ব্যাকগ্রাউন্ড ছবি banner cover header art background picture image
community-settings-section-description = বিবরণ
    .keys = বিবরণ পরিচিতি সারসংক্ষেপ description about bio summary
community-settings-section-system-messages = সিস্টেম বার্তা
    .keys = সিস্টেম বার্তা যোগ দেওয়া ছেড়ে যাওয়া স্বাগতম চ্যানেল system messages join leave joined left welcome channel
community-settings-section-landing-channel = শুরুর চ্যানেল
    .keys = শুরুর চ্যানেল প্রথম নতুন সদস্য নিয়ম স্বাগতম যাচাই landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = হোস্টিং রিলে
    .keys = রিলে সার্ভার হোস্টিং নেটওয়ার্ক relays servers hosting network nostr
community-settings-section-voice-relays = ভয়েস রিলে
    .keys = ভয়েস রিলে কল অডিও voice relays iroh calls audio
community-settings-section-ban-list = নিষিদ্ধ সদস্য
    .keys = নিষেধাজ্ঞা নিষিদ্ধ নিষেধাজ্ঞা তোলা ব্লক সরানো bans banned unban blocked removed
community-settings-section-audit-list = অডিট লগ
    .keys = অডিট লগ ইতিহাস পরিবর্তন কাজ কে কখন রেকর্ড audit log history changes actions who when record

community-settings-relay-invalid = এটি কোনো রিলে ঠিকানা নয়।
community-settings-relay-scheme = wss:// ব্যবহার করুন, অথবা .onion বা .i2p ঠিকানার জন্য ws://।
community-settings-relay-listed = এই রিলে আগে থেকেই তালিকায় আছে।
community-settings-voice-relay-scheme = ভয়েস রিলে একটি https:// ঠিকানা।
community-settings-voice-relays-max = { $count ->
    [one] সর্বোচ্চ { $count }টি ভয়েস রিলে।
   *[other] সর্বোচ্চ { $count }টি ভয়েস রিলে।
}

community-settings-new = নতুন
community-settings-add-banner = ব্যানার যোগ করুন
community-settings-no-banner = ব্যানার নেই
community-settings-change-icon = আইকন বদলান
community-settings-change-banner = ব্যানার বদলান
community-settings-remove = সরান
community-settings-remove-banner = ব্যানার সরান
community-settings-name = কমিউনিটির নাম
community-settings-icon-hint = আইকন রেলে ও প্রতিটি আমন্ত্রণের পাশে দেখা যায়। বর্গাকার ছবি সবচেয়ে ভালো কাটে।
community-settings-description-hint = এই কমিউনিটি কী নিয়ে
community-settings-system-messages = যোগ দেওয়া ও ছেড়ে যাওয়ার বার্তা
community-settings-system-messages-hint = প্রাইভেট চ্যানেলে শুধু যেসব সদস্য তা পড়তে পারেন তারাই এগুলো দেখেন।
community-settings-landing = নতুন সদস্যরা যেখানে শুরু করবেন
community-settings-landing-hint = যোগ দেওয়ার পর অন্য চ্যানেল না বাছা পর্যন্ত এটিই প্রথমে খোলে।
community-settings-landing-first = তাদের পড়ার মতো প্রথম চ্যানেল
community-settings-system-messages-off = বন্ধ

community-settings-auth-tip = AUTH মানে কী
community-settings-add = যোগ করুন
community-settings-no-relays = এই কমিউনিটির জন্য কোনো রিলে নথিভুক্ত নেই।
community-settings-iroh-relays = n0-র চালানো iroh-এর পাবলিক রিলে ব্যবহার করছে।
community-settings-learn-more = আরও জানুন
community-settings-relays-lede = এই কমিউনিটির প্রতিটি বার্তা, চ্যানেল ও সদস্য তালিকা এই রিলেগুলোতে থাকে, এন্ড-টু-এন্ড এনক্রিপ্টেড।
community-settings-relays-hint = কেউ সরে যাওয়ার আগে নতুন রিলে যাচাই করা হয় এবং তাকে এই কমিউনিটির পুরো ইতিহাস দেওয়া হয়, আর পুরোনো রিলে সদস্যদের জানিয়ে দেয় সবাই কোথায় গেছে।
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = ভয়েস চ্যানেল এই রিলেগুলোর মাধ্যমে সংযুক্ত হয়, এন্ড-টু-এন্ড এনক্রিপ্টেড। প্রতিটি রিলে দেখে কলকারীরা কোথা থেকে সংযুক্ত হচ্ছেন।

community-settings-no-matches = কিছু মেলেনি।
community-settings-no-bans = এই কমিউনিটিতে কেউ নিষিদ্ধ নেই।
community-settings-select-all = সব নির্বাচন করুন ({ $count })
community-settings-deselect-all = সব নির্বাচন বাতিল করুন ({ $count })
community-settings-select-matches = মিলগুলো নির্বাচন করুন ({ $count })
community-settings-deselect-matches = মিলগুলোর নির্বাচন বাতিল করুন ({ $count })
community-settings-bans-lede = নিষিদ্ধ সদস্য এই কমিউনিটির সবখানে নীরব থাকে এবং নিষেধাজ্ঞা না তোলা পর্যন্ত আবার যোগ দিতে পারে না।
community-settings-bans-count = { $max }-এর মধ্যে { $count }
community-settings-unban-all = সবার নিষেধাজ্ঞা তুলুন
community-settings-unban = { $count } জনের নিষেধাজ্ঞা তুলুন
community-settings-unbanning = { $count } জনের নিষেধাজ্ঞা তোলা হচ্ছে...
community-settings-selected = { $count ->
    [one] { $count } জন সদস্য নির্বাচিত
   *[other] { $count } জন সদস্য নির্বাচিত
}
community-settings-clear = মুছুন

community-settings-audit-reading = এই কমিউনিটির ইতিহাস পড়া হচ্ছে…
community-settings-audit-empty = এখানে এখনও কিছু ঘটেনি।
community-settings-show-more = আরও দেখান
community-settings-audit-compacted = এই ডিভাইস যে কী রোটেশন দেখেনি তার আগের কিছু ইতিহাস আর পড়া যায় না।
community-settings-sync-report = সিঙ্ক রিপোর্ট
community-settings-refresh = রিফ্রেশ
community-settings-audit-lede = এই কমিউনিটির প্রতিটি পরিবর্তন, যিনি করেছেন তার স্বাক্ষরসহ।

community-settings-saving-progress = সংরক্ষণ হচ্ছে { $percent }%
community-settings-saving = সংরক্ষণ হচ্ছে...
community-settings-save-before-closing = বন্ধ করার আগে পরিবর্তন সংরক্ষণ বা রিসেট করুন
community-settings-unsaved = আপনার অসংরক্ষিত পরিবর্তন আছে
community-settings-reset = রিসেট
community-settings-save = পরিবর্তন সংরক্ষণ করুন

community-settings-unnamed = কমিউনিটি

community-settings-report-reading = কন্ট্রোল প্লেন পড়া হচ্ছে…
community-settings-report-flagged = নজর দেওয়ার মতো
community-settings-report-full = পূর্ণ রিপোর্ট
community-settings-report-lede = এই ডিভাইস কমিউনিটিটি কীভাবে দেখছে। শুধু সংস্করণ ও ছোট আইডি, শেয়ার করা নিরাপদ।
community-settings-report-close = বন্ধ করুন
community-settings-report-copy = রিপোর্ট কপি করুন

community-settings-not-deleted = মুছে ফেলা হয়নি
community-settings-not-deleted-text = নাম মেলেনি, তাই কিছু বদলানো হয়নি।
community-settings-delete-failed = মুছতে ব্যর্থ
community-settings-leave-failed = ছেড়ে যেতে ব্যর্থ

community-settings-auth-title = এই রিলে AUTH ব্যবহার করে
community-settings-auth-text = AUTH রিলে প্রতিটি অ্যাপকে তার Nostr কী দিয়ে সাইন ইন করতে বলে। Vector আপনার হয়ে সাইন ইন করে, তাই আপনি প্রতিবার সংযুক্ত হলে রিলে আপনার npub-কে এই কমিউনিটির সাথে যুক্ত করতে পারে। AUTH না থাকলে রিলে এই কমিউনিটিকে শুধু Concord-এর বেনামী কী দিয়ে দেখে।

    দ্রুত সংযোগ ও বেশি গোপনীয়তার জন্য AUTH ছাড়া রিলে ব্যবহার করুন।
community-settings-relays-max = সর্বোচ্চ { $max }টি রিলে।
community-settings-relays-checking = নতুন রিলে যাচাই করা হচ্ছে
community-settings-relay-refused = এই রিলে কমিউনিটি হোস্ট করতে পারে না
community-settings-relay-cant-hold = { $relay } এই কমিউনিটি ধরে রাখতে পারে না।
community-settings-move-title = কমিউনিটি সরানোর আগে
community-settings-move-text = { $cautions }<br><br>তবুও সরাবেন?
community-settings-move-anyway = তবুও সরান
community-settings-moving = নতুন রিলেতে সরানো হচ্ছে
community-settings-moved = সবাই কমিউনিটির সাথে তার নতুন রিলেতে যাবে
community-settings-moved-gaps = সরানো হয়েছে, কিছু ফাঁক সহ
community-settings-unban-failed = নিষেধাজ্ঞা তুলতে ব্যর্থ
community-settings-report-copied = সিঙ্ক রিপোর্ট কপি হয়েছে
community-settings-report-unread = রিপোর্টটি পড়া যায়নি।
community-settings-audit-unread = অডিট লগ পড়া যায়নি।

community-settings-caution-throttled = { $relays } অল্প সময়ে পাঠানো কিছু পরীক্ষামূলক ইভেন্ট ধীর করে দিয়েছে। রেট-সীমিত রিলের কমিউনিটি ব্যস্ত সময়ে পোস্ট হারাতে ও সিঙ্কের বাইরে চলে যেতে পারে।
community-settings-caution-tor = { $count ->
    [one] { $relays } শুধু Tor দিয়ে পৌঁছানো যায়। Standard বা I2P-তে Vector ব্যবহারকারী সদস্যরা এতে পৌঁছাতে পারবেন না।
   *[other] { $relays } শুধু Tor দিয়ে পৌঁছানো যায়। Standard বা I2P-তে Vector ব্যবহারকারী সদস্যরা এগুলোতে পৌঁছাতে পারবেন না।
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } শুধু Tor দিয়ে পৌঁছানো যায়। Standard বা I2P-তে Vector ব্যবহারকারী সদস্যরা এতে পৌঁছাতে পারবেন না, এবং অন্য কোনো রিলে না থাকায় তারা এই কমিউনিটি হারাবেন।
   *[other] { $relays } শুধু Tor দিয়ে পৌঁছানো যায়। Standard বা I2P-তে Vector ব্যবহারকারী সদস্যরা এগুলোতে পৌঁছাতে পারবেন না, এবং অন্য কোনো রিলে না থাকায় তারা এই কমিউনিটি হারাবেন।
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } শুধু I2P দিয়ে পৌঁছানো যায়। Standard বা Tor-এ Vector ব্যবহারকারী সদস্যরা এতে পৌঁছাতে পারবেন না।
   *[other] { $relays } শুধু I2P দিয়ে পৌঁছানো যায়। Standard বা Tor-এ Vector ব্যবহারকারী সদস্যরা এগুলোতে পৌঁছাতে পারবেন না।
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } শুধু I2P দিয়ে পৌঁছানো যায়। Standard বা Tor-এ Vector ব্যবহারকারী সদস্যরা এতে পৌঁছাতে পারবেন না, এবং অন্য কোনো রিলে না থাকায় তারা এই কমিউনিটি হারাবেন।
   *[other] { $relays } শুধু I2P দিয়ে পৌঁছানো যায়। Standard বা Tor-এ Vector ব্যবহারকারী সদস্যরা এগুলোতে পৌঁছাতে পারবেন না, এবং অন্য কোনো রিলে না থাকায় তারা এই কমিউনিটি হারাবেন।
}

community-art-upload-stopped = আপলোড থেমে গেছে
community-art-icon-failed = আইকন আপডেট করা যায়নি
community-art-pick-icon = কমিউনিটির আইকন বাছুন
community-art-pick-image = ছবি বাছুন
community-art-unreadable = ছবিটি পড়া যায়নি
