### zh-Hans: machine-drafted, awaiting review by native speakers.

command-text-arg = 要设置颜色的消息
command-message-arg = 前面要说的话
command-rainbow = 用彩虹色发送你的消息
command-gradient = 让消息从一种颜色渐变到另一种
command-gradient-from = 起始颜色：名称或 #hex
command-gradient-to = 结束颜色：名称或 #hex
command-colour = 用一种颜色发送你的消息
command-colour-arg = 颜色：名称或 #hex
command-time = 每个人都按自己时区看到的时间
command-time-arg = 例如“friday 8pm”或“in 2 hours”
command-face = 在消息中加入 { $face }
command-coinflip = 抛硬币：正面或反面
command-coinflip-heads = 🪙 抛硬币：**正面**
command-coinflip-tails = 🪙 抛硬币：**反面**

command-arg-too-long = “{ $name }”太长（最多 1024 个字符）
command-arg-whole-number = “{ $name }”必须是整数
command-arg-number = “{ $name }”必须是数字
command-arg-bool = “{ $name }”必须是 true 或 false
command-arg-user = “{ $name }”必须是用户（npub）
command-arg-choice = “{ $name }”必须是以下之一：{ $choices }
command-arg-colour = “{ $name }”必须是颜色名称或 #hex
command-arg-missing = 缺少必需的参数“{ $name }”
command-unclosed-quote = /{ $command } 中有未闭合的引号
command-error = /{ $command }：{ $error }

command-loading-bots = { $count ->
   *[other] 正在加载 { $count } 个机器人…
}
command-finding-bots = 正在查找机器人…
command-recent = 最近使用
command-checking-updates = 正在检查更新
command-using = 通过 <bot>{ $bot }</bot> 使用 <b>{ $command }</b>
