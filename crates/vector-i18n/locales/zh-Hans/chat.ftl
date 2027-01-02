### zh-Hans: machine-drafted, awaiting review by native speakers.

day-today = 今天
day-yesterday = 昨天

typing-dm = 正在输入…

typing-group = { $count ->
    [1] { $first } 正在输入…
    [2] { $first } 和 { $second } 正在输入…
    [3] { $first }、{ $second } 和 { $third } 正在输入…
   *[other] 多人正在输入…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> 正在输入
    [2] <b>{ $first }</b> 和 <b>{ $second }</b> 正在输入
    [3] <b>{ $first }</b>、<b>{ $second }</b> 和 <b>{ $third }</b> 正在输入
   *[other] { $count } 人正在输入
}
doing-recording = <b>{ $name }</b> 正在录制语音消息
doing-recording-short = <b>{ $name }</b> 正在录音
doing-sending-file = <b>{ $name }</b> 正在发送文件
doing-sending-image = <b>{ $name }</b> 正在发送图片
doing-sending-video = <b>{ $name }</b> 正在发送视频
doing-sending-audio = <b>{ $name }</b> 正在发送音频文件
doing-sending-voice = <b>{ $name }</b> 正在发送语音消息
doing-and-others = { $said }，另有 { $count } 人正在输入
doing-as-yapping = <b>{ $name }</b> 正在叭叭
doing-as-scribing = <b>{ $name }</b> 正在奋笔疾书
doing-as-pondering = <b>{ $name }</b> 正在沉思
doing-as-waffling = <b>{ $name }</b> 正在长篇大论
doing-as-spilling-tea = <b>{ $name }</b> 正在爆料
doing-as-ranting = <b>{ $name }</b> 正在吐槽
doing-as-cooking = <b>{ $name }</b> 正在憋大招
doing-as-scheming = <b>{ $name }</b> 正在打小算盘
doing-as-strongly-debating = <b>{ $name }</b> 正在激烈辩论
doing-as-daydreaming = <b>{ $name }</b> 正在做白日梦
doing-as-overthinking = <b>{ $name }</b> 正在胡思乱想
doing-as-typing-with-paws = <b>{ $name }</b> 正在用爪子打字
doing-words-typing = 正在输入
doing-words-yapping = 正在叭叭
doing-words-scribing = 正在奋笔疾书
doing-words-pondering = 正在沉思
doing-words-waffling = 正在长篇大论
doing-words-spilling-tea = 正在爆料
doing-words-ranting = 正在吐槽
doing-words-cooking = 正在憋大招
doing-words-scheming = 正在打小算盘
doing-words-strongly-debating = 正在激烈辩论
doing-words-daydreaming = 正在做白日梦
doing-words-overthinking = 正在胡思乱想
doing-words-typing-with-paws = 正在用爪子打字
doing-own-hint = 正在密谋复仇
doing-preview-recording = 正在录制语音消息…
doing-preview-file = 正在发送文件…
doing-preview-image = 正在发送图片…
doing-preview-video = 正在发送视频…
doing-preview-audio = 正在发送音频文件…
doing-preview-voice = 正在发送语音消息…

hidden-blocked = 已屏蔽用户的消息
hidden-unauthorized = 发送者没有权限
hidden-no-send = 发送者在此没有发言权限
hidden-timed-out = 在禁言期间发送
hidden-blocked-run = { $count } 条来自已屏蔽用户的消息
hidden-hide = { $what } · 隐藏

system-left = <b>{ $name }</b> 退出了社区
system-joined = <b>{ $name }</b> 加入了社区
system-joined-via = <b>{ $name }</b> 通过 { $link } 加入了社区
system-removed = <b>{ $name }</b> 被移出了社区
system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> 更换了壁纸
   *[other] <b>{ $name }</b> 更换了 { $count } 次壁纸
}
system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> 移除了壁纸
   *[other] <b>{ $name }</b> 移除了 { $count } 次壁纸
}
system-pins-modified = { $count ->
    [1] <b>{ $name }</b> 更改了置顶消息
   *[other] <b>{ $name }</b> 更改了 { $count } 次置顶消息
}
system-hide-title = { $count ->
    [1] 隐藏这条系统消息？
   *[other] 隐藏这 { $count } 条系统消息？
}
system-hide-text = { $count ->
    [1] 这条系统消息将对社区里的所有人永久隐藏，且无法撤销。
   *[other] 这些系统消息将对社区里的所有人永久隐藏，且无法撤销。
}
system-timer-set = <b>{ $name }</b> 将自毁计时设为 { $duration }
system-timer-off = <b>{ $name }</b> 关闭了自毁计时
system-via-tip = { $name } 的邀请链接

compose-lock-blocked = 解除屏蔽后才能发送消息
compose-lock-dissolved = 此社区已解散。
compose-lock-no-permission = 你没有在此频道发言的权限
compose-lock-key-pending = 在此发言所需的密钥正在送达，请稍候
compose-lock-timed-out = 你已被禁言，{ $until } 解除

chat-end-blocked = 已屏蔽：你不会再收到对方的新消息
chat-end-dissolved = 此社区已被所有者解散。
chat-end-dissolved-named = { $name } 已被所有者解散。

wallpaper-remove-title = 移除壁纸？
wallpaper-remove-text = 壁纸将被移除，并恢复为默认主题。对方和你的其他设备也会同步这一更改。
wallpaper-uploading = 上传中…
wallpaper-uploading-percent = 上传中… { $percent }%

block-user-title = 屏蔽用户
block-user-text = 确定要屏蔽此用户吗？你将不再收到对方的私信。

chat-notify-failed = 通知设置
chat-mute-failed = 静音

unread-jump-syncing = 同步中…
unread-jump-syncing-percent = 同步中… { $percent }%
unread-jump-unreachable = 无法跳转到第一条未读消息。

emoji-unavailable-title = 表情无法显示
emoji-unavailable-text = 无法加载此表情（可能是服务器离线，或文件已被删除）。
emoji-unavailable-why = 无法加载此表情（{ $why }）。

block-user-done = 已屏蔽用户
unblock-user-done = 已解除屏蔽
unblock-user-title = 解除屏蔽
unblock-user-text = 确定要解除对 { $name } 的屏蔽吗？
request-accept-failed = 接受失败
wallpaper-remove-failed = 壁纸未能移除
self-destruct-share-failed = 自毁计时未更改
self-destruct-unshared = { $name } 最新的一条消息没有设置自毁，对方的应用可能还不支持共享自毁计时。
wallpaper-processing = 正在处理图片…
wallpaper-bad-image = 无法使用这张图片
wallpaper-edit-mode = 编辑模式已开启。
wallpaper-static-title = 仅支持静态壁纸
wallpaper-static-text = Vector 不支持动态壁纸，已改用图片的第一帧。
wallpaper-hidden-title = 背景壁纸
wallpaper-hidden-text = 壁纸已设置好。如果想看到它，请开启<b>设置 → 显示 → 背景壁纸</b>。
wallpaper-not-sent = 壁纸未能发送

chat-notes = 笔记
chat-notes-subtitle = 写给自己的加密笔记
chat-call = 通话
chat-options = 聊天选项
chat-menu-self-destruct = 自毁计时
chat-menu-auto-translate = 自动翻译
chat-menu-edit-channel = 编辑频道
chat-menu-wallpaper-change = 更换壁纸
chat-menu-wallpaper-remove = 移除壁纸

self-destruct-permanent = 永久
self-destruct-channel = 跟随频道（{ $duration }）
self-destruct-years = { $count } 年
self-destruct-weeks = { $count } 周
self-destruct-days = { $count } 天
self-destruct-hours = { $count } 小时
self-destruct-minutes = { $count } 分钟
self-destruct-seconds = { $count } 秒

chat-timeline = 消息
day-divider = <b>{ $day }</b> { $time }
history-loading = 正在加载更早的消息…
history-failed = 无法加载更早的消息
history-retry = 重试
chat-unread-divider = 新消息
chat-start-channel-title = 欢迎来到 #{ $name }
chat-start-channel = 这里是频道的起点。
chat-start-channel-alone = 这里是频道的起点，来打个招呼吧！👋
chat-start-limited = 这里是聊天记录的起点。
chat-start-notes = 这里是笔记的起点。
chat-start-dm = 这里是你们聊天的起点。
unread-jump-lots = 未读消息很多，要继续加载吗？
unread-jump-count = { NUMBER($count) }+ 条新消息

request-title = 消息请求
request-load-pictures = 接受后才会加载媒体和个人资料
request-load = 接受后才会加载媒体
request-block = 屏蔽
request-accept = 接受
emoji-why-cancelled = 已取消
emoji-why-not-found = 未找到
emoji-why-invalid = 图片无效
emoji-why-too-large = 图片过大
emoji-why-no-cache = 找不到缓存文件夹
emoji-why-bad-url = 表情链接无效
emoji-why-integrity = 图片未通过完整性校验
wallpaper-blur = 模糊
wallpaper-brightness = 亮度

react-by-1 = { $a } 回应了
react-by-2 = { $a } 和 { $b } 回应了
react-by-3 = { $a }、{ $b } 和 { $c } 回应了
react-by-more = { $a }、{ $b }、{ $c } 和另外 { $count } 人回应了
react-details = 右键点击查看详情

jump-present = 跳到最新消息
jump-new = { $count } 条新消息
jump-new-many = 99+ 条新消息
share-choose-chat = 选择要转发到的聊天
