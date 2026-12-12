### bn: machine-drafted, awaiting review by native speakers.

command-text-arg = রঙ করার জন্য বার্তা
command-message-arg = এর আগে কী বলবেন
command-rainbow = রংধনুর রঙে বার্তা পাঠান
command-gradient = বার্তার রঙ এক রঙ থেকে অন্য রঙে মিলিয়ে দিন
command-gradient-from = শুরুর রঙ: নাম বা #hex
command-gradient-to = শেষের রঙ: নাম বা #hex
command-colour = এক রঙে বার্তা পাঠান
command-colour-arg = রঙ: নাম বা #hex
command-time = এমন সময়, যা সবাই নিজের টাইম জোনে দেখে
command-time-arg = যেমন “friday 8pm” বা “in 2 hours”
command-face = বার্তায় { $face } যোগ করুন
command-coinflip = মুদ্রা টস করুন: হেড বা টেইল
command-coinflip-heads = 🪙 মুদ্রা টস: **হেড**
command-coinflip-tails = 🪙 মুদ্রা টস: **টেইল**

command-arg-too-long = "{ $name }" অনেক লম্বা (সর্বোচ্চ ১০২৪ অক্ষর)
command-arg-whole-number = "{ $name }" অবশ্যই পূর্ণসংখ্যা হতে হবে
command-arg-number = "{ $name }" অবশ্যই একটি সংখ্যা হতে হবে
command-arg-bool = "{ $name }" অবশ্যই true বা false হতে হবে
command-arg-user = "{ $name }" অবশ্যই একজন ব্যবহারকারী (npub) হতে হবে
command-arg-choice = "{ $name }" অবশ্যই এগুলোর একটি হতে হবে: { $choices }
command-arg-colour = "{ $name }" অবশ্যই একটি রঙের নাম বা #hex হতে হবে
command-arg-missing = প্রয়োজনীয় আর্গুমেন্ট "{ $name }" নেই
command-unclosed-quote = /{ $command }-এ উদ্ধৃতি চিহ্ন বন্ধ করা হয়নি
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count }টি বট লোড হচ্ছে…
   *[other] { $count }টি বট লোড হচ্ছে…
}
command-finding-bots = বট খোঁজা হচ্ছে…
command-recent = সম্প্রতি ব্যবহৃত
command-checking-updates = আপডেট খোঁজা হচ্ছে
command-using = <bot>{ $bot }</bot>-এর সাথে <b>{ $command }</b> ব্যবহার করা হচ্ছে
