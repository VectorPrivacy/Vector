### The list of chats, and a chat row's right-click menu.

chats-archived = Archived Chats

## A chat row's menu

chats-mark-read = Mark as Read
chats-mark-unread = Mark as Unread
# Pins the chat to the top of the list.
chats-pin = Pin
chats-unpin = Unpin
chats-archive = Archive
chats-unarchive = Unarchive
chats-block = Block
chats-mark-all-read = Mark All as Read

## Toasts

chats-unarchived = Chat Unarchived
chats-archived-toast = Chat Archived
# The first time a chat is archived, saying where archived chats went.
chats-archived-hint = Chat Archived. Pull or scroll past the top of your chats to find it.

## A chat's preview line: its last message

# A chat with no messages yet: a DM, then a group (its member count when known, else nothing).
chats-preview-start = Start a conversation
chats-preview-empty = No messages yet
# $count: how many members the group has.
chats-preview-members = { $count ->
    [one] { $count } Member
   *[other] { $count } Members
}
chats-preview-file = Sent a file
chats-preview-sending = Sending...
chats-preview-payment = Sent a PIVX Payment
# $kind is a file type's name, like "Picture" or "PDF Document".
chats-preview-sent = Sent a { $kind }
# Stands in for a community invite link.
chats-preview-invite = Community Invite
# The last message was yours. $body is the preview, which may hold emoji and mentions.
chats-preview-mine = You: { $body }

## How long ago a chat was active, in its row: short forms

ago-now = Now
# $count is how many minutes.
ago-minutes = { $count }m
# $count is how many hours.
ago-hours = { $count }h
# $count is how many days.
ago-days = { $count }d
# $count is how many weeks.
ago-weeks = { $count }w
# $count is how many months.
ago-months = { $count }mo
# $count is how many years.
ago-years = { $count }y

## The left column on a wide window

rail-messages = Messages
rail-new-messages = New Messages
rail-communities = Communities
rail-create-community = Create Community
rail-expand = Expand the sidebar
rail-collapse-tip = Collapse the sidebar
rail-collapse = Collapse
rail-set-status = Set a Status
rail-switch-account = Switch account

## The chat list's header and tabs

chats-title = Chats
chats-new-tip = New Message or Community
chats-new-message = New Message
chats-new-community = New Community
chats-tab-messages = Messages
chats-tab-requests = Requests
chats-requests-empty = New people who message you show up here.
chats-get-started = Get Started
chats-get-started-text = Create your first private chat.

## The empty main pane

welcome-pick = Pick a conversation to get started
welcome-title = Welcome to Vector!
# <link> marks the words that open the public community.
welcome-text = Feel free to <link>join the public community</link> to learn more about Vector, discuss privacy, and make some new friends.
# Screen readers read this for the dot on Vector's taskbar button.
badge-unread = Unread messages
