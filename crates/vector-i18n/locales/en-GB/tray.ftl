### The icon Vector keeps in the system tray (the menu bar on macOS) and its menu.

# The icon's hover text and the menu's title.
tray-title = Vector
tray-open = Open Vector
# The same menu item while the window shows: it goes to the tray.
tray-hide = Hide Vector
tray-quit = Quit Vector
# A line in the tray menu. $count is how many messages are unread.
tray-unread = { $count ->
    [one] { $count } unread message
   *[other] { $count } unread messages
}

## Quitting, closing or shutting down while a community is moving to new relays.

# The operating system can show this while it waits to log out or shut down.
quit-held-reason = Moving a community to new relays
quit-held-title = A community is still moving
quit-held-text = Vector is moving a community to its new relays. If you quit now, the move is finished or undone the next time Vector opens, and members may miss older messages until then.
# Beside quit-held-anyway: go on running until the move is done.
quit-held-stay = Keep Open
quit-held-anyway = Quit Anyway
# Shown instead of installing an update, which would restart Vector.
quit-held-update = A community is still moving to its new relays. Update once it's finished.
