### zh-Hans: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = 宽松
    .desc = 同一条消息命中两处才会触发，可信度较低。
policies-balanced = 均衡
    .desc = 命中一处即触发，可信度按此模板的默认值。
policies-strict = 严格
    .desc = 命中一处即触发，可信度较高。
policies-sensitivity = 灵敏度
policies-sensitivity-intro = 灵敏度决定条件有多容易触发，以及结果有多可信。
policies-sensitivity-relaxed = 宽松：同一条消息命中两处才触发，可信度较低。
policies-sensitivity-balanced = 均衡：命中一处即触发，可信度按此模板的默认值。
policies-sensitivity-strict = 严格：命中一处即触发，可信度较高。

## Why a policy can't be previewed yet

policies-not-ready = 此规则尚未就绪。
policies-no-rules = 请至少添加一项条件，再预览。
policies-no-domains = 有一项条件还没有填写域名。
policies-no-words = 有一项条件还没有填写词语。
policies-invalid = 此规则无效。
policies-save-failed = 无法保存规则

## The policy list

policies-builtin = Vector 默认规则
policies-builtin-running = 监测突袭 · 运行中
policies-builtin-replaced = 已由下方你自己的版本取代。
policies-inspect = 查看条件
policies-active = { $count } 项条件 · 已启用
policies-paused = { $count } 项条件 · 已暂停
policies-not-running = 未运行：{ $reason }
policies-not-running-invalid = 未运行：无效

## Templates and the editor

policies-templates = 从模板开始
policies-catches = 可识别：{ $example }
policies-after-another = 仅在另一项条件触发后
policies-no-channels = 此社区没有频道。
policies-loading-channels = 正在加载频道…
policies-words-placeholder = 每行一个词
policies-spoiler-placeholder = 剧透过滤

## The preview

policies-preview-failed = 尚未就绪：{ $reason }
policies-preview-head = 如果此规则在过去 7 天已经启用，会标记 <b>{ $count }</b> 位成员，涉及 <b>{ $cited }</b> 条消息。
policies-preview-nothing = 检查了 { $count } 条消息，没有一条触发此规则。这通常是好事，但也说明预览无法判断规则是否有效。可以试试某个你知道有人说过的词。
policies-shielded-name = { $name }（{ $count } 条消息）
policies-shielded = 另有 { $count } 位受信任的成员也命中了此规则，只是因为受信任才没有被标记：{ $names }。如果此规则是用来对付突袭者的，那它误伤了正常聊天。
policies-unchecked = 此处未检查：{ $rules }
policies-suspected = { $score } · 疑似
policies-provable = { $score } · 证据确凿
policies-checking = 正在检查历史消息…
policies-preview = 用历史消息预览
policies-enable = 启用此规则
policies-preview-first = 请先预览再启用
