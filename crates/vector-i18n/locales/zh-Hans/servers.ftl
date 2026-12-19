### zh-Hans: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector 最近无法连接此服务器。在它恢复响应之前，上传会改走其他服务器。
server-notice-maxed = 此服务器上的某项配额已用完。在配额恢复之前，上传会改走其他服务器。
server-notice-no-access = 此服务器不接受来自你账户的上传。
server-notice-disabled = 已停用 — 上传不会路由到这里。
server-remove = 移除
server-add-failed = 无法添加服务器
server-disable = 停用
server-enable = 启用
server-latency = 延迟
server-upload = 上传
server-best = 最佳
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
   *[other] { $count } 次上传
}
server-speed-of-last = { $count ->
    [one] 你最近一次上传的速度
   *[other] 你最近 { $count } 次上传的速度
}
server-meter-of = / { $size }
server-accepts-up-to = 接受最大 { $size } 的文件。
server-no-access = 无权访问
server-member = 成员
server-your-plan = 你的套餐
server-per-file = 每个文件
server-storage = 存储
server-files = { $count ->
   *[other] { $count } 个文件
}
server-today = 今天
server-resets = 每天 00:00 UTC 重置
server-caps-title = 我们了解到的情况
server-caps-blurb = 此服务器没有说明它接受什么，所以 Vector 会在你发送时逐步了解：每种类型它接收过的最大文件，以及它拒绝过的类型。上传会自动路由到最合适的服务器。
server-caps-loading = 正在加载…
server-caps-error = 无法加载能力数据。
server-caps-none = 暂无能力数据。你发送文件时，Vector 会逐步了解每台服务器的文件类型和大小限制。
server-caps-accepts = 接受
server-caps-limited = 有大小限制
server-caps-rejects = 拒绝
server-cap-encrypted = 加密
    .tip = 已用加密聊天数据测试
server-cap-public = 公开
    .tip = 已用公开上传（头像、横幅等）测试
server-cap-max = 最大 { $size }
server-cap-rejects-from = 拒绝 ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = 服务器已存在
server-not-found = 未找到服务器
server-is-default = 无法将默认服务器添加为自定义服务器
