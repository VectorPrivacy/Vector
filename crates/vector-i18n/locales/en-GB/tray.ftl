### The icon Vector keeps in the system tray (the menu bar on macOS) and its menu.

# The icon's hover text and the menu's title.
tray-title = Vector
tray-open = Open Vector
tray-quit = Quit Vector
# A line in the tray menu. $count is how many messages are unread.
tray-unread = { $count ->
    [one] { $count } unread message
   *[other] { $count } unread messages
}
