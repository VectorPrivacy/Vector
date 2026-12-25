### bn: machine-drafted, awaiting review by native speakers.

command-text-arg = যে মেসেজ রঙিন হবে
command-message-arg = এর আগে কী লিখবেন
command-rainbow = রংধনুর রঙে মেসেজ পাঠান
command-gradient = মেসেজের রঙ ধীরে ধীরে এক রঙ থেকে আরেক রঙে বদলান
command-gradient-from = শুরুর রঙ: নাম বা #hex
command-gradient-to = শেষের রঙ: নাম বা #hex
command-colour = এক রঙে মেসেজ পাঠান
command-colour-arg = রঙ: নাম বা #hex
command-time = এমন একটি সময়, যা সবাই নিজের টাইম জোনে দেখবেন
command-time-arg = যেমন “friday 8pm” বা “in 2 hours”
command-face = মেসেজে { $face } যোগ করুন
command-coinflip = কয়েন টস করুন: হেড না টেল
command-coinflip-heads = 🪙 কয়েন টস: **হেড**
command-coinflip-tails = 🪙 কয়েন টস: **টেল**
command-translate = মেসেজ অনুবাদ করুন, তারপর পাঠানোর আগে এডিট করুন
command-translate-language = ভাষার নাম বা কোড, যেমন “ja” বা “German”
command-translate-text = যা অনুবাদ হবে
command-translate-unknown = /translate: Vector “{ $language }” ভাষায় অনুবাদ করতে পারে না

command-arg-too-long = “{ $name }” খুব লম্বা (সর্বোচ্চ ১০২৪ অক্ষর)
command-arg-whole-number = “{ $name }” পূর্ণ সংখ্যা হতে হবে
command-arg-number = “{ $name }” একটি সংখ্যা হতে হবে
command-arg-bool = “{ $name }” শুধু true বা false হতে পারে
command-arg-user = “{ $name }” একজন ব্যবহারকারীর npub হতে হবে
command-arg-choice = “{ $name }” এগুলোর একটি হতে হবে: { $choices }
command-arg-colour = “{ $name }” একটি রঙের নাম বা #hex হতে হবে
command-arg-missing = “{ $name }” দেওয়া হয়নি, এটি লাগবেই
command-unclosed-quote = /{ $command } কমান্ডে একটি উদ্ধৃতি চিহ্ন বন্ধ করা হয়নি
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count }টি বট লোড হচ্ছে…
   *[other] { $count }টি বট লোড হচ্ছে…
}
command-finding-bots = বট খোঁজা হচ্ছে…
command-recent = সম্প্রতি ব্যবহৃত
command-checking-updates = আপডেট খোঁজা হচ্ছে
command-using = <bot>{ $bot }</bot> বটের <b>{ $command }</b> ব্যবহার করছেন
