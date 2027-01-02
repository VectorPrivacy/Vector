### zh-Hant: machine-drafted, awaiting review by native speakers.

routing-standard = 標準
routing-in-use = 使用中
routing-choose = 選擇 Vector 要用什麼方式連線。
routing-missing = 這個版本不包含 { $network }。
routing-direct-note = 直接連到中繼站和伺服器。
routing-connected = 已連線。
routing-bootstrapping-at = 正在連上網路 { $percent }%…
routing-bootstrapping = 正在連上網路…
routing-failed = 無法啟動。
routing-starting = 啟動中…
routing-connected-inside = 僅在 I2P 內部連線。
routing-finding-router = 正在尋找你的路由器…
routing-building-tunnels = 正在建立通道…
routing-not-in-use = 未使用。
routing-held-call = 結束通話後才能切換網路。
routing-held-tor = 請等 Tor 連線完成。
routing-retrying-in = { $seconds } 秒後重試。
routing-retry-now = 立即重試
routing-retry = 重試
routing-choose-title = 選擇網路
routing-tor-title = 透過 Tor 連線
routing-direct-title = 直接連線
routing-route-through = 透過 { $network } 連線
routing-spoken-connected = { $network } 已連線。
routing-spoken-failed = { $network } 無法啟動。
routing-spoken-connecting = { $network } 連線中。
routing-visit-tor = 前往 torproject.org
routing-use = 使用 { $network }

## Tor

routing-tor-external = 使用執行中的 Tor
routing-save = 儲存
routing-find = 尋找
routing-port = 連接埠
routing-found-tor-browser = 在連接埠 { $port } 找到 Tor 瀏覽器。
routing-found-tor = 在連接埠 { $port } 找到 Tor。
routing-no-tor = 找不到 Tor。請開啟 Tor 瀏覽器，或啟動 tor。
routing-bridges = 使用橋接
routing-multi-circuit = 多重線路
routing-bridges-none = 還沒有設定橋接。
routing-bridges-count = { $count ->
   *[other] 已設定 { $count } 個橋接
}
routing-obfs4-missing = 使用 obfs4 橋接需要先安裝 obfs4proxy，否則無法儲存。
routing-bridges-hint = 每行輸入一個橋接。建議使用 obfs4，可以避開深度封包檢測（DPI）。私人橋接也可以用「IP:連接埠 指紋」的格式。
routing-bridges-get = 橋接可以到 bridges.torproject.org 取得。
routing-apply-reconnect = 套用並重新連線
routing-circuit-new-tip = 建立新線路
routing-circuit-new = 換新
routing-circuits = 線路
routing-circuit-active = 使用中的線路
routing-circuits-external = 線路是由那個 Tor 建立的。「換新」會為每個伺服器換一條新線路。
routing-circuits-active = 條使用中的線路
routing-circuits-across = 用於 { $hosts } 個中繼站和伺服器。各自的線路可在詳細資訊中查看。
routing-circuit-building = 正在建立線路…
routing-circuit-failed = 失敗：{ $error }
routing-circuit-none = 沒有使用中的線路。
routing-hop-guard = 守衛節點
routing-hop-middle = 中間節點
routing-hop-exit = 出口節點
routing-hop-onion = Onion
routing-hop-rendezvous = 會合點
routing-hop-bridge = { $position } · 橋接

## I2P

routing-connection = 連線
routing-test = 測試
routing-router = 路由器
routing-signs-in-as = 以 { $user } 的身分登入。
routing-remove = 移除
routing-sam-password = SAM 密碼
routing-username = 使用者名稱
routing-password = 密碼
routing-add-sam-password = 新增 SAM 密碼
routing-address = 位址
routing-address-account = 你的中繼站
routing-address-shared = 其他伺服器
routing-new-address = 新位址
routing-renew = 更換
routing-i2p-only = 僅限 I2P
routing-stranded = 你的中繼站都不在 I2P 上。
routing-open-network = 開放網路
routing-only-note = 只連到 I2P 伺服器，以及你新增的 I2P 位址。
routing-outproxies = 出口代理
routing-reset = 重設
routing-move-up = 上移
routing-move-down = 下移
routing-stale = 這是最後一次的狀態，目前 I2P 未連線。
routing-on = 開
routing-off = 關
routing-name = 名稱
routing-add-outproxy = 新增出口代理
routing-outproxies-max = 最多可新增 { $count } 個出口代理。
routing-foot = 可搭配 i2pd 或 Java I2P 使用，需要開啟 SAM。
routing-health-untried = 還沒試過
routing-health-resting = 暫停使用 { $minutes } 分鐘
routing-health-failing = 連線失敗
routing-health-ok = 正常
routing-health-ok-except = 正常，但連接埠 { $ports } 除外
routing-health-refuses = 拒絕連接埠 { $ports }
routing-health-unreached = 還沒連上

## The line over the chat list while the network holds traffic back. The pane is narrow, so
## these are short.

routing-notice-router-unreachable = I2P 路由器沒有回應。
routing-notice-sam-refused = 這個連接埠不是 I2P 路由器。
routing-notice-sam-too-old = I2P 路由器的版本太舊，無法搭配 Vector 使用。
routing-notice-sam-auth-required = I2P 路由器需要密碼。
routing-notice-sam-auth-failed = I2P 路由器的密碼不正確。
routing-notice-session-failed = I2P 路由器無法建立連線。
routing-notice-session-lost = 正在重新連上 I2P。
routing-notice-tor-failed = Tor 無法連線。
routing-notice-not-starting = { $network } 一直無法啟動。
routing-notice-unnamed-not-starting = 網路一直無法啟動。
routing-notice-stranded = 已開啟「僅限 I2P」，但你的中繼站都不在 I2P 上。
routing-notice-no-outproxy = 目前連不上任何出口代理。

## Routing's popups, toasts and notes

routing-new-address-toast = 已換用新的 I2P 位址。
routing-port-auto = 自動
routing-i2p-only-ask = 要開啟「僅限 I2P」嗎？
routing-i2p-only-ask-text = 你的中繼站都不在 I2P 上，仍要開啟「僅限 I2P」嗎？
routing-i2p-only-ask-confirm = 開啟
routing-outproxy-remove-ask = 要移除 { $name } 嗎？
routing-outproxy-remove-text = Vector 將不再使用這個出口代理。
routing-outproxies-reset-ask = 要改用內建的出口代理嗎？
routing-outproxies-reset-own = 你自己新增的出口代理會被移除。
routing-outproxies-reset-order = 會恢復成內建的順序。
routing-address-copied = 已複製位址
routing-no-router = 連接埠 { $port } 沒有 I2P 路由器回應。
routing-switch-i2p-ask = 要切換到 I2P 嗎？
routing-switch-i2p-text = { $reason } 仍要切換嗎？
routing-switch = 切換
routing-keep-realtime-ask = 要保留迷你應用的連線嗎？
routing-keep-realtime-text = 它是直接連線，不會經過 { $network }。
routing-keep-realtime-end = 結束這個連線，就能讓所有流量都走 { $network }。
routing-keep = 保留
routing-end = 結束
routing-bridges-add-apply = 請先加入橋接，再按「套用並重新連線」。
routing-bridges-add-save = 請先加入橋接，再按「儲存」。
routing-bridges-enabling = 正在啟用橋接並重新連線…
routing-bridges-disabling = 正在停用橋接並重新連線…
routing-bridges-applying = 正在套用並重新連線…
routing-bridges-saving = 儲存中…
routing-bridges-enabled = 已啟用橋接，Tor 已重新連線。
routing-bridges-disabled = 已停用橋接，Tor 已改為直接連線。
routing-bridges-on = 橋接已開啟，Tor 會透過橋接連線。
routing-bridges-off = 橋接已關閉，Tor 會直接連線。
routing-bridges-saved = 橋接已儲存，Tor 會使用這些橋接。
routing-bridges-applied = 已套用橋接，Tor 已重新連線。
routing-port-range = 請輸入 1 到 65535 之間的連接埠。

## Why a network change was refused

routing-pref-not-loaded = 網路偏好設定還沒載入。
routing-change-before-login = 這裡只能在登入前變更網路。
routing-finish-signer = 請先完成或取消簽署器的連線。
routing-end-call = 結束通話後才能切換網路。
routing-save-failed = 無法儲存網路選擇，重新啟動 Vector 後就會失效。
routing-alias-needs-network = 請先使用 Tor 或 I2P，才能檢查這個位址。
routing-alias-own-relays = Vector 只會為你自己的中繼站尋找位址。
routing-tor-before-login = 這裡只能在登入前開關 Tor。
routing-circuit-timeout = 建立或讀取線路超過 20 秒，已逾時
