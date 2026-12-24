### zh-Hans: machine-drafted, awaiting review by native speakers.

## Asked before calls, voice and multiplayer Mini Apps connect directly.

outside-connect-title = 不经过 { $network } 直接连接？
outside-connect-title-unknown = 不经过当前网络直接连接？
outside-connect-text = 通话和多人小程序会直接连接。<br>与你连接的人以及 iroh 中继都能看到你的 IP 地址。<br>在你关闭 Vector、切换账号或更换网络之前，此许可一直有效。
outside-connect = 连接

## Asked before a web link opens in the browser, off Clearnet.

outside-browser-title = 在浏览器中打开？
outside-browser-text = 该网页不会通过 { $network } 加载。<br><br>{ $url }
outside-browser-text-unknown = 该网页不会通过当前网络加载。<br><br>{ $url }
outside-browser-open = 打开
outside-browser-copy = 复制链接
link-request-title = 打开此链接？
link-request-warning = 你还没有接受对方的消息请求。请确认信任对方，再打开链接。
network-relays-unreachable = { $count ->
    [1] 无法连接你的中继，可能会漏掉新消息
   *[other] 你的 { $count } 个中继都连不上，可能会漏掉新消息
}
