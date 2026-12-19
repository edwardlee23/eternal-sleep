# 永眠：简体中文（消息 id 与变量须和 en.ftl 相同）

game-title = 永眠
language-name = 简体中文

hero-0 = 勇气
hero-1 = 理性
hero-2 = 慈悲
hero-3 = 奇想

stratum-0 = 浅眠之滩
stratum-1 = 沉没图书馆
stratum-2 = 发条果园
stratum-3 = 纸之海
stratum-4 = 寂静

foe-none = …
foe-0 = 硬壳 · 轻击会滑开
foe-1 = 飞影 · 快而脆弱
foe-2 = 齿轮 · 越转越快
foe-3 = 缝补者 · 为伤者疗伤
foe-4 = 凝视 · 拖慢被它击中的人
nightmare-0 = 暗流
nightmare-1 = 图书馆员
nightmare-2 = 钟摆
nightmare-3 = 纸潮
nightmare-4 = 无声者
nightmare-0-art = { $name } · 一道浪打向所有人
nightmare-1-art = { $name } · 让所有人的行动重来
nightmare-2-art = { $name } · 重击生命最多的人
nightmare-3-art = { $name } · 割伤所有人并修补自己
nightmare-4-art = { $name } · 击中所有人并吞掉梦涌
nightmare-gathers = { $name }正在蓄力 · 梦涌可以打断
nightmare-gathers-silent = { $name }正在蓄力
nightmare-burdened = { $line } · { $first }
nightmare-burdened-twice = { $line } · { $first } · { $second }
burden-0 = 披甲
burden-1 = 焦躁
burden-2 = 饥饿
burden-3 = 沉重
burden-4 = 怀恨

depth = 深度 { $depth }
depth-boss = 深度 { $depth } · 梦魇
reverie = 幻想 { $amount }
lucidity = 清明 { $amount }
level = Lv { $level }
hit-points = { $hp } / { $max }
bond = 羁绊 · { $cost }
bond-rank = 羁绊 { $rank }
surge = 梦涌
surge-charging = 梦涌 { $percent }%
awaken = 苏醒 +{ $amount }
awaken-locked = 深度 { $depth } 后可苏醒
memories = 记忆 { $found }/{ $total }
continue = 继续
cancel = 再等等
page-count = { $at } / { $total }

settings = 设置
settings-keys = Tab 与 Enter 可以操作每个按钮。1 到 4 加深羁绊，B 切换羁绊的加深方式，空格键释放梦涌，T 回应等候的人，M 翻阅记忆，J 打开梦之书，O 打开设置，L 选择语言，R 播报现况，F11 切换全屏。
settings-gamepad = 手柄：左摇杆或方向键在按钮之间移动。右侧四个按键中，下键按下按钮，右键返回，左键释放梦涌，上键打开梦之书。右摇杆滚动长页面，Start 打开设置，Select 回应等候的人。
setting-bonds = 羁绊 · { $value }
bonds-themselves = 自己加深
bonds-by-hand = 只由你加深
setting-awakening = 苏醒 · { $value }
awakening-first = 第一次由你决定
awakening-by-hand = 只由你决定
awakening-itself = 受困 { $hours } 小时后自动
setting-language = 语言 · { $value }
setting-language-system = 语言 · { $value }，跟随系统
languages-title = 语言
language-system = 跟随系统 · { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· AI 翻译
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· 使用中
    }
language-one = { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· AI 翻译
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· 使用中
    }
setting-music = 音乐 · { $percent ->
        [0] 关闭
       *[other] { $percent }%
    }
setting-effects = 音效 · { $percent ->
        [0] 关闭
       *[other] { $percent }%
    }
setting-text-size = 文字大小 · { $percent }%
setting-motion = 动态效果 · { $value }
motion-full = 完整
motion-calm = 平静
setting-talk = 闲聊 · { $value }
talk-on = 随他们
talk-off = 不聊
setting-news = 播报 · { $value }
news-on = 朗读
news-off = 静音
news-depth = 深度 { $depth }。
news-nightmare = 梦魇：{ $name }。
news-nightmare-beaten = 梦魇已平息。
news-fell = 四人倒下了。
news-memory = 一段记忆回来了：{ $title }。
news-keepsake = 找到一件纪念物。
news-awoke = 梦者醒来了：清明 +{ $amount }。
news-hero = { $name }：{ $health }。
health-well = 安好
health-hurt = 受伤
health-badly = 重伤
health-fallen = 倒下
setting-screen = 画面 · { $value }
screen-window = 窗口
screen-full = 全屏
save-copy = 复制存档
save-paste = 粘贴存档
copy-title = 带着走
copy-done = 存档已经在剪贴板里，是一长行文字。把它存进笔记，或传给自己。想在另一个浏览器或另一台电脑继续时，在那里复制这段文字，再到设置选“粘贴存档”。
copy-failed = 无法使用剪贴板，所以没有复制任何东西。
paste-title = 要继续另一场梦吗？
paste-pasted = 粘贴的梦：深度 { $depth }，记忆 { $memories }，苏醒 { $awakenings } 次。
paste-ours = 这一场梦：深度 { $depth }，记忆 { $memories }，苏醒 { $awakenings } 次。
paste-hint = 粘贴的梦会取代这一场。这一场会以另一个名称留在存档旁边。
paste-replace = 继续那场梦
paste-refused = 这场梦不变
paste-nothing = 剪贴板里没有存档，或游戏没有获准读取。请先复制一份存档，浏览器询问时请选允许。
paste-damaged = 这段文字已损坏，或只是存档的一部分。请重新复制完整的文字。
paste-newer = 这份存档来自较新版本的游戏。请先更新这一个。
version = 版本 { $number }

intro-title = 你睡着了
intro-text = 你不记得自己是何时躺下的。黑暗中有四个人影在等你，每一个都有你的脸。“往下走，”最勇敢的那个说，“我们弄丢的东西，在更深的地方。”
intro-hint = 他们会自己战斗、下沉，也会用幻想加深羁绊，你离开时也不会停。你随时可以亲手加深羁绊，梦涌蓄满时按下它。

notice-title = 关于你的存档
notice-not-saving = 游戏目前无法写入存档，关闭后进度可能会丢失。
notice-set-aside = 无法读取你的存档。它仍以另一个文件名留在存档文件夹里，游戏已重新开始。
notice-set-aside-browser = 无法读取你的存档。这个浏览器仍以另一个名称保留着它，游戏已重新开始。
notice-already-open = 游戏已经在另一个窗口打开，在这个窗口的进度不会保存。

journal-title = 你离开的时候
journal-time = 梦持续了{ $hours ->
        [0] {""}
       *[other] {" "}{ $hours } 小时
    } { $minutes } 分钟。
journal-awakenings = 梦者醒来 { $count } 次，又睡着了。清明 +{ $lucidity }
journal-depth = 从深度 { $from } 到深度 { $to }。
journal-victories = 平息了 { $count } 群暗影。
journal-falls = { $count ->
        [0] 队伍从未倒下。
       *[other] 队伍倒下 { $count } 次，又站了起来。
    }
journal-gains = 幻想 +{ $reverie } · 等级 +{ $levels }
journal-bonds = 羁绊加深了 { $count } 次。
journal-keepsakes = 找到 { $count } 件纪念物。

keepsakes-title = 纪念物 · { $hero }
keepsakes-hint = 每个人可以戴一件。梦魇必定会留下一件。苏醒时，只有戴着的会留下。
keepsakes-worn = 戴着
keepsakes-bag = 袋中 · { $count }/{ $most }
keepsake-none = +
keepsake-let-go = 放手 · { $amount }
keepsake-0 = { $rarity }的怀表 · 行动加快 { $percent }%
keepsake-1 = { $rarity }的音乐盒 · 绝技 +{ $percent }%
keepsake-2 = { $rarity }的信 · 每次行动恢复 { $percent }%
keepsake-3 = { $rarity }的灯笼 · 梦涌 +{ $percent }%
keepsake-4 = { $rarity }的硬币 · 幻想 +{ $percent }%
rarity-0 = 褪色
rarity-1 = 清晰
rarity-2 = 鲜明

book = 梦之书
book-foes = 敌人
book-rested = 已平息 { $count }
book-nightmare = 已平息 { $count } · 打断绝技 { $broken }
burdens-title = 负担
burdens-hint = 从深度 110 起，每只梦魇背着一种负担；从 160 起背着两种。
burden-0-does = { $name } · 受到的伤害减少三分之一，梦涌除外
burden-1-does = { $name } · 更常为绝技蓄力
burden-2-does = { $name } · 靠击中的伤害恢复生命
burden-3-does = { $name } · 被击中的人行动变慢
burden-4-does = { $name } · 生命越少，打得越重
book-finds = 纪念物
book-found = { $rarity } · { $count }
find-0 = 怀表
find-1 = 音乐盒
find-2 = 信
find-3 = 灯笼
find-4 = 硬币
book-goals = 目标
goal-progress = { $done } / { $goal }
goal-reached = 已达成
awoke = 梦者醒来，又睡着了 · 清明 +{ $lucidity }
goal-told = 达成目标 · { $goal }
goals-told = 达成 { $count } 个目标 · 写在梦之书里
goal-0 = 通过深度 { $goal }
goal-1 = 通过深度 { $goal }
goal-2 = 通过深度 { $goal }
goal-3 = 苏醒 { $goal } 次
goal-4 = 苏醒 { $goal } 次
goal-5 = 找回全部 { $goal } 段记忆
goal-6 = 真正醒来
goal-7 = 用梦涌打断每一只梦魇的绝技
goal-8 = 每一种敌人都平息一百个
goal-9 = 平息 { $goal } 只梦魇
goal-10 = 找到每一种纪念物：褪色、清晰与鲜明
goal-11 = 把每一项领悟学到底
goal-12 = 通过深度 { $goal }
goal-13 = 通过深度 { $goal }
goal-14 = 通过深度 { $goal }
goal-15 = 苏醒 { $goal } 次
goal-16 = 平息 { $goal } 只梦魇
goal-17 = { $goal } 种负担的梦魇各平息一只

meeting-waits = { $name }在等 · { $secs } 秒
meeting-answer = { $answer } · { $gift }
meeting-told = { $name } · { $gift }
meeting-went-by = { $name }离开了 · { $gift }
gift-reverie = 幻想 +{ $amount }
gift-surge = 梦涌充满
gift-health = 所有人恢复生命
gift-keepsake = 一件纪念物
gift-dare = 更难的一战，幻想 +{ $amount }
book-meetings = 相遇
book-met = { $first } { $firsts } · { $second } { $seconds } · 没有回应 { $none }
meeting-0 = 没有影子的孩子
meeting-0-text = 一个孩子在找自己的影子。他说影子跑在前面，不肯等。
meeting-0-0 = 陪他一起找
meeting-0-1 = 把你的借给他
meeting-1 = 夜行列车
meeting-1-text = 一列火车停在没有铁轨的地方。车门开着，里面亮着灯。
meeting-1-0 = 在座位上休息
meeting-1-1 = 拿走遗落的东西
meeting-2 = 售票亭
meeting-2-text = 水底有一座售票亭。售票员招手要你过去。
meeting-2-0 = 买一张单程票
meeting-2-1 = 询问失物
meeting-3 = 钓鱼的人
meeting-3-text = 有人从水底往上钓鱼。钓线一直伸到水面。
meeting-3-0 = 一起拉
meeting-3-1 = 买下渔获
meeting-4 = 逾期的书
meeting-4-text = 一本书翻开着，那一页写的是你。早就过了归还的日子。
meeting-4-0 = 读下去
meeting-4-1 = 拿去归还
meeting-5 = 阅读灯
meeting-5-text = 还有一盏灯亮着。一定有人打算回来。
meeting-5-0 = 在灯下坐坐
meeting-5-1 = 把光带走
meeting-6 = 停住的钟
meeting-6-text = 它请你上发条，却不说为了什么。
meeting-6-0 = 上发条
meeting-6-1 = 让它休息
meeting-7 = 园丁
meeting-7-text = 园丁在摘黄铜梨。其中一颗滴答作响。
meeting-7-0 = 尝尝那一颗
meeting-7-1 = 帮忙提篮子
meeting-8 = 纸折的船
meeting-8-text = 一艘坐得下四个人的纸船。上面的墨还没干。
meeting-8-0 = 坐上去
meeting-8-1 = 把它拆开
meeting-9 = 写信的人
meeting-9-text = 有人在写那些没有人寄出的信。
meeting-9-0 = 口述一封
meeting-9-1 = 撕掉一封
meeting-10 = 睡着的人
meeting-10-text = 这里睡着一个长得像你的人。
meeting-10-0 = 守在旁边
meeting-10-1 = 轻唤一个名字
meeting-11 = 空椅子
meeting-11-text = 空床边有一把椅子，还是温的。
meeting-11-0 = 坐下
meeting-11-1 = 看看椅子底下

lessons-title = 领悟
lessons-hint = 学会的东西，每次苏醒后都会留下。花掉的清明，仍会让队伍变强。
lessons-left = 可用的清明 · { $left } / { $all }
lesson-0 = { $hero } { $rank }/{ $ranks } · 受到的伤害减少 { $effect }% · { $price ->
        [0] 已学会
       *[other] 清明 { $price }
    }
lesson-1 = { $hero } { $rank }/{ $ranks } · 绝技每击中一个敌人 +{ $effect }% · { $price ->
        [0] 已学会
       *[other] 清明 { $price }
    }
lesson-2 = { $hero } { $rank }/{ $ranks } · 绝技唤起倒下的同伴，生命 { $effect }% · { $price ->
        [0] 已学会
       *[other] 清明 { $price }
    }
lesson-3 = { $hero } { $rank }/{ $ranks } · 会心一击的几率 +{ $effect }% · { $price ->
        [0] 已学会
       *[other] 清明 { $price }
    }
lesson-4 = 全队 { $rank }/{ $ranks } · 新的沉睡从更深 { $effect } 层开始 · { $price ->
        [0] 已学会
       *[other] 清明 { $price }
    }

arts-hint = 每个人都能学会第二项绝技，适合另一种战斗。再按一次就换回第一项。
art-0 = { $hero } · 坚守：较轻的一击，并恢复自己的生命 · { $state }
art-1 = { $hero } · 长枪：全力击向最强的敌人 · { $state }
art-2 = { $hero } · 余烬：灼烧所有敌人，治疗伤得最重的人 · { $state }
art-3 = { $hero } · 恶作剧：擦伤所有敌人，敌人越多拖得越久 · { $state }
art-price = 清明 { $price }
art-used = 使用中
art-rests = 休息中

awaken-title = 睁开眼睛？
awaken-text = 你会看见那个房间，只有一瞬间。接着睡意会把你带回水面：深度、等级、羁绊、幻想与袋中的东西都会消失。记忆与戴着的纪念物会留下，并获得 { $amount } 点清明。
awaken-hint = 每一点清明，都让队伍的力量与收获提高 10%。
awaken-lesson = 这些清明足够领悟一些东西：再次睡着后，点上方的“清明”。

vows-held = 誓约 ·{ $silence ->
        [0] {""}
       *[other] {" "}沉默
    }{ $solitude ->
        [0] {""}
       *[other] {" "}孤身
    }{ $dread ->
        [0] {""}
       *[other] {" "}畏惧
    }{ $haste ->
        [0] {""}
       *[other] {" "}疾速
    }
vows-hint = 为下一次沉睡立下誓约。每守住一项，那一觉结束时就会得到更多清明。每立一项，敌人也会更早失去耐心。
vow-0 = 沉默 +{ $gain }% · 梦涌不会蓄积 · { $taken ->
        [0] 未立
       *[other] 已立
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 守到深度 { $depth }
    }
vow-1 = 孤身 +{ $gain }% · 戴着的纪念物不起作用 · { $taken ->
        [0] 未立
       *[other] 已立
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 守到深度 { $depth }
    }
vow-2 = 畏惧 +{ $gain }% · 敌人的攻击重 60% · { $taken ->
        [0] 未立
       *[other] 已立
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 守到深度 { $depth }
    }
vow-3 = 疾速 +{ $gain }% · 敌人的行动快 40% · { $taken ->
        [0] 未立
       *[other] 已立
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 守到深度 { $depth }
    }
surge-silent = 沉默

wake = 醒来
wake-again = 结局
wake-title = 真的要醒来吗？
wake-text = 那扇门从来没有上锁。门后是一个房间，有个人在那里等了很久。
wake-hint = 梦里的一切都不会消失。它会从你离开的地方继续，结局也可以再读一次。
ending-0-title = 房间
ending-0-text = 月亮是一盏灯，而灯就只是灯。天花板上有一道裂缝，形状像条河。你从没见过这么美的东西。你的手重得像一栋房子。你动了一根手指。
ending-1-title = 最后一页
ending-1-text = 她站在翻倒的椅子旁，手里拿着信，正念到邻居那只糟糕的猫。“你把它哼完了，”她说，“你从来不哼完的。”你想说对不起，说出口的却是那首歌。
ending-2-title = 那个笑话
ending-2-text = 后来，有的是时间慢慢说：那场雨、那条路、那个空座位。她说从来就没有什么需要原谅的，然后还是原谅了你。她还记得那个笑话。其实并不好笑。你们却笑到护士跑来看出了什么事。
ending-3-title = 那盏灯
ending-3-text = 夜里，你像每个人一样睡去。偶尔会有四个人影在那里等你，每一个都有你的脸。他们一直为你留着灯。“再往下走吗？”最勇敢的那个问。这一次，你知道回来的路。
sleep-title = 这一觉
sleep-time = 你睡了{ $hours ->
        [0] {""}
       *[other] {" "}{ $hours } 小时
    } { $minutes } 分钟。
sleep-depth = 最深沉到深度 { $depth }。
sleep-awakenings = { $count ->
        [0] 途中你从未睁开眼睛。
       *[other] 途中你睁开过 { $count } 次眼睛。
    }
credits-title = 永眠
credits-text = 以 Rust 与 Bevy 引擎制作。字体取自 LXGW WenKai GB、LXGW WenKai TC 与 Klee One，采用 SIL Open Font License 许可。图像、铃声与那首歌，都由游戏自己生成。
credits-libraries = 游戏使用的库与许可，列在随附的 THIRD-PARTY.html。
credits-thanks = 谢谢你留到最后一小节。

memory-found = 一段记忆回来了
memory-0-title = 椅子
memory-0-text = 床边有一张椅子。有人在上面坐了太久，坐垫都留下了那个人的形状。椅背上那件外套，你认得。
memory-1-title = 雨
memory-1-text = 雨打在挡风玻璃上。你正为了什么事大笑。你多想记起那是什么事，比想要任何东西都更想。
memory-2-title = 那首歌
memory-2-text = 有个声音哼着同样的四个小节，总是停在结尾之前。原来这段时间，你一直踩着那个节奏战斗。
memory-3-title = 白光
memory-3-text = 那不是月亮，是天花板上的灯，有好多人俯身探进光里。“撑住，”他们说。而你却往下沉了。
memory-4-title = 四张脸
memory-4-text = 握着方向盘的是勇气。数着秒数的是理性。朝另一个座位伸出手的是慈悲。说了那个笑话的是奇想。他们全都是你。
memory-5-title = 另一个座位
memory-5-text = 他们打开车门时，那个座位是空的。她已经自己爬了出去，是她打电话求救的。她没事。她没事。
memory-6-title = 日历
memory-6-text = 有人一边划掉日子，一边念出声来，好让你知道。你听见了那个数字，黑暗变得非常安静。
memory-7-title = 信
memory-7-text = 她念给你听：天气、八卦、邻居那只糟糕的猫。每晚她都用同一句话结尾：“不急。但是我在。”
memory-8-title = 门
memory-8-text = 沉睡的最底层没有怪物，只有一扇门，而抵着门的人是你自己。你害怕她不会原谅你。
memory-9-title = 最后一小节
memory-9-text = 又是那首歌，这一次它没有停。你哼出了结尾，而在上方某处，一张椅子翻倒了。现在你随时都能醒来。这场梦会为你留一盏灯。

talk-0 = 有人在那张椅子上坐了很久很久。
talk-0-answer = 久到坐垫都变了形。我在努力不去数。
talk-1 = 我们当时在笑。希望是因为我说了什么。
talk-1-answer = 通常都是。
talk-2 = 原来我总在第四小节出手，是因为这个。
talk-2-answer = 也难怪你什么都做不完。
talk-3 = 那从来不是月亮。它不会动。我早该注意到。
talk-3-answer = 你注意到了。你只是没告诉我们。
talk-4 = 握着方向盘的是我。
talk-4-answer = 是我们大家一起。
talk-5 = 她没事。让我再说一次。她没事。
talk-5-answer = 想说几次就说几次。
talk-6 = 我听见了那个数字。我重新数过。没有错。
talk-6-answer = 那我们就别再多添几天了。
talk-7 = 我想见见那只猫。
talk-7-answer = 据说它非常糟糕。
talk-8 = 我一直抵着那扇门。我还以为自己在守着它。
talk-8-answer = 你只是累了。现在可以退开了。
talk-9 = 原来结尾是这样。我喜欢。
talk-9-answer = 你准备好了就走。
talk-10 = 水只到膝盖。继续走。
talk-11 = 如果这里是浅水区，那泳池的其他部分呢？
talk-11-answer = 在我们下面。全部。
talk-12 = 这里好安静。几乎让人想睡。
talk-12-answer = 这个好笑。
talk-13 = 这里每本书都翻开在同一页。
talk-13-answer = 那一页好看吗？
talk-14 = 墨水晕开了。有人在这里哭过，或者只是海水。
talk-15 = 请安静。这里是图书馆。
talk-15-answer = 是它们先动手的。
talk-16 = 苹果在滴答作响。我已经不问为什么了。
talk-17 = 我吃了一个苹果。现在我总是早到四分钟。
talk-18 = 这一切是谁上的发条？
talk-18-answer = 我一直希望你别问。
talk-19 = 这么多纸页，却没有人寄出过一张。
talk-20 = 被纸割到了。不准笑。
talk-20-answer = 我没笑。我在折一艘船。
talk-21 = 把它折起来，它会浮。读下去，我们会沉。
talk-22 = 继续说话，不然这个地方会忘了我们在这里。
talk-23 = …
talk-23-answer = 你从来没有安静过这么久。
talk-24 = 我听见自己的心跳。它在打拍子。
talk-25 = 起来。刚才只是练习。
talk-26 = 大家都还在吗？那就不算太糟。
talk-27 = 现在我们知道了一件之前不知道的事。
talk-28 = 我是故意的。
talk-28-answer = 我们四个都是？
talk-29 = 我们又回到了上面，但清醒了一点。
talk-30 = 等等，这段我知道。我们往下走，对吧？
talk-30-answer = 往下。
talk-31 = 你差一点就醒了。没关系。我们陪你等。
talk-32 = 又是它。它什么都没学会。我们学会了。
talk-33 = 它记得我们。看它站的样子。
talk-34 = 哦，你好。想我们了吗？
talk-35 = 待在我后面。
talk-35-answer = 从来没有人待在你后面过。
talk-36 = 我数过步数了。比上次多。
talk-37 = 如果你累了，我们可以背你一会儿。
talk-38 = 你们觉得，没人看的时候梦还会继续吗？
talk-38-answer = 会的。我数过。
talk-39 = 等我们醒来，我会第一个说对不起。
talk-39-answer = 我们一起说。
