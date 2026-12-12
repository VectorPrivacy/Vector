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
   *[other] 多人正在輸入
}

hidden-blocked = 已封鎖的訊息
hidden-unauthorized = 未授權的發送者
hidden-no-send = 在無權傳送的地方發布
hidden-timed-out = 禁言期間傳送
hidden-blocked-run = { $count ->
   *[other] { $count } 則已封鎖的訊息
}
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
    [1] <b>{ $name }</b> 修改了置頂
   *[other] <b>{ $name }</b> 修改了置頂 { $count } 次
}
system-timer-set = <b>{ $name }</b> 將自毀計時設為 { $duration }
system-timer-off = <b>{ $name }</b> 關閉了自毀計時
system-via-tip = { $name } 的邀請連結

compose-lock-blocked = 解除封鎖後才能傳送訊息
compose-lock-dissolved = 此社群已解散。
compose-lock-no-permission = 你無法在此頻道傳送訊息
compose-lock-key-pending = 你在此發言所需的金鑰正在路上
compose-lock-timed-out = 你被禁言至 { $until }

chat-end-blocked = 已封鎖：你不會再收到對方的新訊息
chat-end-dissolved = 此社群已被擁有者解散。
chat-end-dissolved-named = { $name } 已被擁有者解散。

wallpaper-remove-title = 移除桌布？
wallpaper-remove-text = 這會移除桌布並還原為預設佈景主題。此變更會同步到你的聯絡人和你的其他裝置。
wallpaper-uploading = 上傳中…
wallpaper-uploading-percent = 上傳中… { $percent }%

block-user-title = 封鎖使用者
block-user-text = 確定要封鎖此使用者嗎？你將不再收到對方的私訊。

chat-notify-failed = 通知設定
chat-mute-failed = 靜音

unread-jump-syncing = 同步中…
unread-jump-syncing-percent = 同步中… { $percent }%
unread-jump-unreachable = 無法前往第一則未讀訊息。

emoji-unavailable-title = 表情符號無法使用
emoji-unavailable-text = 無法載入此表情符號（主機可能已離線，或檔案已被移除）。
emoji-unavailable-why = 無法載入此表情符號（{ $why }）。

block-user-done = 已封鎖使用者
unblock-user-done = 已解除封鎖使用者
unblock-user-title = 解除封鎖使用者
unblock-user-text = 確定要解除封鎖 { $name } 嗎？
request-accept-failed = 接受失敗
wallpaper-remove-failed = 未移除桌布
wallpaper-processing = 正在處理圖片…
wallpaper-bad-image = 無法使用該圖片
wallpaper-edit-mode = 編輯模式已啟用。
wallpaper-static-title = 僅支援靜態桌布
wallpaper-static-text = Vector 桌布不支援動畫。我們已擷取你圖片的第一個影格來使用。
wallpaper-hidden-title = 背景桌布
wallpaper-hidden-text = 你的桌布已設定。若要看到它，請啟用<b>設定 → 顯示 → 背景桌布</b>。
wallpaper-not-sent = 桌布未傳送

chat-notes = 筆記
chat-notes-subtitle = 加密的自我筆記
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
chat-start-channel = 這是頻道的開端。
chat-start-channel-alone = 這是頻道的最初，來打個招呼吧！👋
chat-start-limited = 這是你歷史記錄的開端。
chat-start-notes = 這是你筆記的開端。
chat-start-dm = 這是你們對話的開端。
unread-jump-lots = 有大量未讀歷史訊息：要繼續載入嗎？
unread-jump-count = { NUMBER($count) }+ 則新訊息

request-title = 訊息請求
request-load-pictures = 接受後載入媒體與個人檔案
request-load = 接受後載入媒體
request-block = 封鎖
request-accept = 接受
emoji-why-cancelled = 已取消
emoji-why-not-found = 找不到
emoji-why-invalid = 圖片無效
emoji-why-too-large = 圖片過大
emoji-why-no-cache = 沒有快取目錄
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
react-details = 按右鍵查看詳情

jump-present = 跳到最新
jump-new = { $count ->
   *[other] { $count } 則新訊息
}
jump-new-many = 99+ 則新訊息
share-choose-chat = 選擇要轉傳的聊天
