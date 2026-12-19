### zh-Hant: machine-drafted, awaiting review by native speakers.

routing-standard = 標準
routing-in-use = 使用中
routing-choose = 選擇 Vector 的連線方式。
routing-missing = 此版本不含 { $network }。
routing-direct-note = 直接連線至中繼站與伺服器。
routing-connected = 已連線。
routing-bootstrapping-at = 啟動中 { $percent }%…
routing-bootstrapping = 啟動中…
routing-failed = 啟動失敗。
routing-starting = 啟動中…
routing-connected-inside = 僅連線至 I2P 內部。
routing-finding-router = 正在尋找你的路由器…
routing-building-tunnels = 正在建立通道…
routing-not-in-use = 未使用。
routing-held-call = 結束通話後才能切換網路。
routing-held-tor = 請等候 Tor 連線完成。
routing-retrying-in = { $seconds } 秒後重試。
routing-retry-now = 立即重試
routing-retry = 重試
routing-choose-title = 選擇網路
routing-tor-title = 透過 Tor 傳送流量
routing-direct-title = 直接連線
routing-route-through = 透過 { $network } 傳送流量
routing-spoken-connected = { $network } 已連線。
routing-spoken-failed = { $network } 啟動失敗。
routing-spoken-connecting = { $network } 連線中。
routing-visit-tor = 前往 torproject.org
routing-use = 使用 { $network }

## Tor

routing-tor-external = 使用執行中的 Tor
routing-save = 儲存
routing-find = 尋找
routing-port = 連接埠
routing-found-tor-browser = 在連接埠 { $port } 找到 Tor Browser。
routing-found-tor = 在連接埠 { $port } 找到 Tor。
routing-no-tor = 找不到 Tor。請開啟 Tor Browser 或啟動 tor。
routing-bridges = 使用橋接
routing-multi-circuit = 多重線路
routing-bridges-none = 尚未設定橋接。
routing-bridges-count = { $count ->
   *[other] 已設定 { $count } 個橋接
}
routing-obfs4-missing = obfs4 橋接需要安裝 obfs4proxy。在安裝之前，儲存會失敗。
routing-bridges-hint = 每行一個橋接。建議使用 obfs4（可繞過 DPI）。私人橋接也可使用單純的 IP:連接埠 加指紋格式。
routing-bridges-get = 到 bridges.torproject.org 取得橋接。
routing-apply-reconnect = 套用並重新連線
routing-circuit-new-tip = 建立新線路
routing-circuit-new = 新建
routing-circuits = 線路
routing-circuit-active = 使用中的線路
routing-circuits-external = 線路由該 Tor 建立。「新建」會為每個伺服器換上新線路。
routing-circuits-active = { $count ->
   *[other] 條使用中的線路
}
routing-circuits-across = { $hosts ->
   *[other] 涵蓋 { $hosts } 個中繼站與伺服器。各自的線路請見其資訊。
}
routing-circuit-building = 正在建立線路…
routing-circuit-failed = 失敗：{ $error }
routing-circuit-none = 沒有使用中的線路。
routing-hop-guard = 守衛
routing-hop-middle = 中繼
routing-hop-exit = 出口
routing-hop-onion = Onion
routing-hop-rendezvous = 會合點
routing-hop-bridge = { $position } · 橋接

## I2P

routing-connection = 連線
routing-test = 測試
routing-router = 路由器
routing-signs-in-as = 以 { $user } 登入。
routing-remove = 移除
routing-sam-password = SAM 密碼
routing-username = 使用者名稱
routing-password = 密碼
routing-add-sam-password = 新增 SAM 密碼
routing-address = 位址
routing-address-account = 你的中繼站
routing-address-shared = 其他伺服器
routing-new-address = 新位址
routing-renew = 更新
routing-i2p-only = 僅限 I2P
routing-stranded = 你的中繼站都不在 I2P 上。
routing-open-network = 開放網路
routing-only-note = 僅限 I2P 伺服器與你新增的 I2P 位址。
routing-outproxies = 出口代理
routing-reset = 重設
routing-move-up = 上移
routing-move-down = 下移
routing-stale = 最後已知狀態。I2P 未連線。
routing-on = 開
routing-off = 關
routing-name = 名稱
routing-add-outproxy = 新增出口代理
routing-outproxies-max = 最多可新增 { $count } 個出口代理。
routing-foot = 可搭配已開啟 SAM 的 i2pd 或 Java I2P 使用。
routing-health-untried = 未嘗試
routing-health-resting = 休息中 { $minutes } 分鐘
routing-health-failing = 失敗中
routing-health-ok = 正常
routing-health-ok-except = 正常，連接埠 { $ports } 除外
routing-health-refuses = 拒絕連接埠 { $ports }
routing-health-unreached = 尚未連上

## The line over the chat list while the network holds traffic back. The pane is narrow, so
## these are short.

routing-notice-router-unreachable = I2P 路由器沒有回應。
routing-notice-sam-refused = 該連接埠不是 I2P 路由器。
routing-notice-sam-too-old = I2P 路由器版本過舊，無法用於 Vector。
routing-notice-sam-auth-required = I2P 路由器要求輸入密碼。
routing-notice-sam-auth-failed = I2P 路由器拒絕了密碼。
routing-notice-session-failed = I2P 路由器無法開啟工作階段。
routing-notice-session-lost = 正在重新連線至 I2P。
routing-notice-tor-failed = Tor 無法連線。
routing-notice-not-starting = { $network } 無法啟動。
routing-notice-unnamed-not-starting = 網路無法啟動。
routing-notice-stranded = 已開啟僅限 I2P，但你的中繼站都不在 I2P 上。
routing-notice-no-outproxy = 目前沒有可連上的出口代理。

## Routing's popups, toasts and notes

routing-new-address-toast = 已改用新的 I2P 位址。
routing-port-auto = 自動
routing-i2p-only-ask = 開啟僅限 I2P？
routing-i2p-only-ask-text = 你的中繼站都不在 I2P 上。仍要開啟僅限 I2P 嗎？
routing-i2p-only-ask-confirm = 開啟
routing-outproxy-remove-ask = 移除 { $name }？
routing-outproxy-remove-text = Vector 將不再使用此出口代理。
routing-outproxies-reset-ask = 改用內建出口代理？
routing-outproxies-reset-own = 你自己的出口代理將被移除。
routing-outproxies-reset-order = 內建的順序將恢復。
routing-address-copied = 已複製位址
routing-no-router = 連接埠 { $port } 沒有 I2P 路由器回應。
routing-switch-i2p-ask = 切換至 I2P？
routing-switch-i2p-text = { $reason } 仍要切換嗎？
routing-switch = 切換
routing-keep-realtime-ask = 保留你的迷你應用工作階段？
routing-keep-realtime-text = 它是直接連線，不經過 { $network }。
routing-keep-realtime-end = 結束它，即可讓所有連線都走 { $network }。
routing-keep = 保留
routing-end = 結束
routing-bridges-add-apply = 請新增橋接行，然後按「套用」。
routing-bridges-add-save = 請新增橋接行，然後按「儲存」。
routing-bridges-enabling = 正在啟用橋接，重新連線中…
routing-bridges-disabling = 正在停用橋接，重新連線中…
routing-bridges-applying = 正在套用並重新連線…
routing-bridges-saving = 儲存中…
routing-bridges-enabled = 橋接已啟用。Tor 已重新連線。
routing-bridges-disabled = 橋接已停用。Tor 已改為直接重新連線。
routing-bridges-on = 橋接已開啟。Tor 將透過橋接連線。
routing-bridges-off = 橋接已關閉。Tor 將直接連線。
routing-bridges-saved = 橋接已儲存。Tor 將使用這些橋接。
routing-bridges-applied = 橋接已套用。Tor 已重新連線。
routing-port-range = 請輸入 1 至 65535 之間的連接埠。

## Why a network change was refused

routing-pref-not-loaded = 尚未載入網路偏好設定。
routing-change-before-login = 只能在登入前於此變更網路。
routing-finish-signer = 請先完成或取消簽署器連線。
routing-end-call = 結束通話後才能切換網路。
routing-save-failed = 無法儲存網路選擇。在 Vector 重新啟動前仍會套用。
routing-alias-needs-network = 請使用 Tor 或 I2P 來檢查此位址。
routing-alias-own-relays = Vector 只會為你自己的中繼站查詢這些。
routing-tor-before-login = 只能在登入前於此切換 Tor。
routing-circuit-timeout = 建立／讀取線路逾時（20 秒）
