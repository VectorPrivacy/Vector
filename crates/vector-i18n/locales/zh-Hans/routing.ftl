### zh-Hans: machine-drafted, awaiting review by native speakers.

routing-standard = 标准
routing-in-use = 使用中
routing-choose = 选择 Vector 的连接方式。
routing-missing = 此版本不包含 { $network }。
routing-direct-note = 直接连接中继和服务器。
routing-connected = 已连接。
routing-bootstrapping-at = 正在引导 { $percent }%…
routing-bootstrapping = 正在引导…
routing-failed = 启动失败。
routing-starting = 正在启动…
routing-connected-inside = 仅在 I2P 内部连接。
routing-finding-router = 正在查找你的路由器…
routing-building-tunnels = 正在建立隧道…
routing-not-in-use = 未使用。
routing-held-call = 结束通话后才能更换网络。
routing-held-tor = 请等待 Tor 连接完成。
routing-retrying-in = { $seconds } 秒后重试。
routing-retry-now = 立即重试
routing-retry = 重试
routing-choose-title = 选择网络
routing-tor-title = 通过 Tor 路由流量
routing-direct-title = 直接连接
routing-route-through = 通过 { $network } 路由流量
routing-spoken-connected = { $network } 已连接。
routing-spoken-failed = { $network } 启动失败。
routing-spoken-connecting = { $network } 正在连接。
routing-visit-tor = 访问 torproject.org
routing-use = 使用 { $network }

## Tor

routing-tor-external = 使用已运行的 Tor
routing-save = 保存
routing-find = 查找
routing-port = 端口
routing-found-tor-browser = 在端口 { $port } 上找到 Tor Browser。
routing-found-tor = 在端口 { $port } 上找到 Tor。
routing-no-tor = 未找到 Tor。请打开 Tor Browser 或启动 tor。
routing-bridges = 使用网桥
routing-multi-circuit = 多线路
routing-bridges-none = 未配置网桥。
routing-bridges-count = { $count ->
   *[other] 已配置 { $count } 个网桥
}
routing-obfs4-missing = obfs4 网桥需要安装 obfs4proxy。在它可用之前，保存会失败。
routing-bridges-hint = 每行一个网桥。推荐 obfs4（可绕过深度包检测）。私有网桥也可以使用普通的 IP:端口 加指纹格式。
routing-bridges-get = 到 bridges.torproject.org 获取网桥。
routing-apply-reconnect = 应用并重新连接
routing-circuit-new-tip = 建立新线路
routing-circuit-new = 新建
routing-circuits = 线路
routing-circuit-active = 活动线路
routing-circuits-external = 线路由那个 Tor 建立。“新建”会为每台服务器换一条新线路。
routing-circuits-active = { $count ->
   *[other] 条活动线路
}
routing-circuits-across = { $hosts ->
   *[other] 覆盖 { $hosts } 个中继和服务器。每一个的线路可在其详情中查看。
}
routing-circuit-building = 正在建立线路…
routing-circuit-failed = 失败：{ $error }
routing-circuit-none = 没有活动线路。
routing-hop-guard = 入口
routing-hop-middle = 中间
routing-hop-exit = 出口
routing-hop-onion = Onion
routing-hop-rendezvous = 会合点
routing-hop-bridge = { $position } · 网桥

## I2P

routing-connection = 连接
routing-test = 测试
routing-router = 路由器
routing-signs-in-as = 以 { $user } 登录。
routing-remove = 移除
routing-sam-password = SAM 密码
routing-username = 用户名
routing-password = 密码
routing-add-sam-password = 添加 SAM 密码
routing-address = 地址
routing-address-account = 你的中继
routing-address-shared = 其他服务器
routing-new-address = 新地址
routing-renew = 更新
routing-i2p-only = 仅限 I2P
routing-stranded = 你的中继都不在 I2P 上。
routing-open-network = 开放网络
routing-only-note = 仅限 I2P 服务器和你添加的 I2P 地址。
routing-outproxies = 出口代理
routing-reset = 重置
routing-move-up = 上移
routing-move-down = 下移
routing-stale = 上次已知。I2P 未连接。
routing-on = 开
routing-off = 关
routing-name = 名称
routing-add-outproxy = 添加出口代理
routing-outproxies-max = 最多可添加 { $count } 个出口代理。
routing-foot = 适用于已开启 SAM 的 i2pd 或 Java I2P。
routing-health-untried = 未尝试
routing-health-resting = 休息 { $minutes } 分钟
routing-health-failing = 失败
routing-health-ok = 正常
routing-health-ok-except = 正常，端口 { $ports } 除外
routing-health-refuses = 拒绝端口 { $ports }
routing-health-unreached = 尚未连通

## Notices

routing-notice-router-unreachable = I2P 路由器无响应。
routing-notice-sam-refused = 该端口不是 I2P 路由器。
routing-notice-sam-too-old = I2P 路由器版本过旧，不支持 Vector。
routing-notice-sam-auth-required = I2P 路由器要求输入密码。
routing-notice-sam-auth-failed = I2P 路由器拒绝了该密码。
routing-notice-session-failed = I2P 路由器无法打开会话。
routing-notice-session-lost = 正在重新连接 I2P。
routing-notice-tor-failed = Tor 无法连接。
routing-notice-not-starting = { $network } 无法启动。
routing-notice-unnamed-not-starting = 网络无法启动。
routing-notice-stranded = 已开启仅限 I2P，但你的中继都不在 I2P 上。
routing-notice-no-outproxy = 目前没有可用的出口代理。

## Routing's popups, toasts and notes

routing-new-address-toast = 正在使用新的 I2P 地址。
routing-port-auto = 自动
routing-i2p-only-ask = 开启仅限 I2P？
routing-i2p-only-ask-text = 你的中继都不在 I2P 上。仍要开启仅限 I2P 吗？
routing-i2p-only-ask-confirm = 开启
routing-outproxy-remove-ask = 移除 { $name }？
routing-outproxy-remove-text = Vector 将不再使用此出口代理。
routing-outproxies-reset-ask = 使用内置出口代理？
routing-outproxies-reset-own = 你自己的出口代理将被移除。
routing-outproxies-reset-order = 将恢复内置顺序。
routing-address-copied = 地址已复制
routing-no-router = 端口 { $port } 上没有 I2P 路由器响应。
routing-switch-i2p-ask = 切换到 I2P？
routing-switch-i2p-text = { $reason } 仍要切换吗？
routing-switch = 切换
routing-keep-realtime-ask = 保留你的小程序会话？
routing-keep-realtime-text = 它直接连接，不经过 { $network }。
routing-keep-realtime-end = 结束它，以便让所有流量都留在 { $network } 上。
routing-keep = 保留
routing-end = 结束
routing-bridges-add-apply = 添加网桥配置行，然后点“应用”。
routing-bridges-add-save = 添加网桥配置行，然后点“保存”。
routing-bridges-enabling = 正在启用网桥，重新连接中…
routing-bridges-disabling = 正在停用网桥，重新连接中…
routing-bridges-applying = 正在应用并重新连接…
routing-bridges-saving = 正在保存…
routing-bridges-enabled = 网桥已启用。Tor 已重新连接。
routing-bridges-disabled = 网桥已停用。Tor 已直接重新连接。
routing-bridges-on = 网桥已开启。Tor 将通过它们连接。
routing-bridges-off = 网桥已关闭。Tor 将直接连接。
routing-bridges-saved = 网桥已保存。Tor 将使用它们。
routing-bridges-applied = 网桥已应用。Tor 已重新连接。
routing-port-range = 请输入 1 到 65535 之间的端口。

## Why a network change was refused

routing-pref-not-loaded = 网络偏好尚未加载。
routing-change-before-login = 只有登录前才能在这里更改网络。
routing-finish-signer = 请先完成或取消签名器连接。
routing-end-call = 结束通话后才能更换网络。
routing-save-failed = 无法保存网络选择。它在 Vector 重启前有效。
routing-alias-needs-network = 请使用 Tor 或 I2P 来检查此地址。
routing-alias-own-relays = Vector 只为你自己的中继查询这些。
routing-tor-before-login = 只有登录前才能在这里切换 Tor。
routing-circuit-timeout = 建立/读取线路超时（20 秒）
