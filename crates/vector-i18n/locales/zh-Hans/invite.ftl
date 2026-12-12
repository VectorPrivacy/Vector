### zh-Hans: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = 为此链接加标签
invite-label-text = 可选。有了标签，你就能看出人们是通过哪个链接加入的（例如“微博”“知乎”）。留空则跳过。
invite-label-create = 创建链接
invite-label-placeholder = 标签（可选）

## Progress

invite-creating = 正在创建链接...
invite-revoking = 正在撤销…
invite-privatizing = 正在将社区设为私密
invite-privatized = 社区现已设为私密
invite-privatize-failed = 无法设为私密

## Making a community public or private through its links

invite-public-title = 将社区设为公开？
invite-public-text = 创建邀请链接会使此社区变为<b>公开</b>：任何拥有链接的人都能加入。之后撤销所有链接即可再次设为私密。
invite-public-confirm = 设为公开
invite-private-title = 将社区设为私密？
invite-private-text = 撤销最后一个邀请链接会让此社区重新变为<b>私密</b>。这可能需要几秒钟。
invite-private-confirm = 设为私密

## Inviting people directly

invite-sending = { $count ->
   *[other] 正在邀请 { $count } 人…
}
invite-sent = { $count ->
   *[other] 已邀请 { $count } 人！
}
invite-partial = 已邀请 { $ok } 人，{ $failed } 人失败。

## A community link's visibility tag

invite-public = 公开
invite-private = 私密

## The invite screen

invite-public-tip = 任何拥有链接的人都能加入
invite-private-tip = 仅限邀请 — 没有公开链接
invite-view-others = { $count ->
   *[other] 查看另外 { $count } 个邀请
}
invite-member-links = { $count ->
   *[other] { $name } 有 { $count } 个有效邀请链接
}
invite-none-yet = 还没有有效链接。创建一个，开始邀请吧。
invite-none-own = 你还没有自己的链接。创建一个，开始邀请吧。
invite-links-title = 邀请链接
invite-links-text = 任何拥有链接的人都能加入。撤销所有链接即可再次变为私密。
invite-link-unlabelled = 邀请 · { $tail }
invite-link-joins = { $count ->
   *[other] { $count } 位成员通过此链接加入
}
invite-copy-link = 复制链接
invite-revoke-link = 撤销链接
invite-creating-short = 正在创建…
invite-create-link = 创建邀请链接
invite-title = 邀请加入 { $name }
invite-lead = 把人们带进你的社区。
invite-direct-title = 直接邀请
invite-direct-text = 选择要邀请的联系人，或粘贴 npub 添加新的人。
invite-send = 邀请 { $count } 人
invite-done = 完成
