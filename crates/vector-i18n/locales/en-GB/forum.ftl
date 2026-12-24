### Forum Channels: a feed of titled posts, each with its own comments.

## The feed

# Button that starts a new post in a Forum.
forum-new-post = New Post
# The New Post button on a phone, where space is short.
forum-post-short = Post
# Button that opens the feed's sort order and layout choices.
forum-sort-view = Sort & View
# Header in the Sort & View menu, over the orders.
forum-sort-by = Sort By
# Sort choice: posts with the newest comments first.
forum-sort-active = Recently Active
# Sort choice: the newest posts first.
forum-sort-newest = Date Posted
# Header in the Sort & View menu, over the layouts.
forum-view-as = View As
# Layout choice: one post per row.
forum-layout-list = List
# Layout choice: a grid of cards led by each post's first picture.
forum-layout-gallery = Gallery
# Badge on a post with comments this account hasn't read.
forum-new-badge = New
# Header over the posts pinned in a Forum.
forum-pinned = Pinned
# Header over the rest of a Forum's posts.
forum-posts = Posts
# Shown in a Forum with nothing posted yet.
forum-empty = No posts yet. Start the first one.
# Shown while a Forum's older posts are still being fetched.
forum-loading = Loading posts…
# Under a post of mine that is still going out.
forum-sending = Sending…
# Under a post of mine that failed to go out.
forum-not-sent = Not sent
# Shown when the tag filter hides every post.
forum-empty-filtered = No posts carry these tags.
# Clears the tag filter over a Forum's posts.
forum-clear-filter = Clear
# A post's comment count. $count is the number of comments.
forum-comments = { $count ->
    [one] { $count } comment
   *[other] { $count } comments
}
# When a post last saw activity. $ago is a short time such as "5m" or "2d".
forum-active-ago = active { $ago }
# Marks a post no one but moderators can comment on.
forum-locked = Locked
# Marks a post with comments this account hasn't read.
forum-unread = New activity
# Tooltip on a moderated tag: only moderators apply it.
forum-moderated-tag = Moderators only

## A post's menu

forum-open = Open Post
forum-follow = Follow Post
forum-unfollow = Mute Post
forum-lock = Lock Post
forum-unlock = Unlock Post
forum-edit = Edit Title & Tags
forum-delete = Delete Post
# The channel menu item that shows a Forum as a plain chat timeline.
forum-view-chat = View as Chat
# The channel menu item that shows a Forum's posts again.
forum-view-feed = View as Forum
# Toast after following a post: its comments notify like mentions.
forum-followed = You'll be notified of new comments.
# Toast after muting a post.
forum-muted = Comments on this post won't notify you.

## A post's page

# The back arrow on a post's page, for screen readers.
forum-back = Back to posts
# Under a locked post, in place of the comment box. $name is who locked it.
forum-locked-by = Locked by { $name }
# Under a post that locked itself after going quiet.
forum-auto-locked = Locked after going quiet
# Under a post whose comments are closed to this account.
forum-comment-denied = You can't comment in this channel.
# When a post or comment was written today. $time is a clock time such as "15:37".
forum-today-at = Today at { $time }
# When a post or comment was written yesterday. $time is a clock time.
forum-yesterday-at = Yesterday at { $time }
# Beside the name of the post's own author, on their comments. Short for "original poster".
forum-op = OP
# A button that reveals deeply nested replies. $count is how many are hidden.
forum-more-replies = { $count ->
    [one] { $count } more reply
   *[other] { $count } more replies
}
# On a comment folded shut. $count is how many replies it hides.
forum-replies = { $count ->
    [one] { $count } reply
   *[other] { $count } replies
}
# After a hidden-replies button: how many of them are unread. $count is a number.
forum-new-replies = { $count ->
    [one] { $count } new
   *[other] { $count } new
}
# For screen readers: the line beside a comment's replies, which folds them away.
forum-collapse = Collapse replies
# For screen readers: a folded comment, which shows again.
forum-expand = Show comment
# A post with no comments yet.
forum-no-comments = No comments yet
# The divider between a post and its comments. $count is the number of comments.
forum-comment-count = { $count ->
    [one] { $count } Comment
   *[other] { $count } Comments
}
# A post in a chat timeline: opens its page with its comments.
forum-open-comments = { $count ->
    [0] Comment
    [one] { $count } comment
   *[other] { $count } comments
}
# Marks a post whose title or tags were changed.
forum-edited = edited

## Threads in text channels

# Starts, or opens, a thread under a message.
thread-reply = Reply in Thread
# Heading of one thread, and the chat menu item and button that list a channel's threads.
thread-title = Thread
thread-list = Threads
# The back arrow out of a thread or the thread list, for screen readers.
thread-back = Back to chat
# A channel's thread list with nothing in it.
thread-list-empty = No threads yet. Reply to any message in a thread to start one.
# Under a thread's heading. $channel is the channel's name.
thread-in-channel = in #{ $channel }

## Writing a post

# Heading of the New Post pane.
forum-compose-title = New Post
# Placeholder in a new post's title field.
forum-title-placeholder = Title
# How much room a title has left. $count is the number of bytes left.
forum-title-left = { $count ->
    [one] { $count } left
   *[other] { $count } left
}
# Label over the tags a post can carry.
forum-tags = Tags
# Under the tags when the Forum asks for one.
forum-tags-required = Pick at least one tag.
# Under the tags. $count is the most a post may carry.
forum-tags-max = Up to { $count } tags.
# Under a new post's title and tags: the message box below takes the body.
forum-compose-hint = Write the post below, then send it.
# Shown when sending a post with no title.
forum-title-needed = Give your post a title.
# Heading of the dialog that edits a post's title and tags.
forum-edit-heading = Edit Post
forum-saving = Saving...

## A Forum's settings

# Label over a Forum's tag list.
forum-settings-tags = Tags
# Under it. $count is how many tags a Forum may have.
forum-settings-tags-lede = Members label their posts with these. Up to { $count } tags.
forum-settings-add-tag = Add Tag
# Placeholder in a tag's name field.
forum-settings-tag-placeholder = Tag name
# Placeholder in a tag's emoji field.
forum-settings-emoji-placeholder = Emoji
# Toggles a tag that only moderators may apply.
forum-settings-moderated = Moderators only
# Removes a tag from a Forum.
forum-settings-remove-tag = Remove tag
forum-settings-require-tag = Require a tag
    .desc = Every new post carries at least one tag.
# Label over the default order of a Forum's posts.
forum-settings-sort = Default Sort Order
forum-settings-sort-active = Latest activity
forum-settings-sort-newest = Newest posts
# Label over the layout a Forum's posts open in.
forum-settings-layout = Default Layout
# Label over a Forum's auto-lock.
forum-settings-autolock = Lock After Inactivity
forum-settings-autolock-lede = A post nobody comments on for this long locks itself.
forum-settings-autolock-off = Off

## What the engine says about Forums

forum-core-post-tags-max = A post takes at most five tags.
forum-core-tag-unknown = That tag isn't one this forum has.
forum-core-forum-tags-max = A forum has at most twenty tags.
forum-core-tag-name = A tag needs a name of 1 to 32 bytes.
forum-core-autolock-max = Posts lock after a year of quiet at the latest.
forum-core-no-post = That post isn't here.
forum-core-no-message = That message isn't here.
forum-core-pick-tag = Pick a tag for your post.
forum-core-moderated-tag = Only moderators can apply that tag.
forum-core-locked = This post is locked.
forum-core-no-comment = That comment isn't here.
forum-core-nothing = Nothing to change.
forum-core-lock-moderators = Only moderators can lock a post.
forum-core-edit-denied = Only its author or a moderator can edit this post.
forum-core-title-needed = A post needs a title.
# $count is the most bytes a title may take.
forum-core-title-long = Titles are limited to { $count } bytes.
