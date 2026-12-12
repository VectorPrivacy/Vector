### A bot's buttons, menus and cards in messages.

## Pressing a bot's button

# Under a bot's message when it didn't answer a press, or answered that it failed.
bot-failed = This interaction failed
# Under a bot's message when the member pressed its buttons too quickly.
bot-rate-limited = Slow down: that was a lot of presses
# Under a bot's message whose button has since changed or gone.
bot-gone = That button isn't there any more

## A bot's private answer, shown only to the member who pressed

bot-only-you = Only you can see this
bot-dismiss = Dismiss message

## A bot's pictures, which load only through the media proxy or on request

# Placeholder over a bot's picture that hasn't loaded. $host is the website it comes from, like "example.com".
bot-load-picture = Load picture from { $host }
# Tooltip on a bot's link button. $url is the address it opens.
bot-link = Opens { $url }

## A bot's form, which it opens when a button is pressed

bot-form-submit = Submit
bot-form-sending = Sending...
# In place of a form field this version of Vector can't show, like a file upload.
bot-form-unsupported = This field isn't supported here yet
# Lets a member open a bot's dropdown menu and pick from it, then send the picks.
bot-menu-done = Done

## A bot's private command, which only the member who ran it sees

# Above a bot's private answer: the command the member ran. <b> marks it; $command is what they typed, like "/roll 20", or a command picked from a menu, like "Count words".
bot-you-used = You used <b>{ $command }</b>
# While a bot works on a private command. $bot is the bot's name.
bot-thinking = { $bot } is thinking...
# Tooltip on the eye beside a bot's private command in the command list.
bot-command-private = Only you will see this command and its answer
# A submenu on a message's or a member's right-click menu that lists the commands bots offer for it.
bot-menu-apps = Apps
