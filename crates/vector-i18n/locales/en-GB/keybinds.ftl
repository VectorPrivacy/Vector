### Keyboard shortcuts: the Settings page, the cheat sheet, and each action's name.

## Settings

settings-page-keybinds = Keybinds
settings-page-controller = Controller Binds
settings-section-keybinds = Keyboard Shortcuts
    .keys = keyboard shortcuts keybinds hotkeys keys bind rebind shortcut discord cheat sheet

keys-hint = Click a shortcut, then press the keys you want. Esc cancels. Typing a letter anywhere in a chat also jumps to the message box.
keys-press = Press keys…
keys-search = Search shortcuts
keys-no-match = No shortcuts match.
keys-unbound = Not set
keys-clear = Remove shortcut
keys-reset = Restore default
keys-reset-all = Reset All to Default
keys-show-sheet = Show Cheat Sheet
keys-replace = Replace

# $action is what already uses the keys; $chord is the keys, such as Ctrl + K.
keys-conflict = { $chord } already belongs to “{ $action }”. Replacing it leaves that action without a shortcut.

# $chord is the keys, such as Alt + `; $action is the desktop's own name for what uses them.
keys-taken = Your desktop uses { $chord } for “{ $action }”. Choose another shortcut.
# $chord is the keys, such as Ctrl + Shift + `.
keys-taken-app = Another app already uses { $chord }. Choose another shortcut.
# $chord is the keys, such as Ctrl + Shift + `. Wayland is a Linux display system: keep its name.
keys-unavailable = Your desktop won't give Vector { $chord } over Wayland games. Choose another.
# The title of a system notification about the in-game overlay's keyboard shortcut.
keys-taken-title = Overlay shortcut unavailable

keys-refused-plain = A shortcut needs a modifier key held down, such as Ctrl, Alt or Shift, so it can't get in the way of typing. Esc and the function keys work alone.
keys-refused-plain-game = An overlay shortcut needs a modifier key held down, such as Ctrl, Alt or Shift, so it never gets in the way of your game. The function keys work alone.

# $chord is the keys, such as Ctrl + Z.
keys-refused-reserved = { $chord } is kept for editing text in the message box.

## The cheat sheet

keys-sheet-title = Keyboard Shortcuts
keys-sheet-customise = Customise in Settings

## Groups

keys-group-navigation = Navigation
keys-group-messages = Chat
keys-group-voice = Voice and Calls
keys-group-app = App
keys-group-game = In-Game Overlay
keys-game-summon = Open or Close the Overlay
keys-game-clip = Save a Clip of the Last Moments
keys-game-shot = Take a Screenshot of the Game

## Actions

keys-quick-switcher = Quick Switcher
keys-search-chat = Search This Chat
keys-prev-channel = Previous Chat or Channel
keys-next-channel = Next Chat or Channel
keys-prev-unread = Previous Unread
keys-next-unread = Next Unread
keys-prev-mention = Previous Unread Mention
keys-next-mention = Next Unread Mention
keys-prev-community = Previous Community
keys-next-community = Next Community
keys-back-chat = Return to Previous Chat
keys-mark-read = Mark Chat as Read
keys-mark-community-read = Mark Community as Read
keys-oldest-unread = Jump to Oldest Unread Message
keys-focus-composer = Focus Message Box
keys-upload-file = Attach a File
keys-emoji-picker = Toggle Emoji Picker
keys-toggle-members = Toggle Member List
keys-toggle-pins = Toggle Pinned Messages
keys-new-chat = Start a New Chat
keys-new-community = Create a Community
keys-toggle-mute = Toggle Mute
keys-toggle-deafen = Toggle Deafen
keys-return-to-voice = Return to Active Voice Channel
keys-start-call = Start a Call
keys-answer-call = Answer Incoming Call
keys-end-call = Decline or End Call
keys-open-settings = Open Settings
keys-cheat-sheet = Show Keyboard Shortcuts

## Key names, as a keyboard prints them

keys-key-ctrl = Ctrl
keys-key-alt = Alt
keys-key-shift = Shift
keys-key-win = Win
keys-key-esc = Esc
keys-key-page-up = Page Up
keys-key-page-down = Page Down
keys-key-enter = Enter
keys-key-backspace = Backspace
keys-key-delete = Delete
keys-key-tab = Tab
keys-key-space = Space
keys-key-home = Home
keys-key-end = End

## Game controller

keys-pad-title = Controller
    .keys = controller gamepad game pad joystick joypad xbox playstation dualsense nintendo switch steam deck buttons sticks triggers binds keybinds bind rebind
keys-tab-keyboard = Keyboard
# Under the results of a search of the keyboard's shortcuts.
# $count is how many of the controller's own the same words found.
keys-in-controller = { $count ->
    [one] 1 match in Controller
   *[other] { $count } matches in Controller
}
keys-pad-missing = No controller connected. Plug one in or pair it with Bluetooth to change its buttons.
keys-pad-hint = Click a shortcut, then press one button, or two together.
keys-pad-press = Press buttons…
# A tooltip while a controller is in use. $what is what the button on screen does; $button is
# the controller's button that does the same, such as B.
keys-pad-tip = { $what } ({ $button })
# On a controller's button: hold it down rather than tap it. $button is what is printed on it, such as Share.
keys-pad-hold = Hold { $button }
# What the controller's Share button does while playing: tapped, or held down for a second.
keys-pad-capture = Tap for a screenshot, hold for a clip
keys-pad-click = Click
keys-pad-move = Move the Pointer
keys-pad-scroll = Scroll
keys-pad-arrows = Arrow Keys
keys-pad-menu = More Options
keys-pad-back = Back
keys-pad-keyboard = On-screen Keyboard
keys-pad-slow = Slower
keys-pad-fast = Faster
keys-pad-unbound = Not set
keys-pad-reset = Reset Controller
