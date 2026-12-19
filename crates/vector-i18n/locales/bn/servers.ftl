### bn: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector সম্প্রতি এই সার্ভারে পৌঁছাতে পারেনি। সার্ভার আবার সাড়া না দেওয়া পর্যন্ত আপলোড অন্য সার্ভারে যাবে।
server-notice-maxed = এই সার্ভারের একটি সীমা পূর্ণ হয়ে গেছে। সীমা খালি না হওয়া পর্যন্ত আপলোড অন্য সার্ভারে যাবে।
server-notice-no-access = এই সার্ভার আপনার অ্যাকাউন্ট থেকে আপলোড নেবে না।
server-notice-disabled = বন্ধ — আপলোড এখানে যাবে না।
server-remove = সরান
server-add-failed = সার্ভার যোগ করা যায়নি
server-disable = বন্ধ করুন
server-enable = চালু করুন
server-latency = লেটেন্সি
server-upload = আপলোড
server-best = সেরা
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count }টি আপলোড
   *[other] { $count }টি আপলোড
}
server-speed-of-last = { $count ->
    [one] আপনার শেষ আপলোডের গতি
   *[other] আপনার শেষ { $count }টি আপলোডের গতি
}
server-meter-of = { $size }-এর মধ্যে
server-accepts-up-to = { $size } পর্যন্ত ফাইল নেয়।
server-no-access = অ্যাক্সেস নেই
server-member = সদস্য
server-your-plan = আপনার প্ল্যান
server-per-file = প্রতি ফাইল
server-storage = স্টোরেজ
server-files = { $count ->
    [one] { $count }টি ফাইল
   *[other] { $count }টি ফাইল
}
server-today = আজ
server-resets = UTC ০০:০০-এ রিসেট হয়
server-caps-title = আমরা যা জেনেছি
server-caps-blurb = এই সার্ভার জানায় না সে কী কী নেয়, তাই আপনি পাঠানোর সাথে সাথে Vector শিখে নেয়: প্রতিটি ধরনের সবচেয়ে বড় যে ফাইল সে নিয়েছে, এবং যে ধরন সে ফিরিয়ে দিয়েছে। আপলোড নিজে থেকেই সবচেয়ে উপযুক্ত সার্ভারে যায়।
server-caps-loading = লোড হচ্ছে…
server-caps-error = সক্ষমতার তথ্য লোড করা যায়নি।
server-caps-none = এখনও সক্ষমতার কোনো তথ্য নেই। আপনি ফাইল পাঠালে Vector প্রতিটি সার্ভারের ফাইলের ধরন ও আকারের সীমা শিখে নেয়।
server-caps-accepts = নেয়
server-caps-limited = আকারের সীমা আছে
server-caps-rejects = ফিরিয়ে দেয়
server-cap-encrypted = এনক্রিপ্টেড
    .tip = এনক্রিপ্টেড চ্যাট ডেটা দিয়ে পরীক্ষা করা হয়েছে
server-cap-public = পাবলিক
    .tip = পাবলিক আপলোড (অ্যাভাটার, ব্যানার ইত্যাদি) দিয়ে পরীক্ষা করা হয়েছে
server-cap-max = সর্বোচ্চ { $size }
server-cap-rejects-from = ≥ { $size } হলে ফিরিয়ে দেয়

server-exists = সার্ভার আগে থেকেই আছে
server-not-found = সার্ভার পাওয়া যায়নি
server-is-default = ডিফল্ট সার্ভারকে কাস্টম হিসেবে যোগ করা যায় না
