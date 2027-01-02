### bn: machine-drafted, awaiting review by native speakers.
voice-mute-for-me = শুধু আমার জন্য মিউট
voice-unmute-for-me = আমার জন্য আনমিউট
voice-volume = ভলিউম
voice-server-mute = সবার জন্য মিউট
voice-server-unmute = সবার জন্য আনমিউট
voice-server-deafen = কলে সাউন্ড বন্ধ করুন
voice-server-undeafen = কলে সাউন্ড চালু করুন
voice-move-to = এখানে সরান: { $channel }
voice-disconnect = কল থেকে বের করুন
voice-sharing-their-screen = স্ক্রিন শেয়ার করছেন
voice-camera-on = ক্যামেরা চালু
voice-muted = মিউট
voice-muted-by-mod = মডারেটর মিউট করেছেন
voice-deafened = সাউন্ড বন্ধ
voice-deafened-by-mod = মডারেটর সাউন্ড বন্ধ করেছেন
voice-live = লাইভ
voice-you = আপনি
voice-stage-compact = শুধু মুখগুলো দেখান
voice-stage-minimise = এক সারিতে গুটিয়ে নিন
voice-stage-expand = পুরো কল দেখান
voice-note-elsewhere = অন্য অ্যাপ
voice-note-connecting = সংযুক্ত হচ্ছে
voice-elsewhere-tip = অন্য অ্যাপ থেকে এই কলে আছেন: আপনারা একে অন্যের কথা শুনতে পাবেন না
voice-path-direct = { $ms } ms, প্যাকেট লস { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, সরাসরি
voice-path-relay = { $ms } ms, প্যাকেট লস { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, রিলে দিয়ে
voice-path-usual-direct = { $ms } ms (সাধারণত { $usual } ms), প্যাকেট লস { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, সরাসরি
voice-path-usual-relay = { $ms } ms (সাধারণত { $usual } ms), প্যাকেট লস { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, রিলে দিয়ে
voice-link-loss = প্যাকেট লস { $percent }%
voice-hide-their-screen = স্ক্রিন লুকান
voice-show-their-screen = স্ক্রিন দেখান
voice-mute-key = মিউট ({ $key })
voice-unmute-key = আনমিউট ({ $key })
voice-deafen-key = সাউন্ড বন্ধ ({ $key })
voice-undeafen-key = সাউন্ড চালু ({ $key })
voice-camera-turn-off = ক্যামেরা বন্ধ করুন
voice-camera-turn-on = ক্যামেরা চালু করুন
voice-screen-stop = স্ক্রিন শেয়ার বন্ধ করুন
voice-screen-share = স্ক্রিন শেয়ার করুন
voice-leave = কল থেকে বেরিয়ে যান
voice-join = ভয়েসে যোগ দিন
voice-joining = যোগ দেওয়া হচ্ছে…
voice-your-screen = আপনার স্ক্রিন
voice-their-screen = { $name }-এর স্ক্রিন
voice-smaller = ছোট করুন
voice-bigger = বড় করুন
voice-hide = লুকান
voice-nobody = এখনও এখানে কেউ নেই
voice-in-call = { $count ->
    [one] কলে { $count } জন
   *[other] কলে { $count } জন
}
voice-sharing = স্ক্রিন শেয়ার করছেন
voice-sharing-watched = { $count ->
    [one] স্ক্রিন শেয়ার করছেন · { $count } জন দেখছেন
   *[other] স্ক্রিন শেয়ার করছেন · { $count } জন দেখছেন
}
voice-no-mic = মাইক্রোফোনের অনুমতি নেই: অন্যরা আপনার কথা শুনতে পাবেন না
voice-unstable = আপনার সংযোগে সমস্যা হচ্ছে
voice-unstable-tip = বেশির ভাগ সংযোগ ধীর, বা মাঝেমধ্যে ডেটা হারাচ্ছে
voice-no-audio = অডিও ছাড়া
voice-waiting = অন্যদের অপেক্ষায় · { $time }
voice-in-call-time = { $count ->
    [one] কলে { $count } জন · { $time }
   *[other] কলে { $count } জন · { $time }
}
voice-fallback-name = ভয়েস
voice-here-you = আপনি এখানে ভয়েস কলে আছেন
voice-here-someone = কেউ একজন ভয়েস কলে আছেন
voice-restore = চ্যানেলে ফিরুন (Esc)
