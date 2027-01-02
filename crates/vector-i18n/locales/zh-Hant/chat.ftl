### zh-Hant: machine-drafted, awaiting review by native speakers.

day-today = 今天
day-yesterday = 昨天

typing-dm = 正在輸入…

typing-group = { $count ->
    [1] { $first } 正在輸入…
    [2] { $first } 和 { $second } 正在輸入…
    [3] { $first }、{ $second } 和 { $third } 正在輸入…
   *[other] 多人正在輸入…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> 正在輸入
    [2] <b>{ $first }</b> 和 <b>{ $second }</b> 正在輸入
    [3] <b>{ $first }</b>、<b>{ $second }</b> 和 <b>{ $third }</b> 正在輸入
   *[other] { $count } 人正在輸入
}
doing-recording = <b>{ $name }</b> 正在錄製語音訊息
doing-recording-short = <b>{ $name }</b> 正在錄音
doing-sending-file = <b>{ $name }</b> 正在傳送檔案
doing-sending-image = <b>{ $name }</b> 正在傳送圖片
doing-sending-video = <b>{ $name }</b> 正在傳送影片
doing-sending-audio = <b>{ $name }</b> 正在傳送音訊檔
doing-sending-voice = <b>{ $name }</b> 正在傳送語音訊息
doing-and-others = { $said }，另有 { $count } 人正在輸入
doing-as-yapping = <b>{ $name }</b> 正在嘰哩呱啦
doing-as-scribing = <b>{ $name }</b> 正在振筆疾書
doing-as-pondering = <b>{ $name }</b> 正在沉思
doing-as-waffling = <b>{ $name }</b> 正在長篇大論
doing-as-spilling-tea = <b>{ $name }</b> 正在爆料
doing-as-ranting = <b>{ $name }</b> 正在大吐苦水
doing-as-cooking = <b>{ $name }</b> 正在憋大招
doing-as-scheming = <b>{ $name }</b> 正在打歪主意
doing-as-strongly-debating = <b>{ $name }</b> 正在激烈辯論
doing-as-daydreaming = <b>{ $name }</b> 正在做白日夢
doing-as-overthinking = <b>{ $name }</b> 正在想太多
doing-as-typing-with-paws = <b>{ $name }</b> 正在用肉球打字
doing-words-typing = 正在輸入
doing-words-yapping = 正在嘰哩呱啦
doing-words-scribing = 正在振筆疾書
doing-words-pondering = 正在沉思
doing-words-waffling = 正在長篇大論
doing-words-spilling-tea = 正在爆料
doing-words-ranting = 正在大吐苦水
doing-words-cooking = 正在憋大招
doing-words-scheming = 正在打歪主意
doing-words-strongly-debating = 正在激烈辯論
doing-words-daydreaming = 正在做白日夢
doing-words-overthinking = 正在想太多
doing-words-typing-with-paws = 正在用肉球打字
doing-own-hint = 正在策劃復仇
doing-preview-recording = 正在錄製語音訊息…
doing-preview-file = 正在傳送檔案…
doing-preview-image = 正在傳送圖片…
doing-preview-video = 正在傳送影片…
doing-preview-audio = 正在傳送音訊檔…
doing-preview-voice = 正在傳送語音訊息…

hidden-blocked = 已封鎖的訊息
hidden-unauthorized = 沒有發言權限的成員
hidden-no-send = 在無權發言的地方發送
hidden-timed-out = 在禁言期間傳送
hidden-blocked-run = { $count } 則已封鎖的訊息
hidden-hide = { $what } · 隱藏

system-left = <b>{ $name }</b> 已離開
system-joined = <b>{ $name }</b> 已加入
system-joined-via = <b>{ $name }</b> 透過 { $link } 加入
system-removed = <b>{ $name }</b> 已被移除
system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> 更換了桌布
   *[other] <b>{ $name }</b> 更換了桌布 { $count } 次
}
system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> 移除了桌布
   *[other] <b>{ $name }</b> 移除了桌布 { $count } 次
}
system-pins-modified = { $count ->
    [1] <b>{ $name }</b> 變更了置頂訊息
   *[other] <b>{ $name }</b> 變更了 { $count } 次置頂訊息
}
system-hide-title = 要隱藏這 { $count } 則系統訊息嗎？
system-hide-text = 這 { $count } 則系統訊息會對社群中的所有人永久隱藏，而且無法復原。
system-timer-set = <b>{ $name }</b> 將自毀計時設為 { $duration }
system-timer-off = <b>{ $name }</b> 關閉了自毀計時
system-via-tip = { $name } 的邀請連結

compose-lock-blocked = 解除封鎖後才能傳送訊息
compose-lock-dissolved = 這個社群已解散。
compose-lock-no-permission = 你無法在這個頻道傳送訊息
compose-lock-key-pending = 你在這裡發言所需的金鑰正在傳送中
compose-lock-timed-out = 你已被禁言至 { $until }

chat-end-blocked = 已封鎖：你不會再收到對方的新訊息
chat-end-dissolved = 擁有者已解散這個社群。
chat-end-dissolved-named = 擁有者已解散 { $name }。

wallpaper-remove-title = 要移除桌布嗎？
wallpaper-remove-text = 這會移除桌布並還原為預設主題，並同步到對方和你的其他裝置。
wallpaper-uploading = 上傳中…
wallpaper-uploading-percent = 上傳中… { $percent }%

block-user-title = 封鎖使用者
block-user-text = 確定要封鎖這位使用者嗎？你將不再收到對方的私訊。

chat-notify-failed = 通知設定
chat-mute-failed = 靜音

unread-jump-syncing = 同步中…
unread-jump-syncing-percent = 同步中… { $percent }%
unread-jump-unreachable = 無法跳到第一則未讀訊息。

emoji-unavailable-title = 表情符號無法使用
emoji-unavailable-text = 無法載入這個表情符號（主機可能已離線，或檔案已被移除）。
emoji-unavailable-why = 無法載入這個表情符號（{ $why }）。

block-user-done = 已封鎖這位使用者
unblock-user-done = 已解除封鎖這位使用者
unblock-user-title = 解除封鎖使用者
unblock-user-text = 確定要解除封鎖 { $name } 嗎？
request-accept-failed = 無法接受
wallpaper-remove-failed = 未能移除桌布
self-destruct-share-failed = 沒有變更自毀計時
self-destruct-unshared = { $name } 最新的訊息沒有設定消失時間，對方的應用程式可能還不支援共用計時。
wallpaper-processing = 正在處理圖片…
wallpaper-bad-image = 無法使用這張圖片
wallpaper-edit-mode = 正在編輯個人檔案
wallpaper-static-title = 僅支援靜態桌布
wallpaper-static-text = Vector 的桌布不會動，因此已改用這張圖片的第一個影格。
wallpaper-hidden-title = 背景桌布
wallpaper-hidden-text = 桌布已設定完成。若要看到它，請開啟<b>設定 → 顯示 → 背景桌布</b>。
wallpaper-not-sent = 桌布未傳送

chat-notes = 筆記
chat-notes-subtitle = 傳給自己的加密筆記
chat-call = 通話
chat-options = 聊天選項
chat-menu-self-destruct = 自毀計時
chat-menu-auto-translate = 自動翻譯
chat-menu-edit-channel = 編輯頻道
chat-menu-wallpaper-change = 更換桌布
chat-menu-wallpaper-remove = 移除桌布

self-destruct-permanent = 永久
self-destruct-channel = 頻道計時（{ $duration }）
self-destruct-years = { $count ->
   *[other] { $count } 年
}
self-destruct-weeks = { $count ->
   *[other] { $count } 週
}
self-destruct-days = { $count ->
   *[other] { $count } 天
}
self-destruct-hours = { $count ->
   *[other] { $count } 小時
}
self-destruct-minutes = { $count ->
   *[other] { $count } 分鐘
}
self-destruct-seconds = { $count ->
   *[other] { $count } 秒
}

chat-timeline = 訊息
day-divider = <b>{ $day }</b> { $time }
history-loading = 正在載入較舊的訊息…
history-failed = 無法載入較舊的訊息
history-retry = 重試
chat-unread-divider = 新訊息
chat-start-channel-title = 歡迎來到 #{ $name }
chat-start-channel = 這裡是頻道的開頭。
chat-start-channel-alone = 這裡就是頻道的起點，來打個招呼吧！👋
chat-start-limited = 這裡是訊息記錄的開頭。
chat-start-notes = 這裡是筆記的開頭。
chat-start-dm = 這裡是你們對話的開頭。
unread-jump-lots = 還有很多未讀訊息，要繼續載入嗎？
unread-jump-count = { NUMBER($count) }+ 則新訊息

request-title = 訊息請求
request-load-pictures = 接受後才會載入媒體與個人檔案
request-load = 接受後才會載入媒體
request-block = 封鎖
request-accept = 接受
emoji-why-cancelled = 已取消
emoji-why-not-found = 找不到
emoji-why-invalid = 圖片無效
emoji-why-too-large = 圖片過大
emoji-why-no-cache = 沒有快取資料夾
emoji-why-bad-url = 表情符號網址無效
emoji-why-integrity = 圖片未通過完整性檢查
wallpaper-blur = 模糊
wallpaper-brightness = 亮度

react-by-1 = { $a } 回應了
react-by-2 = { $a } 和 { $b } 回應了
react-by-3 = { $a }、{ $b } 和 { $c } 回應了
react-by-more = { $count ->
   *[other] { $a }、{ $b }、{ $c } 和其他 { $count } 人回應了
}
react-details = 按右鍵查看詳細資料

jump-present = 跳到最新訊息
jump-new = { $count ->
   *[other] { $count } 則新訊息
}
jump-new-many = 99+ 則新訊息
share-choose-chat = 選擇要轉傳到哪個聊天室
