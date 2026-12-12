### zh-Hans: machine-drafted, awaiting review by native speakers.

day-today = 今天
day-yesterday = 昨天

typing-dm = 正在输入…

typing-group = { $count ->
    [1] { $first } 正在输入…
    [2] { $first }和{ $second }正在输入…
    [3] { $first }、{ $second }和{ $third }正在输入…
   *[other] 多人正在输入…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> 正在输入
    [2] <b>{ $first }</b>和<b>{ $second }</b>正在输入
    [3] <b>{ $first }</b>、<b>{ $second }</b>和<b>{ $third }</b>正在输入
   *[other] 多人正在输入
}

hidden-blocked = 已屏蔽的消息
hidden-unauthorized = 未授权的发送者
hidden-no-send = 在无权发送处发布
hidden-timed-out = 禁言期间发送
hidden-blocked-run = { $count ->
   *[other] { $count } 条已屏蔽的消息
}
hidden-hide = { $what } · 隐藏

system-left = <b>{ $name }</b> 已离开
system-joined = <b>{ $name }</b> 已加入
system-joined-via = <b>{ $name }</b> 通过 { $link } 加入
system-removed = <b>{ $name }</b> 已被移除
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> 更换了壁纸
   *[other] <b>{ $name }</b> 更换了 { $count } 次壁纸
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> 移除了壁纸
   *[other] <b>{ $name }</b> 移除了 { $count } 次壁纸
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> 修改了置顶
   *[other] <b>{ $name }</b> 修改了 { $count } 次置顶
}
system-timer-set = <b>{ $name }</b> 将自毁计时设为 { $duration }
system-timer-off = <b>{ $name }</b> 关闭了自毁计时
system-via-tip = { $name }的邀请链接

compose-lock-blocked = 解除屏蔽后才能发送消息
compose-lock-dissolved = 此社区已解散。
compose-lock-no-permission = 你无权在此频道发送消息
compose-lock-key-pending = 你在此发言所需的密钥正在路上
compose-lock-timed-out = 你已被禁言至 { $until }

chat-end-blocked = 已屏蔽：你不会再收到对方的新消息
chat-end-dissolved = 此社区已被所有者解散。
chat-end-dissolved-named = { $name } 已被所有者解散。

wallpaper-remove-title = 移除壁纸？
wallpaper-remove-text = 这将移除壁纸并恢复默认主题。此更改会同步到你的联系人和你的其他设备。
wallpaper-uploading = 上传中…
wallpaper-uploading-percent = 上传中… { $percent }%

block-user-title = 屏蔽用户
block-user-text = 确定要屏蔽此用户吗？你将不再收到对方的私信。

chat-notify-failed = 通知设置
chat-mute-failed = 静音

unread-jump-syncing = 同步中…
unread-jump-syncing-percent = 同步中… { $percent }%
unread-jump-unreachable = 无法跳转到第一条未读消息。

emoji-unavailable-title = 表情不可用
emoji-unavailable-text = 无法加载此表情（主机可能已离线，或文件已被删除）。
emoji-unavailable-why = 无法加载此表情（{ $why }）。

block-user-done = 已屏蔽用户
unblock-user-done = 已解除屏蔽
unblock-user-title = 解除屏蔽
unblock-user-text = 确定要解除对 { $name } 的屏蔽吗？
request-accept-failed = 接受失败
wallpaper-remove-failed = 壁纸未移除
wallpaper-processing = 正在处理图片…
wallpaper-bad-image = 无法使用该图片
wallpaper-edit-mode = 编辑模式已开启。
wallpaper-static-title = 仅支持静态壁纸
wallpaper-static-text = Vector 壁纸不支持动画。我们已截取你图片的第一帧作为壁纸。
wallpaper-hidden-title = 背景壁纸
wallpaper-hidden-text = 你已设置壁纸。若想看到它，请开启<b>设置 → 显示 → 背景壁纸</b>。
wallpaper-not-sent = 壁纸未发送

chat-notes = 笔记
chat-notes-subtitle = 加密的个人笔记
chat-call = 通话
chat-options = 聊天选项
chat-menu-self-destruct = 自毁计时
chat-menu-auto-translate = 自动翻译
chat-menu-edit-channel = 编辑频道
chat-menu-wallpaper-change = 更换壁纸
chat-menu-wallpaper-remove = 移除壁纸

self-destruct-permanent = 永久
self-destruct-channel = 频道计时（{ $duration }）
self-destruct-years = { $count ->
   *[other] { $count } 年
}
self-destruct-weeks = { $count ->
   *[other] { $count } 周
}
self-destruct-days = { $count ->
   *[other] { $count } 天
}
self-destruct-hours = { $count ->
   *[other] { $count } 小时
}
self-destruct-minutes = { $count ->
   *[other] { $count } 分钟
}
self-destruct-seconds = { $count ->
   *[other] { $count } 秒
}

chat-timeline = 消息
day-divider = <b>{ $day }</b> { $time }
history-loading = 正在加载更早的消息…
history-failed = 无法加载更早的消息
history-retry = 重试
chat-unread-divider = 新消息
chat-start-channel-title = 欢迎来到 #{ $name }
chat-start-channel = 这是频道的开端。
chat-start-channel-alone = 这是频道的最初，打个招呼吧！👋
chat-start-limited = 这是你历史记录的开端。
chat-start-notes = 这是你笔记的开端。
chat-start-dm = 这是你们对话的开端。
unread-jump-lots = 未读历史消息很多，继续加载吗？
unread-jump-count = { NUMBER($count) }+ 条新消息

request-title = 消息请求
request-load-pictures = 接受后加载媒体和资料
request-load = 接受后加载媒体
request-block = 屏蔽
request-accept = 接受
emoji-why-cancelled = 已取消
emoji-why-not-found = 未找到
emoji-why-invalid = 图片无效
emoji-why-too-large = 图片过大
emoji-why-no-cache = 没有缓存目录
emoji-why-bad-url = 表情网址无效
emoji-why-integrity = 图片未通过完整性校验
wallpaper-blur = 模糊
wallpaper-brightness = 亮度

react-by-1 = { $a } 回应了
react-by-2 = { $a }和{ $b }回应了
react-by-3 = { $a }、{ $b }和{ $c }回应了
react-by-more = { $count ->
   *[other] { $a }、{ $b }、{ $c }等 { $count } 人回应了
}
react-details = 右键查看详情

jump-present = 跳到最新
jump-new = { $count ->
   *[other] { $count } 条新消息
}
jump-new-many = 99+ 条新消息
share-choose-chat = 选择要转发到的聊天
