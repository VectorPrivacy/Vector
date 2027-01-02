### bn: machine-drafted, awaiting review by native speakers.

audit-family-all = সব ধরনের কাজ
audit-family-community = কমিউনিটি
audit-family-roles = রোল
audit-family-members = সদস্য
audit-family-channels = চ্যানেল
audit-family-messages = মেসেজ
audit-family-voice = ভয়েস

audit-someone = কেউ একজন
audit-deleted-role = মুছে ফেলা একটি রোল
audit-private-channel = একটি প্রাইভেট চ্যানেল
audit-unknown-category = একটি ক্যাটাগরি
audit-permission-unknown = অনুমতি { $bit }

audit-community-create = { $actor } কমিউনিটি তৈরি করেছেন
audit-community-update = { $actor } কমিউনিটির তথ্য আপডেট করেছেন
audit-roles-activate = { $actor } কমিউনিটিতে নতুন রোল সিস্টেম চালু করেছেন
audit-everyone-update = { $actor } { $role } রোলের অনুমতি বদলেছেন
audit-role-create = { $actor } { $role } রোল তৈরি করেছেন
audit-role-update = { $actor } { $role } রোল আপডেট করেছেন
audit-role-delete = { $actor } { $role } রোল মুছে ফেলেছেন
audit-member-role-give = { $actor } { $member }-কে { $role } রোল দিয়েছেন
audit-member-role-take = { $actor } { $member }-এর { $role } রোল সরিয়ে নিয়েছেন
audit-member-roles-update = { $actor } { $member }-এর রোল বদলেছেন
audit-member-ban = { $actor } { $member }-কে ব্যান করেছেন
audit-member-unban = { $actor } { $member }-এর ব্যান তুলে নিয়েছেন
audit-banlist-update = { $actor } ব্যান তালিকা আপডেট করেছেন
audit-member-kick = { $actor } { $member }-কে বের করে দিয়েছেন
audit-member-timeout = { $actor } { $member }-কে টাইমআউট দিয়েছেন
audit-member-timeout-until = { $actor } { $member }-কে { $until } পর্যন্ত টাইমআউট দিয়েছেন
audit-member-timeout-remove = { $actor } { $member }-এর টাইমআউট তুলে নিয়েছেন
audit-nick-set-own = { $actor } নিজের ডাকনাম দিয়েছেন { $nick }
audit-nick-set = { $actor } { $member }-এর ডাকনাম দিয়েছেন { $nick }
audit-nick-remove-own = { $actor } নিজের ডাকনাম সরিয়েছেন
audit-nick-remove = { $actor } { $member }-এর ডাকনাম সরিয়েছেন
audit-channel-create = { $actor } { $channel } চ্যানেল তৈরি করেছেন
audit-channel-create-private = { $actor } { $channel } প্রাইভেট চ্যানেল তৈরি করেছেন
audit-channel-create-voice = { $actor } { $channel } ভয়েস চ্যানেল তৈরি করেছেন
audit-channel-create-private-voice = { $actor } { $channel } প্রাইভেট ভয়েস চ্যানেল তৈরি করেছেন
audit-channel-update = { $actor } { $channel } আপডেট করেছেন
audit-channel-delete = { $actor } { $channel } চ্যানেল মুছে ফেলেছেন
audit-category-create = { $actor } { $category } ক্যাটাগরি তৈরি করেছেন
audit-category-update = { $actor } { $category } ক্যাটাগরি আপডেট করেছেন
audit-category-delete = { $actor } { $category } ক্যাটাগরি মুছে ফেলেছেন
audit-overwrite-create = { $actor } { $target }-এর জন্য অনুমতি সেট করেছেন: { $channel }
audit-overwrite-update = { $actor } { $target }-এর অনুমতি বদলেছেন: { $channel }
audit-overwrite-delete = { $actor } { $target }-এর আলাদা অনুমতি তুলে দিয়েছেন: { $channel }
audit-channel-sync = { $actor } { $channel } চ্যানেলকে { $category } ক্যাটাগরির সাথে সিঙ্ক করেছেন
audit-channel-unsync = { $actor } { $channel } চ্যানেলের সাথে তার ক্যাটাগরির সিঙ্ক বন্ধ করেছেন
audit-message-pin = { $actor } { $channel } চ্যানেলে { $author }-এর একটি মেসেজ পিন করেছেন
audit-message-unpin = { $actor } { $channel } চ্যানেলে { $author }-এর একটি মেসেজের পিন সরিয়েছেন
audit-pins-update = { $actor } { $channel } চ্যানেলের পিন করা মেসেজ বদলেছেন
audit-message-delete = { $actor } { $channel } চ্যানেলে { $author }-এর একটি মেসেজ মুছে ফেলেছেন
audit-invite-create = { $count ->
    [one] { $actor } একটি আমন্ত্রণ লিংক তৈরি করেছেন
   *[other] { $actor } { $count }টি আমন্ত্রণ লিংক তৈরি করেছেন
}
audit-invite-delete = { $count ->
    [one] { $actor } একটি আমন্ত্রণ লিংক বাতিল করেছেন
   *[other] { $actor } { $count }টি আমন্ত্রণ লিংক বাতিল করেছেন
}
audit-keys-lockdown = { $actor } কমিউনিটিতে লকডাউন দিয়ে সব এনক্রিপশন কি বদলে দিয়েছেন
audit-keys-rotate = { $actor } কমিউনিটির সব এনক্রিপশন কি বদলেছেন
audit-voice-mute = { $actor } { $channel } চ্যানেলে { $member }-কে মিউট করেছেন
audit-voice-unmute = { $actor } { $channel } চ্যানেলে { $member }-কে আনমিউট করেছেন
audit-voice-deafen = { $actor } { $channel } চ্যানেলে { $member }-এর সাউন্ড বন্ধ করেছেন
audit-voice-undeafen = { $actor } { $channel } চ্যানেলে { $member }-এর সাউন্ড আবার চালু করেছেন
audit-voice-move = { $actor } { $member }-কে { $channel } চ্যানেলে নিয়ে গেছেন
audit-voice-disconnect = { $actor } { $member }-কে { $channel } চ্যানেলের কল থেকে সরিয়ে দিয়েছেন
audit-unknown = { $actor } একটি পরিবর্তন করেছেন

audit-view-chat = টেক্সট
audit-view-voice = ভয়েস
audit-view-forum = ফোরাম
audit-colour-none = নেই
audit-detail-rename = নাম: { $old } → { $new }
audit-detail-name = নাম: { $new }
audit-detail-description = বিবরণ বদলেছেন
audit-detail-description-removed = বিবরণ সরিয়েছেন
audit-detail-topic = টপিক: { $topic }
audit-detail-topic-removed = টপিক সরিয়েছেন
audit-detail-icon-added = আইকন যোগ করেছেন
audit-detail-icon-removed = আইকন সরিয়েছেন
audit-detail-icon-changed = আইকন বদলেছেন
audit-detail-banner-added = ব্যানার যোগ করেছেন
audit-detail-banner-removed = ব্যানার সরিয়েছেন
audit-detail-banner-changed = ব্যানার বদলেছেন
audit-detail-landing = নতুন সদস্যরা শুরু করবেন { $channel } চ্যানেলে
audit-detail-landing-default = নতুন সদস্যরা শুরু করবেন ডিফল্ট চ্যানেলে
audit-detail-system-off = যোগ দেওয়া ও ছেড়ে যাওয়ার মেসেজ বন্ধ করেছেন
audit-detail-system = যোগ দেওয়া ও ছেড়ে যাওয়ার মেসেজ যাবে { $channel } চ্যানেলে
audit-detail-system-default = যোগ দেওয়া ও ছেড়ে যাওয়ার মেসেজ যাবে ডিফল্ট চ্যানেলে
audit-detail-relay-added = { $relay } রিলে যোগ করেছেন
audit-detail-relay-removed = { $relay } রিলে সরিয়েছেন
audit-detail-voice-relay-added = { $relay } ভয়েস রিলে যোগ করেছেন
audit-detail-voice-relay-removed = { $relay } ভয়েস রিলে সরিয়েছেন
audit-detail-recolour = রঙ: { $old } → { $new }
audit-detail-colour = রঙ: { $new }
audit-detail-permissions = অনুমতি: { $list }
audit-detail-granted = অনুমতি দিয়েছেন: { $list }
audit-detail-revoked = অনুমতি তুলে নিয়েছেন: { $list }
audit-detail-allowed = অনুমতি আছে: { $list }
audit-detail-unallowed = অনুমতি আর নেই: { $list }
audit-detail-denied = মানা: { $list }
audit-detail-undenied = আর মানা নেই: { $list }
audit-detail-position = তালিকায় জায়গা বদলেছেন
audit-detail-display = সদস্য তালিকায় আলাদা করে দেখানো হবে
audit-detail-display-off = সদস্য তালিকায় আর আলাদা করে দেখানো হবে না
audit-detail-mentionable = যে কেউ এই রোল মেনশন করতে পারবেন
audit-detail-mentionable-off = এখন আর সবাই এই রোল মেনশন করতে পারবেন না
audit-detail-view = ধরন: { $old } → { $new }
audit-detail-private = প্রাইভেট করেছেন
audit-detail-moved = { $category } ক্যাটাগরিতে সরিয়েছেন
audit-detail-uncategorised = ক্যাটাগরি থেকে বের করেছেন
audit-detail-role-added = { $role } যোগ করেছেন
audit-detail-role-removed = { $role } সরিয়েছেন
audit-detail-no-roles = কোনো রোল নেই
audit-detail-roles = রোল: { $roles }
audit-detail-renick = ডাকনাম: { $old } → { $new }
audit-detail-nick-removed = আগে ছিল { $old }
audit-detail-no-bans = কেউ ব্যান করা নেই
audit-detail-bans = ব্যান করা হয়েছে: { $members }
audit-detail-partial = কমিউনিটির এনক্রিপশন কি বদলানোর সময় এর আগের তথ্য ছোট করে ফেলা হয়েছিল, তাই এতে ঠিক কী বদলেছিল তা জানা নেই।

audit-just-now = এইমাত্র
audit-minutes-ago = { $count ->
    [one] এক মিনিট আগে
   *[other] { $count } মিনিট আগে
}
audit-today-at = আজ { $time }
audit-yesterday-at = গতকাল { $time }
