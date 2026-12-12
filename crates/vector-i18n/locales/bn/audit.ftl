### bn: machine-drafted, awaiting review by native speakers.

audit-family-all = সব কাজ
audit-family-community = কমিউনিটি
audit-family-roles = ভূমিকা
audit-family-members = সদস্য
audit-family-channels = চ্যানেল
audit-family-messages = বার্তা
audit-family-voice = ভয়েস

audit-someone = কেউ একজন
audit-deleted-role = মুছে ফেলা একটি ভূমিকা
audit-private-channel = একটি প্রাইভেট চ্যানেল
audit-unknown-category = একটি ক্যাটাগরি
audit-permission-unknown = অনুমতি { $bit }

audit-community-create = { $actor } কমিউনিটি তৈরি করেছেন
audit-community-update = { $actor } কমিউনিটি হালনাগাদ করেছেন
audit-roles-activate = { $actor } কমিউনিটিকে নতুন ভূমিকা ব্যবস্থায় নিয়ে গেছেন
audit-everyone-update = { $actor } { $role }-এর অনুমতি বদলেছেন
audit-role-create = { $actor } { $role } ভূমিকা তৈরি করেছেন
audit-role-update = { $actor } { $role } ভূমিকা হালনাগাদ করেছেন
audit-role-delete = { $actor } { $role } ভূমিকা মুছে ফেলেছেন
audit-member-role-give = { $actor } { $member }-কে { $role } ভূমিকা দিয়েছেন
audit-member-role-take = { $actor } { $member }-এর কাছ থেকে { $role } সরিয়ে নিয়েছেন
audit-member-roles-update = { $actor } { $member }-এর ভূমিকা বদলেছেন
audit-member-ban = { $actor } { $member }-কে নিষিদ্ধ করেছেন
audit-member-unban = { $actor } { $member }-এর নিষেধাজ্ঞা তুলে নিয়েছেন
audit-banlist-update = { $actor } নিষিদ্ধ তালিকা হালনাগাদ করেছেন
audit-member-kick = { $actor } { $member }-কে বের করে দিয়েছেন
audit-member-timeout = { $actor } { $member }-কে সাময়িক নিষেধাজ্ঞায় রেখেছেন
audit-member-timeout-until = { $actor } { $member }-কে { $until } পর্যন্ত সাময়িক নিষেধাজ্ঞায় রেখেছেন
audit-member-timeout-remove = { $actor } { $member }-এর সাময়িক নিষেধাজ্ঞা তুলে নিয়েছেন
audit-nick-set-own = { $actor } নিজের ডাকনাম { $nick } করেছেন
audit-nick-set = { $actor } { $member }-এর ডাকনাম { $nick } করেছেন
audit-nick-remove-own = { $actor } নিজের ডাকনাম সরিয়েছেন
audit-nick-remove = { $actor } { $member }-এর ডাকনাম সরিয়েছেন
audit-channel-create = { $actor } { $channel } চ্যানেল তৈরি করেছেন
audit-channel-create-private = { $actor } { $channel } প্রাইভেট চ্যানেল তৈরি করেছেন
audit-channel-create-voice = { $actor } { $channel } ভয়েস চ্যানেল তৈরি করেছেন
audit-channel-create-private-voice = { $actor } { $channel } প্রাইভেট ভয়েস চ্যানেল তৈরি করেছেন
audit-channel-update = { $actor } { $channel } হালনাগাদ করেছেন
audit-channel-delete = { $actor } { $channel } চ্যানেল মুছে ফেলেছেন
audit-category-create = { $actor } { $category } ক্যাটাগরি তৈরি করেছেন
audit-category-update = { $actor } { $category } ক্যাটাগরি হালনাগাদ করেছেন
audit-category-delete = { $actor } { $category } ক্যাটাগরি মুছে ফেলেছেন
audit-overwrite-create = { $actor } { $channel }-এ { $target }-এর জন্য অনুমতি ঠিক করেছেন
audit-overwrite-update = { $actor } { $channel }-এ { $target }-এর অনুমতি বদলেছেন
audit-overwrite-delete = { $actor } { $channel }-এ { $target }-এর অনুমতি মুছে দিয়েছেন
audit-channel-sync = { $actor } { $channel }-কে { $category }-এর সাথে সিঙ্ক করেছেন
audit-channel-unsync = { $actor } { $channel }-কে তার ক্যাটাগরির সাথে সিঙ্ক থেকে সরিয়েছেন
audit-message-pin = { $actor } { $channel }-এ { $author }-এর একটি বার্তা পিন করেছেন
audit-message-unpin = { $actor } { $channel }-এ { $author }-এর একটি বার্তা আনপিন করেছেন
audit-pins-update = { $actor } { $channel }-এর পিনগুলো বদলেছেন
audit-message-delete = { $actor } { $channel }-এ { $author }-এর একটি বার্তা মুছে ফেলেছেন
audit-invite-create = { $count ->
    [one] { $actor } একটি আমন্ত্রণ লিংক তৈরি করেছেন
   *[other] { $actor } { $count }টি আমন্ত্রণ লিংক তৈরি করেছেন
}
audit-invite-delete = { $count ->
    [one] { $actor } একটি আমন্ত্রণ লিংক বাতিল করেছেন
   *[other] { $actor } { $count }টি আমন্ত্রণ লিংক বাতিল করেছেন
}
audit-keys-lockdown = { $actor } কমিউনিটি লকডাউন করে কী-গুলো বদলেছেন
audit-keys-rotate = { $actor } কমিউনিটির কী-গুলো বদলেছেন
audit-voice-mute = { $actor } { $channel }-এ { $member }-কে মিউট করেছেন
audit-voice-unmute = { $actor } { $channel }-এ { $member }-কে আনমিউট করেছেন
audit-voice-deafen = { $actor } { $channel }-এ { $member }-কে ডেফেন (শব্দ বন্ধ) করেছেন
audit-voice-undeafen = { $actor } { $channel }-এ { $member }-এর ডেফেন (শব্দ বন্ধ) তুলে নিয়েছেন
audit-voice-move = { $actor } { $member }-কে { $channel }-এ সরিয়েছেন
audit-voice-disconnect = { $actor } { $channel } থেকে { $member }-কে বিচ্ছিন্ন করেছেন
audit-unknown = { $actor } একটি পরিবর্তন করেছেন

audit-view-chat = টেক্সট
audit-view-voice = ভয়েস
audit-view-forum = ফোরাম
audit-colour-none = নেই
audit-detail-rename = নাম: { $old } → { $new }
audit-detail-name = নাম: { $new }
audit-detail-description = বিবরণ বদলেছেন
audit-detail-description-removed = বিবরণ সরিয়েছেন
audit-detail-topic = বিষয়: { $topic }
audit-detail-topic-removed = বিষয় সরিয়েছেন
audit-detail-icon-added = আইকন যোগ করেছেন
audit-detail-icon-removed = আইকন সরিয়েছেন
audit-detail-icon-changed = আইকন বদলেছেন
audit-detail-banner-added = ব্যানার যোগ করেছেন
audit-detail-banner-removed = ব্যানার সরিয়েছেন
audit-detail-banner-changed = ব্যানার বদলেছেন
audit-detail-landing = নতুন সদস্যরা { $channel }-এ শুরু করবে
audit-detail-landing-default = নতুন সদস্যরা ডিফল্ট চ্যানেলে শুরু করবে
audit-detail-system-off = যোগ দেওয়া ও ছেড়ে যাওয়ার বার্তা বন্ধ করেছেন
audit-detail-system = যোগ দেওয়া ও ছেড়ে যাওয়ার বার্তা { $channel }-এ যাবে
audit-detail-system-default = যোগ দেওয়া ও ছেড়ে যাওয়ার বার্তা ডিফল্ট চ্যানেলে যাবে
audit-detail-relay-added = { $relay } রিলে যোগ করেছেন
audit-detail-relay-removed = { $relay } রিলে সরিয়েছেন
audit-detail-voice-relay-added = { $relay } ভয়েস রিলে যোগ করেছেন
audit-detail-voice-relay-removed = { $relay } ভয়েস রিলে সরিয়েছেন
audit-detail-recolour = রঙ: { $old } → { $new }
audit-detail-colour = রঙ: { $new }
audit-detail-permissions = অনুমতি: { $list }
audit-detail-granted = দেওয়া হয়েছে: { $list }
audit-detail-revoked = প্রত্যাহার করা হয়েছে: { $list }
audit-detail-allowed = অনুমোদিত: { $list }
audit-detail-unallowed = আর অনুমোদিত নয়: { $list }
audit-detail-denied = নিষিদ্ধ: { $list }
audit-detail-undenied = আর নিষিদ্ধ নয়: { $list }
audit-detail-position = তালিকায় সরিয়েছেন
audit-detail-display = সদস্য তালিকায় আলাদাভাবে দেখানো হয়
audit-detail-display-off = সদস্য তালিকায় আর আলাদাভাবে দেখানো হয় না
audit-detail-mentionable = যে কেউ মেনশন করতে পারবে
audit-detail-mentionable-off = সবাই আর মেনশন করতে পারবে না
audit-detail-view = ধরন: { $old } → { $new }
audit-detail-private = প্রাইভেট করেছেন
audit-detail-moved = { $category }-এ সরানো হয়েছে
audit-detail-uncategorised = ক্যাটাগরির বাইরে সরানো হয়েছে
audit-detail-role-added = { $role } যোগ করেছেন
audit-detail-role-removed = { $role } সরিয়েছেন
audit-detail-no-roles = কোনো ভূমিকা নেই
audit-detail-roles = ভূমিকা: { $roles }
audit-detail-renick = ডাকনাম: { $old } → { $new }
audit-detail-nick-removed = ছিল { $old }
audit-detail-no-bans = কেউ নিষিদ্ধ নয়
audit-detail-bans = নিষিদ্ধ: { $members }
audit-detail-partial = কমিউনিটির কী-গুলো বদলানোর সময় এর আগের তথ্য সংক্ষিপ্ত করা হয়েছিল, তাই এটি কী বদলেছে তা জানা নেই।

audit-just-now = এইমাত্র
audit-minutes-ago = { $count ->
    [one] এক মিনিট আগে
   *[other] { $count } মিনিট আগে
}
audit-today-at = আজ { $time }-এ
audit-yesterday-at = গতকাল { $time }-এ
