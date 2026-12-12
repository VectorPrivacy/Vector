### bn: machine-drafted, awaiting review by native speakers.

routing-standard = স্ট্যান্ডার্ড
routing-in-use = ব্যবহারে আছে
routing-choose = Vector কীভাবে সংযুক্ত হবে তা বেছে নিন।
routing-missing = এই বিল্ডে { $network } অন্তর্ভুক্ত নেই।
routing-direct-note = রিলে ও সার্ভারে সরাসরি সংযুক্ত হয়।
routing-connected = সংযুক্ত।
routing-bootstrapping-at = বুটস্ট্র্যাপ হচ্ছে { $percent }%…
routing-bootstrapping = বুটস্ট্র্যাপ হচ্ছে…
routing-failed = চালু করা যায়নি।
routing-starting = চালু হচ্ছে…
routing-connected-inside = শুধু I2P-এর ভেতরে সংযুক্ত।
routing-finding-router = আপনার রাউটার খোঁজা হচ্ছে…
routing-building-tunnels = টানেল তৈরি হচ্ছে…
routing-not-in-use = ব্যবহারে নেই।
routing-held-call = নেটওয়ার্ক বদলাতে কল শেষ করুন।
routing-held-tor = Tor সংযুক্ত হওয়া শেষ পর্যন্ত অপেক্ষা করুন।
routing-retrying-in = { $seconds } সেকেন্ডে আবার চেষ্টা হবে।
routing-retry-now = এখনই আবার চেষ্টা করুন
routing-retry = আবার চেষ্টা করুন
routing-choose-title = নেটওয়ার্ক বাছুন
routing-tor-title = Tor-এর মাধ্যমে ট্র্যাফিক পাঠান
routing-direct-title = সরাসরি সংযোগ
routing-route-through = { $network }-এর মাধ্যমে ট্র্যাফিক পাঠান
routing-spoken-connected = { $network } সংযুক্ত।
routing-spoken-failed = { $network } চালু করা যায়নি।
routing-spoken-connecting = { $network } সংযুক্ত হচ্ছে।
routing-visit-tor = torproject.org দেখুন
routing-use = { $network } ব্যবহার করুন

routing-tor-external = চলমান Tor ব্যবহার করুন
routing-save = সংরক্ষণ
routing-find = খুঁজুন
routing-port = পোর্ট
routing-found-tor-browser = পোর্ট { $port }-এ Tor Browser পাওয়া গেছে।
routing-found-tor = পোর্ট { $port }-এ Tor পাওয়া গেছে।
routing-no-tor = কোনো Tor পাওয়া যায়নি। Tor Browser খুলুন বা tor চালু করুন।
routing-bridges = ব্রিজ ব্যবহার করুন
routing-multi-circuit = মাল্টি-সার্কিট
routing-bridges-none = কোনো ব্রিজ কনফিগার করা নেই।
routing-bridges-count = { $count ->
    [one] { $count }টি ব্রিজ কনফিগার করা
   *[other] { $count }টি ব্রিজ কনফিগার করা
}
routing-obfs4-missing = obfs4 ব্রিজের জন্য obfs4proxy ইনস্টল থাকতে হয়। তা না পাওয়া পর্যন্ত সংরক্ষণ ব্যর্থ হবে।
routing-bridges-hint = প্রতি লাইনে একটি ব্রিজ। obfs4 সুপারিশ করা হয় (DPI এড়ায়)। প্রাইভেট ব্রিজের জন্য সাধারণ IP:port ফিঙ্গারপ্রিন্টও কাজ করে।
routing-bridges-get = bridges.torproject.org থেকে ব্রিজ নিন।
routing-apply-reconnect = প্রয়োগ করে পুনরায় সংযুক্ত করুন
routing-circuit-new-tip = নতুন সার্কিট তৈরি করুন
routing-circuit-new = নতুন
routing-circuits = সার্কিট
routing-circuit-active = সক্রিয় সার্কিট
routing-circuits-external = সেই Tor সার্কিট তৈরি করে। "নতুন" প্রতিটি সার্ভারকে নতুন একটি দেয়।
routing-circuits-active = { $count ->
    [one] সক্রিয় সার্কিট
   *[other] সক্রিয় সার্কিট
}
routing-circuits-across = { $hosts ->
    [one] { $hosts }টি হোস্ট জুড়ে। প্রতিটির সার্কিট তার তথ্যে আছে।
   *[other] { $hosts }টি রিলে ও সার্ভার জুড়ে। প্রতিটির সার্কিট তার তথ্যে আছে।
}
routing-circuit-building = সার্কিট তৈরি হচ্ছে…
routing-circuit-failed = ব্যর্থ: { $error }
routing-circuit-none = কোনো সক্রিয় সার্কিট নেই।
routing-hop-guard = গার্ড
routing-hop-middle = মিডল
routing-hop-exit = এক্সিট
routing-hop-onion = Onion
routing-hop-rendezvous = রেন্ডেভু
routing-hop-bridge = { $position } · ব্রিজ

routing-connection = সংযোগ
routing-test = পরীক্ষা
routing-router = রাউটার
routing-signs-in-as = { $user } হিসেবে সাইন ইন করে।
routing-remove = সরান
routing-sam-password = SAM পাসওয়ার্ড
routing-username = ব্যবহারকারীর নাম
routing-password = পাসওয়ার্ড
routing-add-sam-password = SAM পাসওয়ার্ড যোগ করুন
routing-address = ঠিকানা
routing-address-account = আপনার রিলে
routing-address-shared = অন্য সার্ভার
routing-new-address = নতুন ঠিকানা
routing-renew = নবায়ন
routing-i2p-only = শুধু I2P
routing-stranded = আপনার কোনো রিলে I2P-তে নেই।
routing-open-network = উন্মুক্ত নেটওয়ার্ক
routing-only-note = শুধু I2P সার্ভার ও আপনার যোগ করা I2P ঠিকানা।
routing-outproxies = আউটপ্রক্সি
routing-reset = রিসেট
routing-move-up = উপরে সরান
routing-move-down = নিচে সরান
routing-stale = সর্বশেষ জানা অবস্থা। I2P সংযুক্ত নয়।
routing-on = চালু
routing-off = বন্ধ
routing-name = নাম
routing-add-outproxy = আউটপ্রক্সি যোগ করুন
routing-outproxies-max = আপনি সর্বোচ্চ { $count }টি আউটপ্রক্সি যোগ করতে পারেন।
routing-foot = SAM চালু করা i2pd বা Java I2P-এর সাথে কাজ করে।
routing-health-untried = চেষ্টা করা হয়নি
routing-health-resting = { $minutes } মিনিট বিশ্রামে
routing-health-failing = ব্যর্থ হচ্ছে
routing-health-ok = ঠিক আছে
routing-health-ok-except = ঠিক আছে, পোর্ট { $ports } বাদে
routing-health-refuses = পোর্ট { $ports } প্রত্যাখ্যান করে
routing-health-unreached = এখনও পৌঁছানো যায়নি

routing-notice-router-unreachable = I2P রাউটার সাড়া দিচ্ছে না।
routing-notice-sam-refused = ওই পোর্ট I2P রাউটার নয়।
routing-notice-sam-too-old = I2P রাউটার Vector-এর জন্য খুব পুরোনো।
routing-notice-sam-auth-required = I2P রাউটার পাসওয়ার্ড চাইছে।
routing-notice-sam-auth-failed = I2P রাউটার পাসওয়ার্ড প্রত্যাখ্যান করেছে।
routing-notice-session-failed = I2P রাউটার সেশন খুলতে পারেনি।
routing-notice-session-lost = I2P-তে পুনরায় সংযুক্ত হচ্ছে।
routing-notice-tor-failed = Tor সংযুক্ত হতে পারেনি।
routing-notice-not-starting = { $network } চালু হচ্ছে না।
routing-notice-unnamed-not-starting = নেটওয়ার্ক চালু হচ্ছে না।
routing-notice-stranded = শুধু I2P চালু আছে কিন্তু আপনার কোনো রিলে I2P-তে নেই।
routing-notice-no-outproxy = এখন কোনো আউটপ্রক্সিতে পৌঁছানো যাচ্ছে না।

routing-new-address-toast = নতুন I2P ঠিকানা ব্যবহার হচ্ছে।
routing-port-auto = স্বয়ংক্রিয়
routing-i2p-only-ask = শুধু I2P চালু করবেন?
routing-i2p-only-ask-text = আপনার কোনো রিলে I2P-তে নেই। তবুও শুধু I2P চালু করবেন?
routing-i2p-only-ask-confirm = চালু করুন
routing-outproxy-remove-ask = { $name } সরাবেন?
routing-outproxy-remove-text = Vector এই আউটপ্রক্সি ব্যবহার বন্ধ করবে।
routing-outproxies-reset-ask = অন্তর্নির্মিত আউটপ্রক্সি ব্যবহার করবেন?
routing-outproxies-reset-own = আপনার নিজের আউটপ্রক্সি সরে যায়।
routing-outproxies-reset-order = অন্তর্নির্মিত ক্রম ফিরে আসে।
routing-address-copied = ঠিকানা কপি হয়েছে
routing-no-router = পোর্ট { $port }-এ কোনো I2P রাউটার সাড়া দেয়নি।
routing-switch-i2p-ask = I2P-তে যাবেন?
routing-switch-i2p-text = { $reason } তবুও যাবেন?
routing-switch = যান
routing-keep-realtime-ask = আপনার মিনি অ্যাপ সেশন রাখবেন?
routing-keep-realtime-text = এটি { $network }-এর বাইরে সরাসরি সংযুক্ত হয়।
routing-keep-realtime-end = সবকিছু { $network }-এ রাখতে এটি শেষ করুন।
routing-keep = রাখুন
routing-end = শেষ করুন
routing-bridges-add-apply = ব্রিজ লাইন যোগ করুন, তারপর প্রয়োগ করুন।
routing-bridges-add-save = ব্রিজ লাইন যোগ করুন, তারপর সংরক্ষণ করুন।
routing-bridges-enabling = ব্রিজ চালু হচ্ছে, পুনরায় সংযুক্ত হচ্ছে…
routing-bridges-disabling = ব্রিজ বন্ধ হচ্ছে, পুনরায় সংযুক্ত হচ্ছে…
routing-bridges-applying = প্রয়োগ করে পুনরায় সংযুক্ত হচ্ছে…
routing-bridges-saving = সংরক্ষণ হচ্ছে…
routing-bridges-enabled = ব্রিজ চালু হয়েছে। Tor পুনরায় সংযুক্ত হয়েছে।
routing-bridges-disabled = ব্রিজ বন্ধ হয়েছে। Tor সরাসরি পুনরায় সংযুক্ত হয়েছে।
routing-bridges-on = ব্রিজ চালু। Tor সেগুলোর মাধ্যমে সংযুক্ত হবে।
routing-bridges-off = ব্রিজ বন্ধ। Tor সরাসরি সংযুক্ত হবে।
routing-bridges-saved = ব্রিজ সংরক্ষিত হয়েছে। Tor সেগুলো ব্যবহার করবে।
routing-bridges-applied = ব্রিজ প্রয়োগ হয়েছে। Tor পুনরায় সংযুক্ত হয়েছে।
routing-port-range = ১ থেকে ৬৫৫৩৫-এর মধ্যে একটি পোর্ট দিন।

routing-pref-not-loaded = নেটওয়ার্কের পছন্দ লোড হয়নি।
routing-change-before-login = নেটওয়ার্ক শুধু সাইন ইনের আগে এখানে বদলানো যায়।
routing-finish-signer = আগে সাইনার সংযোগ শেষ বা বাতিল করুন।
routing-end-call = নেটওয়ার্ক বদলাতে কল শেষ করুন।
routing-save-failed = নেটওয়ার্কের পছন্দ সংরক্ষণ করা যায়নি। Vector পুনরায় চালু না হওয়া পর্যন্ত এটি প্রযোজ্য থাকবে।
routing-alias-needs-network = এই ঠিকানা যাচাই করতে Tor বা I2P ব্যবহার করুন।
routing-alias-own-relays = Vector এগুলো শুধু আপনার নিজের রিলের জন্য খোঁজে।
routing-tor-before-login = Tor শুধু সাইন ইনের আগে এখানে বদলানো যায়।
routing-circuit-timeout = সার্কিট তৈরি/পড়তে সময় শেষ (২০ সেকেন্ড)
