### zh-Hans: machine-drafted, awaiting review by native speakers.
voice-mute-for-me = 仅对我静音
voice-unmute-for-me = 取消对我静音
voice-volume = 音量
voice-server-mute = 服务器静音
voice-server-unmute = 取消服务器静音
voice-server-deafen = 服务器拒听
voice-server-undeafen = 取消服务器拒听
voice-move-to = 移至 { $channel }
voice-disconnect = 断开连接
voice-sharing-their-screen = 正在共享屏幕
voice-camera-on = 摄像头已开启
voice-muted = 已静音
voice-muted-by-mod = 已被管理员静音
voice-deafened = 已拒听
voice-deafened-by-mod = 已被管理员拒听
voice-live = 直播中
voice-you = 你
voice-stage-compact = 仅显示头像
voice-stage-minimise = 折叠为一行
voice-stage-expand = 显示完整通话
voice-note-elsewhere = 另一个应用
voice-note-connecting = 连接中
voice-elsewhere-tip = 正在另一个应用中参与此通话：你们彼此听不到
voice-path-direct = { $ms } ms，丢包 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%，直连
voice-path-relay = { $ms } ms，丢包 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%，经中继
voice-path-usual-direct = { $ms } ms（通常 { $usual } ms），丢包 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%，直连
voice-path-usual-relay = { $ms } ms（通常 { $usual } ms），丢包 { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%，经中继
voice-link-loss = 丢包 { $percent }%
voice-hide-their-screen = 隐藏其屏幕
voice-show-their-screen = 显示其屏幕
voice-mute-key = 静音（{ $key }）
voice-unmute-key = 取消静音（{ $key }）
voice-deafen-key = 拒听（{ $key }）
voice-undeafen-key = 取消拒听（{ $key }）
voice-camera-turn-off = 关闭摄像头
voice-camera-turn-on = 开启摄像头
voice-screen-stop = 停止共享屏幕
voice-screen-share = 共享屏幕
voice-leave = 离开通话
voice-join = 加入语音
voice-joining = 加入中…
voice-your-screen = 你的屏幕
voice-their-screen = { $name }的屏幕
voice-smaller = 缩小
voice-bigger = 放大
voice-hide = 隐藏
voice-nobody = 这里还没有人
voice-in-call = { $count ->
   *[other] 通话中 { $count } 人
}
voice-sharing = 正在共享你的屏幕
voice-sharing-watched = { $count ->
   *[other] 正在共享你的屏幕 · { $count } 人观看
}
voice-no-mic = 无法使用麦克风：其他人听不到你
voice-unstable = 你的网络连接不稳定
voice-unstable-tip = 你的大部分连接较慢或在丢包
voice-no-audio = 无音频
voice-waiting = 等待其他人 · { $time }
voice-in-call-time = { $count ->
   *[other] 通话中 { $count } 人 · { $time }
}
voice-fallback-name = 语音
voice-here-you = 你正在这里进行语音通话
voice-here-someone = 有人正在语音通话
voice-restore = 返回频道（Esc）
