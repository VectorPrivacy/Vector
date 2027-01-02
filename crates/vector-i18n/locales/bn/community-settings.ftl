### bn: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = ওভারভিউ
community-settings-page-relays = রিলে
community-settings-page-roles = রোল
community-settings-page-bans = ব্যান
community-settings-page-audit = অডিট লগ

community-settings-section-identity = আইকন ও নাম
    .keys = আইকন অ্যাভাটার লোগো ছবি নাম শিরোনাম নাম বদল icon avatar logo picture image name title rename
community-settings-section-banner = ব্যানার
    .keys = ব্যানার কভার হেডার ব্যাকগ্রাউন্ড ছবি banner cover header art background picture image
community-settings-section-description = বিবরণ
    .keys = বিবরণ পরিচিতি সারসংক্ষেপ description about bio summary
community-settings-section-system-messages = সিস্টেম মেসেজ
    .keys = সিস্টেম মেসেজ যোগ দেওয়া ছেড়ে যাওয়া স্বাগতম চ্যানেল system messages join leave joined left welcome channel
community-settings-section-landing-channel = শুরুর চ্যানেল
    .keys = শুরুর চ্যানেল প্রথম নতুন সদস্য নিয়ম স্বাগতম যাচাই landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = হোস্টিং রিলে
    .keys = রিলে সার্ভার হোস্টিং নেটওয়ার্ক relays servers hosting network nostr
community-settings-section-voice-relays = ভয়েস রিলে
    .keys = ভয়েস রিলে কল অডিও voice relays iroh calls audio
community-settings-section-ban-list = ব্যান করা সদস্য
    .keys = ব্যান ব্যান তোলা আনব্যান ব্লক সরানো bans banned unban blocked removed
community-settings-section-audit-list = অডিট লগ
    .keys = অডিট লগ ইতিহাস পরিবর্তন কাজ কে কখন রেকর্ড audit log history changes actions who when record

community-settings-relay-invalid = এটি কোনো রিলের ঠিকানা নয়।
community-settings-relay-scheme = wss:// ব্যবহার করুন, আর .onion বা .i2p ঠিকানার জন্য ws://।
community-settings-relay-listed = এই রিলে আগে থেকেই তালিকায় আছে।
community-settings-voice-relay-scheme = ভয়েস রিলের ঠিকানা https:// দিয়ে শুরু হতে হবে।
community-settings-voice-relays-max = { $count ->
    [one] সর্বোচ্চ { $count }টি ভয়েস রিলে দেওয়া যায়।
   *[other] সর্বোচ্চ { $count }টি ভয়েস রিলে দেওয়া যায়।
}

community-settings-new = নতুন
community-settings-add-banner = ব্যানার যোগ করুন
community-settings-no-banner = ব্যানার নেই
community-settings-change-icon = আইকন বদলান
community-settings-change-banner = ব্যানার বদলান
community-settings-remove = সরান
community-settings-remove-banner = ব্যানার সরান
community-settings-name = কমিউনিটির নাম
community-settings-icon-hint = আইকনটি কমিউনিটি বারে আর প্রতিটি আমন্ত্রণের পাশে দেখা যায়। চারকোনা ছবি সবচেয়ে ভালো মানায়।
community-settings-description-hint = এই কমিউনিটি কী নিয়ে
community-settings-system-messages = যোগ দেওয়া ও ছেড়ে যাওয়ার মেসেজ
community-settings-system-messages-hint = প্রাইভেট চ্যানেলে দিলে শুধু যাঁরা সেটি পড়তে পারেন তাঁরাই এগুলো দেখবেন।
community-settings-landing = নতুন সদস্যরা যেখানে শুরু করবেন
community-settings-landing-hint = যোগ দেওয়ার পর অন্য কোনো চ্যানেল না বাছা পর্যন্ত এটিই আগে খুলবে।
community-settings-landing-first = যে চ্যানেলটি তাঁরা প্রথমে পড়তে পারেন
community-settings-system-messages-off = বন্ধ

community-settings-auth-tip = AUTH মানে কী
community-settings-add = যোগ করুন
community-settings-no-relays = এই কমিউনিটির কোনো রিলের তথ্য নেই।
community-settings-iroh-relays = এখন iroh-এর পাবলিক রিলে ব্যবহার হচ্ছে, যা n0 চালায়।
community-settings-learn-more = আরও জানুন
community-settings-relays-lede = এই কমিউনিটির সব মেসেজ, চ্যানেল ও সদস্য তালিকা এন্ড-টু-এন্ড এনক্রিপ্ট করা অবস্থায় এই রিলেগুলোতে থাকে।
community-settings-relays-hint = কেউ নতুন রিলেতে যাওয়ার আগে সেটি যাচাই করে কমিউনিটির পুরো ইতিহাস সেখানে কপি করা হয়। সবাই কোথায় গেছেন, পুরোনো রিলেগুলো সদস্যদের তা জানিয়ে দেয়।
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = ভয়েস চ্যানেলের কল এই রিলেগুলো দিয়ে যায়, এন্ড-টু-এন্ড এনক্রিপ্ট করা অবস্থায়। কে কোথা থেকে যুক্ত হচ্ছেন, তা প্রতিটি রিলে দেখতে পায়।

community-settings-no-matches = কিছু পাওয়া যায়নি।
community-settings-no-bans = এই কমিউনিটিতে কাউকে ব্যান করা হয়নি।
community-settings-select-all = সব বেছে নিন ({ $count })
community-settings-deselect-all = সব বাছাই বাতিল করুন ({ $count })
community-settings-select-matches = পাওয়া সবাইকে বেছে নিন ({ $count })
community-settings-deselect-matches = পাওয়াদের বাছাই বাতিল করুন ({ $count })
community-settings-bans-lede = ব্যান করা সদস্য এই কমিউনিটির কোথাও কিছু লিখতে বা বলতে পারেন না, আর ব্যান না তোলা পর্যন্ত আবার যোগ দিতেও পারেন না।
community-settings-bans-count = { $count } / { $max }
community-settings-unban-all = সবার ব্যান তুলুন
community-settings-unban = { $count } জনের ব্যান তুলুন
community-settings-unbanning = { $count } জনের ব্যান তোলা হচ্ছে...
community-settings-selected = { $count ->
    [one] { $count } জন সদস্য বাছা হয়েছে
   *[other] { $count } জন সদস্য বাছা হয়েছে
}
community-settings-clear = বাছাই বাতিল

community-settings-audit-reading = এই কমিউনিটির ইতিহাস লোড হচ্ছে…
community-settings-audit-empty = এখানে এখনও কিছু ঘটেনি।
community-settings-show-more = আরও দেখান
community-settings-audit-compacted = এই ডিভাইস যুক্ত হওয়ার আগে কমিউনিটির এনক্রিপশন কি বদলানো হয়েছিল, তাই তারও আগের কিছু ইতিহাস এখানে পড়া যাবে না।
community-settings-sync-report = সিঙ্ক রিপোর্ট
community-settings-refresh = রিফ্রেশ
community-settings-audit-lede = এই কমিউনিটির প্রতিটি পরিবর্তন, যিনি করেছেন তাঁর স্বাক্ষরসহ।

community-settings-saving-progress = সেভ হচ্ছে { $percent }%
community-settings-saving = সেভ হচ্ছে...
community-settings-save-before-closing = বন্ধ করার আগে পরিবর্তনগুলো সেভ বা রিসেট করুন
community-settings-unsaved = কিছু পরিবর্তন সেভ করা হয়নি
community-settings-reset = রিসেট
community-settings-save = পরিবর্তন সেভ করুন

community-settings-unnamed = কমিউনিটি

community-settings-report-reading = কমিউনিটির তথ্য পড়া হচ্ছে…
community-settings-report-flagged = এগুলো দেখে নিন
community-settings-report-full = পুরো রিপোর্ট
community-settings-report-lede = এই ডিভাইস কমিউনিটিকে যেভাবে দেখছে। এতে শুধু সংস্করণ ও ছোট আইডি আছে, তাই নিশ্চিন্তে শেয়ার করতে পারেন।
community-settings-report-close = বন্ধ করুন
community-settings-report-copy = রিপোর্ট কপি করুন

community-settings-not-deleted = মোছা হয়নি
community-settings-not-deleted-text = নাম মেলেনি, তাই কিছু বদলানো হয়নি।
community-settings-delete-failed = মোছা যায়নি
community-settings-leave-failed = ছেড়ে যাওয়া যায়নি

community-settings-auth-title = এই রিলে AUTH ব্যবহার করে
community-settings-auth-text = AUTH রিলে প্রতিটি অ্যাপকে তার Nostr কি দিয়ে সাইন ইন করতে বলে। Vector আপনার নামে সাইন ইন করে, তাই প্রতিবার সংযুক্ত হলে রিলে বুঝতে পারে আপনার npub এই কমিউনিটিতে আছে। AUTH না থাকলে রিলে শুধু Concord-এর বেনামি কি-গুলোই দেখে।

    দ্রুত সংযোগ ও বেশি গোপনীয়তার জন্য AUTH ছাড়া রিলে ব্যবহার করুন।
community-settings-relays-max = সর্বোচ্চ { $max }টি রিলে দেওয়া যায়।
community-settings-relays-checking = নতুন রিলে যাচাই করা হচ্ছে
community-settings-relay-refused = এই রিলেতে কমিউনিটি রাখা যাবে না
community-settings-relay-cant-hold = { $relay } এই কমিউনিটি রাখতে পারবে না।
community-settings-move-title = কমিউনিটি সরানোর আগে জেনে নিন
community-settings-move-text = { $cautions }<br><br>তবুও সরাবেন?
community-settings-move-anyway = তবুও সরান
community-settings-moving = নতুন রিলেতে সরানো হচ্ছে
community-settings-moved = কমিউনিটির সাথে সবাই নতুন রিলেতে চলে যাবেন
community-settings-moved-gaps = সরানো হয়েছে, তবে কিছু জিনিস বাদ পড়েছে
community-settings-unban-failed = ব্যান তোলা যায়নি
community-settings-report-copied = সিঙ্ক রিপোর্ট কপি হয়েছে
community-settings-report-unread = রিপোর্টটি পড়া যায়নি।
community-settings-audit-unread = অডিট লগ পড়া যায়নি।

community-settings-caution-throttled = { $relays } অল্প সময়ে পাঠানো কয়েকটি পরীক্ষামূলক ইভেন্ট নিতে দেরি করেছে। এমন রিলেতে থাকলে ব্যস্ত সময়ে কমিউনিটির পোস্ট হারিয়ে যেতে পারে, সিঙ্কও পিছিয়ে পড়তে পারে।
community-settings-caution-tor = { $count ->
    [one] { $relays } রিলেতে শুধু Tor দিয়ে যাওয়া যায়। যে সদস্যরা স্ট্যান্ডার্ড বা I2P দিয়ে Vector চালান, তাঁরা সেখানে যেতে পারবেন না।
   *[other] { $relays } রিলেগুলোতে শুধু Tor দিয়ে যাওয়া যায়। যে সদস্যরা স্ট্যান্ডার্ড বা I2P দিয়ে Vector চালান, তাঁরা সেগুলোতে যেতে পারবেন না।
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } রিলেতে শুধু Tor দিয়ে যাওয়া যায়। যে সদস্যরা স্ট্যান্ডার্ড বা I2P দিয়ে Vector চালান, তাঁরা সেখানে যেতে পারবেন না। আর কোনো রিলে না থাকায় তাঁরা এই কমিউনিটি হারাবেন।
   *[other] { $relays } রিলেগুলোতে শুধু Tor দিয়ে যাওয়া যায়। যে সদস্যরা স্ট্যান্ডার্ড বা I2P দিয়ে Vector চালান, তাঁরা সেগুলোতে যেতে পারবেন না। আর কোনো রিলে না থাকায় তাঁরা এই কমিউনিটি হারাবেন।
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } রিলেতে শুধু I2P দিয়ে যাওয়া যায়। যে সদস্যরা স্ট্যান্ডার্ড বা Tor দিয়ে Vector চালান, তাঁরা সেখানে যেতে পারবেন না।
   *[other] { $relays } রিলেগুলোতে শুধু I2P দিয়ে যাওয়া যায়। যে সদস্যরা স্ট্যান্ডার্ড বা Tor দিয়ে Vector চালান, তাঁরা সেগুলোতে যেতে পারবেন না।
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } রিলেতে শুধু I2P দিয়ে যাওয়া যায়। যে সদস্যরা স্ট্যান্ডার্ড বা Tor দিয়ে Vector চালান, তাঁরা সেখানে যেতে পারবেন না। আর কোনো রিলে না থাকায় তাঁরা এই কমিউনিটি হারাবেন।
   *[other] { $relays } রিলেগুলোতে শুধু I2P দিয়ে যাওয়া যায়। যে সদস্যরা স্ট্যান্ডার্ড বা Tor দিয়ে Vector চালান, তাঁরা সেগুলোতে যেতে পারবেন না। আর কোনো রিলে না থাকায় তাঁরা এই কমিউনিটি হারাবেন।
}

community-art-upload-stopped = আপলোড থেমে গেছে
community-art-icon-failed = আইকন আপডেট করা যায়নি
community-art-pick-icon = কমিউনিটির আইকন বাছুন
community-art-pick-image = ছবি বাছুন
community-art-unreadable = ছবিটি পড়া যায়নি
