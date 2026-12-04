### The retired PIVX wallet: its payments in chats, and the card that exports its keys.

## A payment in a chat

# $amount is in PIV.
oldwallet-amount = { NUMBER($amount, minimumFractionDigits: 2, maximumFractionDigits: 2, useGrouping: "false") } PIV
# Under a past payment; opens the key export.
oldwallet-bubble-hint = Wallet retired - tap for your keys

## The notice shown once to accounts that had a wallet

oldwallet-notice-title = PIVX Wallet Retired
# <b> is bold, <br> a line break.
oldwallet-notice-text = Vector no longer has a built-in wallet. <b>Your funds are untouched.</b><br><br>Export your keys and import them into any PIVX wallet. You can find them again under Mini Apps.
oldwallet-notice-export = Export Keys
oldwallet-notice-later = Later

## The export card

oldwallet-ask = Export Wallet Keys?
oldwallet-title = Wallet Keys
oldwallet-enter = Export Wallet Keys
oldwallet-lead-pin = Enter your PIN to show your wallet keys.
oldwallet-lead-password = Enter your password to show your wallet keys.
oldwallet-warning = Anyone with these keys can spend what's on them. Only import them into a wallet you trust, and never share them.
oldwallet-proceed = Show Keys
oldwallet-total = Last known balance
oldwallet-keys = Keys
oldwallet-copy-all = Copy All
# Shown on a key that went out as a payment in a chat.
oldwallet-key-sent = Sent in a chat, may already be claimed
# $amount is in PIV, as the wallet last saw it.
oldwallet-key-amount = { NUMBER($amount, minimumFractionDigits: 2, maximumFractionDigits: 2, useGrouping: "false") } PIV
oldwallet-qr = QR Code
oldwallet-codes = Codes Received in Chats
oldwallet-codes-hint = These may already be claimed. Redeem one in MyPIVXWallet under Promos.
oldwallet-how = How to import
# <b> is bold.
oldwallet-how-mpw = <b>MyPIVXWallet</b> (app.mypivxwallet.org): choose Import Wallet and paste a key.
# <b> is bold. Keep "importprivkey" as it is: it's a command.
oldwallet-how-core = <b>PIVX Core</b>: open Window › Console and run <b>importprivkey</b> followed by each key.
oldwallet-none = This account has no wallet keys left.
oldwallet-unreadable = Couldn't read a wallet key
oldwallet-failed = Couldn't export your wallet keys
oldwallet-copied-all = Keys copied

## Mini Apps

oldwallet-tile = PIVX Keys
oldwallet-restored = PIVX Keys Restored
oldwallet-restored-text = Your PIVX keys are back in your Mini Apps panel.

# Pays a payment address found in a message.
pay-link = Pay
