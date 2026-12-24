### bn: machine-drafted, awaiting review by native speakers.

routing-standard = সাধারণ
routing-in-use = ব্যবহার হচ্ছে
routing-choose = Vector কীভাবে সংযুক্ত হবে, বেছে নিন।
routing-missing = Vector-এর এই সংস্করণে { $network } নেই।
routing-direct-note = রিলে ও সার্ভারের সাথে সরাসরি সংযুক্ত হয়।
routing-connected = সংযুক্ত।
routing-bootstrapping-at = চালু হচ্ছে… { $percent }%
routing-bootstrapping = চালু হচ্ছে…
routing-failed = চালু করা যায়নি।
routing-starting = চালু হচ্ছে…
routing-connected-inside = শুধু I2P-এর ভেতরে সংযুক্ত।
routing-finding-router = আপনার রাউটার খোঁজা হচ্ছে…
routing-building-tunnels = টানেল তৈরি হচ্ছে…
routing-not-in-use = ব্যবহার হচ্ছে না।
routing-held-call = নেটওয়ার্ক বদলাতে কল শেষ করুন।
routing-held-tor = Tor সংযুক্ত হওয়া পর্যন্ত অপেক্ষা করুন।
routing-retrying-in = { $seconds } সেকেন্ড পরে আবার চেষ্টা হবে।
routing-retry-now = এখনই আবার চেষ্টা করুন
routing-retry = আবার চেষ্টা করুন
routing-choose-title = নেটওয়ার্ক বেছে নিন
routing-tor-title = সবকিছু Tor দিয়ে পাঠান
routing-direct-title = সরাসরি সংযোগ
routing-route-through = সবকিছু { $network } দিয়ে পাঠান
routing-spoken-connected = { $network } সংযুক্ত।
routing-spoken-failed = { $network } চালু করা যায়নি।
routing-spoken-connecting = { $network } সংযুক্ত হচ্ছে।
routing-visit-tor = torproject.org-এ যান
routing-use = { $network } ব্যবহার করুন

routing-tor-external = চালু থাকা Tor ব্যবহার করুন
routing-save = সেভ করুন
routing-find = খুঁজুন
routing-port = পোর্ট
routing-found-tor-browser = { $port } পোর্টে Tor Browser পাওয়া গেছে।
routing-found-tor = { $port } পোর্টে Tor পাওয়া গেছে।
routing-no-tor = Tor পাওয়া যায়নি। Tor Browser খুলুন বা tor চালু করুন।
routing-bridges = ব্রিজ ব্যবহার করুন
routing-multi-circuit = আলাদা আলাদা সার্কিট
routing-bridges-none = কোনো ব্রিজ যোগ করা নেই।
routing-bridges-count = { $count ->
    [one] { $count }টি ব্রিজ যোগ করা আছে
   *[other] { $count }টি ব্রিজ যোগ করা আছে
}
routing-obfs4-missing = obfs4 ব্রিজের জন্য obfs4proxy ইনস্টল থাকতে হবে। তার আগে সেভ করা যাবে না।
routing-bridges-hint = প্রতি লাইনে একটি করে ব্রিজ দিন। obfs4 সবচেয়ে ভালো (DPI এড়াতে পারে)। প্রাইভেট ব্রিজ হলে সাধারণ IP:port fingerprint দিলেও চলবে।
routing-bridges-get = ব্রিজ পাবেন bridges.torproject.org-এ।
routing-apply-reconnect = প্রয়োগ করে আবার সংযুক্ত হোন
routing-circuit-new-tip = নতুন সার্কিট তৈরি করুন
routing-circuit-new = নতুন
routing-circuits = সার্কিট
routing-circuit-active = চালু সার্কিট
routing-circuits-external = সার্কিটগুলো ওই Tor নিজেই তৈরি করে। “নতুন” চাপলে প্রতিটি সার্ভার নতুন সার্কিট পায়।
routing-circuits-active = { $count ->
    [one] চালু সার্কিট
   *[other] চালু সার্কিট
}
routing-circuits-across = { $hosts ->
    [one] { $hosts }টি সার্ভারের জন্য। কোনটির সার্কিট কী, তা তার তথ্যে দেখা যাবে।
   *[other] { $hosts }টি রিলে ও সার্ভারের জন্য। কোনটির সার্কিট কী, তা তার তথ্যে দেখা যাবে।
}
routing-circuit-building = সার্কিট তৈরি হচ্ছে…
routing-circuit-failed = হয়নি: { $error }
routing-circuit-none = কোনো সার্কিট চালু নেই।
routing-hop-guard = গার্ড
routing-hop-middle = মিডল
routing-hop-exit = এক্সিট
routing-hop-onion = Onion
routing-hop-rendezvous = রঁদেভু পয়েন্ট
routing-hop-bridge = { $position } · ব্রিজ

routing-connection = সংযোগ
routing-test = পরীক্ষা করুন
routing-router = রাউটার
routing-signs-in-as = { $user } নামে সাইন ইন করে।
routing-remove = সরান
routing-sam-password = SAM পাসওয়ার্ড
routing-username = ইউজারনেম
routing-password = পাসওয়ার্ড
routing-add-sam-password = SAM পাসওয়ার্ড যোগ করুন
routing-address = ঠিকানা
routing-address-account = আপনার রিলে
routing-address-shared = অন্যান্য সার্ভার
routing-new-address = নতুন ঠিকানা
routing-renew = নতুন নিন
routing-i2p-only = শুধু I2P
routing-stranded = আপনার কোনো রিলে I2P-তে নেই।
routing-open-network = সাধারণ ইন্টারনেট
routing-only-note = শুধু I2P-এর সার্ভার আর আপনার যোগ করা I2P ঠিকানা।
routing-outproxies = আউটপ্রক্সি
routing-reset = রিসেট
routing-move-up = উপরে সরান
routing-move-down = নিচে সরান
routing-stale = শেষ জানা অবস্থা। I2P এখন সংযুক্ত নেই।
routing-on = চালু
routing-off = বন্ধ
routing-name = নাম
routing-add-outproxy = আউটপ্রক্সি যোগ করুন
routing-outproxies-max = সর্বোচ্চ { $count }টি আউটপ্রক্সি যোগ করতে পারবেন।
routing-foot = i2pd বা Java I2P-তে SAM চালু থাকলে কাজ করে।
routing-health-untried = এখনও চেষ্টা হয়নি
routing-health-resting = { $minutes } মিনিট বিরতি
routing-health-failing = কাজ করছে না
routing-health-ok = ঠিক আছে
routing-health-ok-except = ঠিক আছে, তবে { $ports } পোর্ট বাদে
routing-health-refuses = { $ports } পোর্ট নেয় না
routing-health-unreached = এখনও পৌঁছানো যায়নি

routing-notice-router-unreachable = I2P রাউটার সাড়া দিচ্ছে না।
routing-notice-sam-refused = ওই পোর্টে I2P রাউটার নেই।
routing-notice-sam-too-old = I2P রাউটারের সংস্করণ অনেক পুরোনো, Vector-এ চলবে না।
routing-notice-sam-auth-required = I2P রাউটার পাসওয়ার্ড চাইছে।
routing-notice-sam-auth-failed = I2P রাউটার পাসওয়ার্ডটি নেয়নি।
routing-notice-session-failed = I2P রাউটার সেশন চালু করতে পারেনি।
routing-notice-session-lost = I2P-তে আবার সংযুক্ত হচ্ছে।
routing-notice-tor-failed = Tor সংযুক্ত হতে পারেনি।
routing-notice-not-starting = { $network } চালু হচ্ছে না।
routing-notice-unnamed-not-starting = নেটওয়ার্ক চালু হচ্ছে না।
routing-notice-stranded = শুধু I2P চালু আছে, কিন্তু আপনার কোনো রিলে I2P-তে নেই।
routing-notice-no-outproxy = এই মুহূর্তে কোনো আউটপ্রক্সিতে পৌঁছানো যাচ্ছে না।

routing-new-address-toast = নতুন I2P ঠিকানা ব্যবহার হচ্ছে।
routing-port-auto = অটো
routing-i2p-only-ask = শুধু I2P চালু করবেন?
routing-i2p-only-ask-text = আপনার কোনো রিলে I2P-তে নেই। তবুও শুধু I2P চালু করবেন?
routing-i2p-only-ask-confirm = চালু করুন
routing-outproxy-remove-ask = { $name } সরাবেন?
routing-outproxy-remove-text = Vector আর এই আউটপ্রক্সি ব্যবহার করবে না।
routing-outproxies-reset-ask = Vector-এর দেওয়া আউটপ্রক্সি ব্যবহার করবেন?
routing-outproxies-reset-own = আপনার যোগ করা আউটপ্রক্সিগুলো সরে যাবে।
routing-outproxies-reset-order = আগের ক্রম ফিরে আসবে।
routing-address-copied = ঠিকানা কপি হয়েছে
routing-no-router = { $port } পোর্টে কোনো I2P রাউটার সাড়া দেয়নি।
routing-switch-i2p-ask = I2P-তে যাবেন?
routing-switch-i2p-text = { $reason } তবুও যাবেন?
routing-switch = যান
routing-keep-realtime-ask = মিনি অ্যাপটি চালু রাখবেন?
routing-keep-realtime-text = এটি { $network }-এর বাইরে, সরাসরি সংযুক্ত হয়।
routing-keep-realtime-end = সবকিছু { $network }-এর ভেতরে রাখতে চাইলে এটি বন্ধ করুন।
routing-keep = চালু রাখুন
routing-end = বন্ধ করুন
routing-bridges-add-apply = ব্রিজের লাইনগুলো দিয়ে প্রয়োগ করুন।
routing-bridges-add-save = ব্রিজের লাইনগুলো দিয়ে সেভ করুন।
routing-bridges-enabling = ব্রিজ চালু করে আবার সংযুক্ত হচ্ছে…
routing-bridges-disabling = ব্রিজ বন্ধ করে আবার সংযুক্ত হচ্ছে…
routing-bridges-applying = প্রয়োগ করে আবার সংযুক্ত হচ্ছে…
routing-bridges-saving = সেভ হচ্ছে…
routing-bridges-enabled = ব্রিজ চালু হয়েছে। Tor আবার সংযুক্ত।
routing-bridges-disabled = ব্রিজ বন্ধ হয়েছে। Tor আবার সরাসরি সংযুক্ত।
routing-bridges-on = ব্রিজ চালু। Tor ব্রিজ দিয়ে সংযুক্ত হবে।
routing-bridges-off = ব্রিজ বন্ধ। Tor সরাসরি সংযুক্ত হবে।
routing-bridges-saved = ব্রিজ সেভ হয়েছে। Tor এগুলো ব্যবহার করবে।
routing-bridges-applied = ব্রিজ প্রয়োগ হয়েছে। Tor আবার সংযুক্ত।
routing-port-range = 1 থেকে 65535-এর মধ্যে একটি পোর্ট দিন।

routing-pref-not-loaded = নেটওয়ার্কের সেটিং এখনও লোড হয়নি।
routing-change-before-login = এখান থেকে নেটওয়ার্ক শুধু সাইন ইনের আগে বদলানো যায়।
routing-finish-signer = আগে সাইনারের সংযোগ শেষ করুন বা বাতিল করুন।
routing-end-call = নেটওয়ার্ক বদলাতে কল শেষ করুন।
routing-save-failed = নেটওয়ার্কের সেটিং সেভ করা যায়নি। Vector রিস্টার্ট করা পর্যন্ত এটি চালু থাকবে।
routing-alias-needs-network = এই ঠিকানা যাচাই করতে Tor বা I2P ব্যবহার করুন।
routing-alias-own-relays = Vector শুধু আপনার নিজের রিলের জন্যই এগুলো খোঁজে।
routing-tor-before-login = এখান থেকে Tor শুধু সাইন ইনের আগে চালু বা বন্ধ করা যায়।
routing-circuit-timeout = ২০ সেকেন্ডেও সার্কিট তৈরি হয়নি বা পড়া যায়নি
