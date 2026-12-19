### zh-Hans: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = 宽松
    .desc = 同一条消息中命中两次才会触发，置信度较低。
policies-balanced = 均衡
    .desc = 命中一次即可触发，置信度为该模板自带的值。
policies-strict = 严格
    .desc = 命中一次即可触发，置信度较高。
policies-sensitivity = 灵敏度
policies-sensitivity-intro = 灵敏度决定触发规则的难易程度，以及结果的置信度。
policies-sensitivity-relaxed = 宽松：同一条消息中命中两次，置信度较低。
policies-sensitivity-balanced = 均衡：命中一次，置信度为模板自带的值。
policies-sensitivity-strict = 严格：命中一次，置信度较高。

## Why a policy can't be previewed yet

policies-not-ready = 此策略尚未就绪。
policies-no-rules = 预览前请至少添加一条规则。
policies-no-domains = 你的某条规则中没有任何域名。
policies-no-words = 你的某条规则中没有任何词语。
policies-invalid = 此策略无效。
policies-save-failed = 无法保存策略

## The policy list

policies-builtin = Vector 默认策略
policies-builtin-running = 监视突袭浪潮 · 运行中
policies-builtin-replaced = 已被下方你自己的版本取代。
policies-inspect = 查看规则
policies-active = { $count ->
   *[other] { $count } 条规则 · 已启用
}
policies-paused = { $count ->
   *[other] { $count } 条规则 · 已暂停
}
policies-not-running = 未运行：{ $reason }
policies-not-running-invalid = 未运行：无效

## Templates and the editor

policies-templates = 从模板开始
policies-catches = 可拦截：{ $example }
policies-after-another = 仅在另一条规则触发之后
policies-no-channels = 此社区没有频道。
policies-loading-channels = 正在加载频道…
policies-words-placeholder = 每行一个词
policies-spoiler-placeholder = 剧透过滤

## The preview

policies-preview-failed = 尚未就绪：{ $reason }
policies-preview-head = 过去 7 天内，这将标记 { $count ->
   *[other] <b>{ $count }</b> 位成员
}，并引用 { $cited ->
   *[other] <b>{ $cited }</b> 条消息
}。
policies-preview-nothing = { $count ->
   *[other] 已对照 { $count } 条消息检查，没有任何内容触发此规则。这通常是好消息，但也意味着预览无法告诉你规则是否有效。试试某个你知道有人说过的词。
}
policies-shielded-name = { $count ->
   *[other] { $name }（{ $count } 条消息）
}
policies-shielded = { $count ->
   *[other] 另有 { $count } 位受信任成员也命中了此规则，仅因其信誉而被放过：{ $names }。如果此规则是针对突袭者的，那它正在拦截普通对话。
}
policies-unchecked = 此处未检查：{ $rules }
policies-suspected = { $score } · 疑似
policies-provable = { $score } · 可证实
policies-checking = 正在检查真实历史记录…
policies-preview = 用真实历史记录预览
policies-enable = 启用此策略
policies-preview-first = 启用前先预览
