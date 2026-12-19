### zh-Hans: machine-drafted, awaiting review by native speakers.

## Asked before calls, voice and multiplayer Mini Apps connect directly.

outside-connect-title = 在 { $network } 之外连接？
outside-connect-title-unknown = 在当前使用的网络之外连接？
outside-connect-text = 通话和多人小程序会直接连接。<br>与你连接的人以及 iroh 中继都能看到你的 IP 地址。<br>允许持续到你关闭 Vector、切换账户或更改网络为止。
outside-connect = 连接

## Asked before a web link opens in the browser, off Clearnet.

outside-browser-title = 在浏览器中打开？
outside-browser-text = 它将在 { $network } 之外加载。<br><br>{ $url }
outside-browser-text-unknown = 它将在当前使用的网络之外加载。<br><br>{ $url }
outside-browser-open = 打开
outside-browser-copy = 复制链接
network-relays-unreachable = { $count ->
    [one] 无法连接你的中继，可能缺少新消息
   *[other] 你的 { $count } 个中继均无法连接，可能缺少新消息
}
