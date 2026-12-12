### zh-Hant: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = 僅對我靜音
voice-unmute-for-me = 取消對我靜音
voice-volume = 音量

## A moderator's rows

voice-server-mute = 強制靜音
voice-server-unmute = 解除強制靜音
voice-server-deafen = 強制拒聽
voice-server-undeafen = 解除強制拒聽
voice-move-to = 移至 { $channel }
voice-disconnect = 中斷連線

## A participant's state, as a small icon's tooltip

voice-sharing-their-screen = 正在分享畫面
voice-camera-on = 相機已開啟
voice-muted = 已靜音
voice-muted-by-mod = 已被版主靜音
voice-deafened = 已拒聽
voice-deafened-by-mod = 已被版主拒聽
voice-live = 直播中
voice-you = 你
voice-stage-compact = 只顯示頭像
voice-stage-minimise = 收合為一列
voice-stage-expand = 顯示整個通話
voice-note-elsewhere = 其他應用程式
voice-note-connecting = 連線中
voice-elsewhere-tip = 已在其他應用程式加入此通話：你們聽不到彼此
voice-path-direct = { $ms } 毫秒，遺失 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%，直連
voice-path-relay = { $ms } 毫秒，遺失 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%，經由中繼站
voice-path-usual-direct = { $ms } 毫秒（通常 { $usual } 毫秒），遺失 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%，直連
voice-path-usual-relay = { $ms } 毫秒（通常 { $usual } 毫秒），遺失 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%，經由中繼站
voice-link-loss = 遺失 { $percent }%
voice-hide-their-screen = 隱藏他們的畫面
voice-show-their-screen = 顯示他們的畫面

## Your controls. $key is the keyboard shortcut, like "Ctrl+Shift+M".

voice-mute-key = 靜音（{ $key }）
voice-unmute-key = 取消靜音（{ $key }）
voice-deafen-key = 拒聽（{ $key }）
voice-undeafen-key = 取消拒聽（{ $key }）
voice-camera-turn-off = 關閉相機
voice-camera-turn-on = 開啟相機
voice-screen-stop = 停止分享畫面
voice-screen-share = 分享畫面
voice-leave = 離開通話
voice-join = 加入語音
voice-joining = 加入中…

## A shared screen

voice-your-screen = 你的畫面
voice-their-screen = { $name } 的畫面
voice-smaller = 縮小
voice-bigger = 放大
voice-hide = 隱藏

## The channel's status line, and the pill while you're elsewhere

voice-nobody = 還沒有人在這裡
voice-in-call = { $count ->
   *[other] 通話中 { $count } 人
}
voice-sharing = 正在分享你的畫面
voice-sharing-watched = { $count ->
   *[other] 正在分享你的畫面 · { $count } 人觀看
}
voice-no-mic = 無法使用麥克風：其他人聽不到你
voice-unstable = 你的連線不穩定
voice-unstable-tip = 你的大多數連線很慢或發生封包遺失
voice-no-audio = 無音訊
voice-waiting = 等待其他人 · { $time }
voice-in-call-time = { $count ->
   *[other] 通話中 { $count } 人 · { $time }
}
voice-fallback-name = 語音
voice-here-you = 你正在這裡的語音通話中
voice-here-someone = 有人正在語音通話中
voice-restore = 回到頻道（Esc）
