# 永眠：繁體中文（訊息 id 與變數須和 en.ftl 相同）

game-title = 永眠
language-name = 繁體中文

hero-0 = 勇氣
hero-1 = 理性
hero-2 = 慈悲
hero-3 = 奇想

stratum-0 = 淺眠之灘
stratum-1 = 沉沒圖書館
stratum-2 = 發條果園
stratum-3 = 紙之海
stratum-4 = 寂靜

foe-none = …
foe-0 = 硬殼 · 輕擊會滑開
foe-1 = 飛影 · 快而脆弱
foe-2 = 齒輪 · 越轉越快
foe-3 = 縫補者 · 替傷者療傷
foe-4 = 凝視 · 拖慢被牠擊中的人
nightmare-0 = 暗流
nightmare-1 = 圖書館員
nightmare-2 = 鐘擺
nightmare-3 = 紙潮
nightmare-4 = 無聲者
nightmare-0-art = { $name } · 一道浪打向所有人
nightmare-1-art = { $name } · 讓所有人的行動重來
nightmare-2-art = { $name } · 重擊生命最多的人
nightmare-3-art = { $name } · 割傷所有人並修補自己
nightmare-4-art = { $name } · 擊中所有人並吞掉夢湧
nightmare-gathers = { $name }正在蓄力 · 夢湧可以打斷
nightmare-gathers-silent = { $name }正在蓄力
nightmare-burdened = { $line } · { $first }
nightmare-burdened-twice = { $line } · { $first } · { $second }
burden-0 = 披甲
burden-1 = 焦躁
burden-2 = 飢餓
burden-3 = 沉重
burden-4 = 懷恨

depth = 深度 { $depth }
depth-boss = 深度 { $depth } · 夢魘
reverie = 幻想 { $amount }
lucidity = 清明 { $amount }
level = Lv { $level }
hit-points = { $hp } / { $max }
bond = 羈絆 · { $cost }
bond-rank = 羈絆 { $rank }
surge = 夢湧
surge-charging = 夢湧 { $percent }%
awaken = 甦醒 +{ $amount }
awaken-locked = 深度 { $depth } 後可甦醒
memories = 記憶 { $found }/{ $total }
continue = 繼續
cancel = 再等等
page-count = { $at } / { $total }

settings = 設定
settings-keys = Tab 與 Enter 可以操作每個按鈕。1 到 4 加深羈絆，B 切換羈絆的加深方式，空白鍵釋放夢湧，T 回應等候的人，M 翻閱記憶，J 打開夢之書，O 開啟設定，L 選擇語言，R 播報現況，F11 切換全螢幕。
settings-gamepad = 手把：左搖桿或方向鍵在按鈕之間移動。右側四個按鍵中，下鍵按下按鈕，右鍵返回，左鍵釋放夢湧，上鍵打開夢之書。右搖桿捲動長頁面，Start 開啟設定，Select 回應等候的人。
setting-bonds = 羈絆 · { $value }
bonds-themselves = 自己加深
bonds-by-hand = 只由你加深
setting-awakening = 甦醒 · { $value }
awakening-first = 第一次由你決定
awakening-by-hand = 只由你決定
awakening-itself = 受困 { $hours } 小時後自動
setting-language = 語言 · { $value }
setting-language-system = 語言 · { $value }，跟隨系統
languages-title = 語言
language-system = 跟隨系統 · { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· AI 翻譯
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· 使用中
    }
language-one = { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· AI 翻譯
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· 使用中
    }
setting-music = 音樂 · { $percent ->
        [0] 關閉
       *[other] { $percent }%
    }
setting-effects = 音效 · { $percent ->
        [0] 關閉
       *[other] { $percent }%
    }
setting-text-size = 文字大小 · { $percent }%
setting-motion = 動態效果 · { $value }
motion-full = 完整
motion-calm = 平靜
setting-talk = 閒聊 · { $value }
talk-on = 隨他們
talk-off = 不聊
setting-news = 播報 · { $value }
news-on = 朗讀
news-off = 靜音
news-depth = 深度 { $depth }。
news-nightmare = 夢魘：{ $name }。
news-nightmare-beaten = 夢魘已平息。
news-fell = 四人倒下了。
news-memory = 一段記憶回來了：{ $title }。
news-keepsake = 找到一件紀念物。
news-awoke = 夢者醒來了：清明 +{ $amount }。
news-hero = { $name }：{ $health }。
health-well = 安好
health-hurt = 受傷
health-badly = 重傷
health-fallen = 倒下
setting-screen = 畫面 · { $value }
screen-window = 視窗
screen-full = 全螢幕
save-copy = 複製存檔
save-paste = 貼上存檔
copy-title = 帶著走
copy-done = 存檔已經在剪貼簿裡，是一長行文字。把它存進筆記，或傳給自己。想在另一個瀏覽器或另一台電腦繼續時，在那裡複製這段文字，再到設定選「貼上存檔」。
copy-failed = 無法使用剪貼簿，所以沒有複製任何東西。
paste-title = 要繼續另一場夢嗎？
paste-pasted = 貼上的夢：深度 { $depth }，記憶 { $memories }，甦醒 { $awakenings } 次。
paste-ours = 這一場夢：深度 { $depth }，記憶 { $memories }，甦醒 { $awakenings } 次。
paste-hint = 貼上的夢會取代這一場。這一場會以另一個名稱留在存檔旁邊。
paste-replace = 繼續那場夢
paste-refused = 這場夢不變
paste-nothing = 剪貼簿裡沒有存檔，或遊戲沒有獲准讀取。請先複製一份存檔，瀏覽器詢問時請選允許。
paste-damaged = 這段文字已損壞，或只是存檔的一部分。請重新複製完整的文字。
paste-newer = 這份存檔來自較新版本的遊戲。請先更新這一個。
version = 版本 { $number }

intro-title = 你睡著了
intro-text = 你不記得自己是何時躺下的。黑暗中有四個人影在等你，每一個都有你的臉。「往下走，」最勇敢的那個說，「我們弄丟的東西，在更深的地方。」
intro-hint = 他們會自己戰鬥、下沉，也會用幻想加深羈絆，你離開時也不會停。你隨時可以親手加深羈絆，夢湧蓄滿時按下它。

notice-title = 關於你的存檔
notice-not-saving = 遊戲目前無法寫入存檔，關閉後進度可能會遺失。
notice-set-aside = 無法讀取你的存檔。它仍以另一個檔名留在存檔資料夾裡，遊戲已重新開始。
notice-set-aside-browser = 無法讀取你的存檔。這個瀏覽器仍以另一個名稱保留著它，遊戲已重新開始。
notice-already-open = 遊戲已經在另一個視窗開啟，在這個視窗的進度不會儲存。

journal-title = 你離開的時候
journal-time = 夢持續了{ $hours ->
        [0] {""}
       *[other] {" "}{ $hours } 小時
    } { $minutes } 分鐘。
journal-awakenings = 夢者醒來 { $count } 次，又再睡去。清明 +{ $lucidity }
journal-depth = 從深度 { $from } 到深度 { $to }。
journal-victories = 平息了 { $count } 群暗影。
journal-falls = { $count ->
        [0] 隊伍從未倒下。
       *[other] 隊伍倒下 { $count } 次，又站了起來。
    }
journal-gains = 幻想 +{ $reverie } · 等級 +{ $levels }
journal-bonds = 羈絆加深了 { $count } 次。
journal-keepsakes = 找到 { $count } 件紀念物。

keepsakes-title = 紀念物 · { $hero }
keepsakes-hint = 每個人可以戴一件。夢魘必定會留下一件。甦醒時，只有戴著的會留下。
keepsakes-worn = 戴著
keepsakes-bag = 袋中 · { $count }/{ $most }
keepsake-none = +
keepsake-let-go = 放手 · { $amount }
keepsake-0 = { $rarity }的懷錶 · 行動加快 { $percent }%
keepsake-1 = { $rarity }的音樂盒 · 絕技 +{ $percent }%
keepsake-2 = { $rarity }的信 · 每次行動回復 { $percent }%
keepsake-3 = { $rarity }的燈籠 · 夢湧 +{ $percent }%
keepsake-4 = { $rarity }的硬幣 · 幻想 +{ $percent }%
rarity-0 = 褪色
rarity-1 = 清晰
rarity-2 = 鮮明

book = 夢之書
book-foes = 敵人
book-rested = 已平息 { $count }
book-nightmare = 已平息 { $count } · 打斷絕技 { $broken }
burdens-title = 負擔
burdens-hint = 從深度 110 起，每隻夢魘背著一種負擔；從 160 起背著兩種。
burden-0-does = { $name } · 受到的傷害減少三分之一，夢湧除外
burden-1-does = { $name } · 更常為絕技蓄力
burden-2-does = { $name } · 靠擊中的傷害恢復生命
burden-3-does = { $name } · 被擊中的人行動變慢
burden-4-does = { $name } · 生命越少，打得越重
book-finds = 紀念物
book-found = { $rarity } · { $count }
find-0 = 懷錶
find-1 = 音樂盒
find-2 = 信
find-3 = 燈籠
find-4 = 硬幣
book-goals = 目標
goal-progress = { $done } / { $goal }
goal-reached = 已達成
awoke = 夢者醒來，又再睡去 · 清明 +{ $lucidity }
goal-told = 達成目標 · { $goal }
goals-told = 達成 { $count } 個目標 · 寫在夢之書裡
goal-0 = 通過深度 { $goal }
goal-1 = 通過深度 { $goal }
goal-2 = 通過深度 { $goal }
goal-3 = 甦醒 { $goal } 次
goal-4 = 甦醒 { $goal } 次
goal-5 = 找回全部 { $goal } 段記憶
goal-6 = 真正醒來
goal-7 = 用夢湧打斷每一隻夢魘的絕技
goal-8 = 每一種敵人都平息一百個
goal-9 = 平息 { $goal } 隻夢魘
goal-10 = 找到每一種紀念物：褪色、清晰與鮮明
goal-11 = 把每一項領悟學到底
goal-12 = 通過深度 { $goal }
goal-13 = 通過深度 { $goal }
goal-14 = 通過深度 { $goal }
goal-15 = 甦醒 { $goal } 次
goal-16 = 平息 { $goal } 隻夢魘
goal-17 = { $goal } 種負擔的夢魘各平息一隻

meeting-waits = { $name }在等 · { $secs } 秒
meeting-answer = { $answer } · { $gift }
meeting-told = { $name } · { $gift }
meeting-went-by = { $name }離開了 · { $gift }
gift-reverie = 幻想 +{ $amount }
gift-surge = 夢湧充滿
gift-health = 所有人恢復生命
gift-keepsake = 一件紀念物
gift-dare = 更難的一戰，幻想 +{ $amount }
book-meetings = 相遇
book-met = { $first } { $firsts } · { $second } { $seconds } · 沒有回應 { $none }
meeting-0 = 沒有影子的孩子
meeting-0-text = 一個孩子在找自己的影子。他說影子跑在前面，不肯等。
meeting-0-0 = 陪他一起找
meeting-0-1 = 把你的借給他
meeting-1 = 夜行列車
meeting-1-text = 一列火車停在沒有鐵軌的地方。車門開著，裡面亮著燈。
meeting-1-0 = 在座位上休息
meeting-1-1 = 拿走遺落的東西
meeting-2 = 售票亭
meeting-2-text = 水底有一座售票亭。售票員招手要你過去。
meeting-2-0 = 買一張單程票
meeting-2-1 = 詢問失物
meeting-3 = 釣魚的人
meeting-3-text = 有人從水底往上釣魚。釣線一直伸到水面。
meeting-3-0 = 一起拉
meeting-3-1 = 買下漁獲
meeting-4 = 逾期的書
meeting-4-text = 一本書翻開著，那一頁寫的是你。早就過了歸還的日子。
meeting-4-0 = 讀下去
meeting-4-1 = 拿去歸還
meeting-5 = 閱讀燈
meeting-5-text = 還有一盞燈亮著。一定有人打算回來。
meeting-5-0 = 在燈下坐坐
meeting-5-1 = 把光帶走
meeting-6 = 停住的鐘
meeting-6-text = 它請你上發條，卻不說為了什麼。
meeting-6-0 = 上發條
meeting-6-1 = 讓它休息
meeting-7 = 園丁
meeting-7-text = 園丁在摘黃銅梨。其中一顆滴答作響。
meeting-7-0 = 嚐嚐那一顆
meeting-7-1 = 幫忙提籃子
meeting-8 = 紙摺的船
meeting-8-text = 一艘坐得下四個人的紙船。上面的墨還沒乾。
meeting-8-0 = 坐上去
meeting-8-1 = 把它拆開
meeting-9 = 寫信的人
meeting-9-text = 有人在寫那些沒有人寄出的信。
meeting-9-0 = 口述一封
meeting-9-1 = 撕掉一封
meeting-10 = 睡著的人
meeting-10-text = 這裡睡著一個長得像你的人。
meeting-10-0 = 守在旁邊
meeting-10-1 = 輕喚一個名字
meeting-11 = 空椅子
meeting-11-text = 空床邊有一把椅子，還是溫的。
meeting-11-0 = 坐下
meeting-11-1 = 看看椅子底下

lessons-title = 領悟
lessons-hint = 學會的東西，每次甦醒後都會留下。花掉的清明，仍會讓隊伍變強。
lessons-left = 可用的清明 · { $left } / { $all }
lesson-0 = { $hero } { $rank }/{ $ranks } · 受到的傷害減少 { $effect }% · { $price ->
        [0] 已學會
       *[other] 清明 { $price }
    }
lesson-1 = { $hero } { $rank }/{ $ranks } · 絕技每擊中一個敵人 +{ $effect }% · { $price ->
        [0] 已學會
       *[other] 清明 { $price }
    }
lesson-2 = { $hero } { $rank }/{ $ranks } · 絕技喚起倒下的同伴，生命 { $effect }% · { $price ->
        [0] 已學會
       *[other] 清明 { $price }
    }
lesson-3 = { $hero } { $rank }/{ $ranks } · 會心一擊的機率 +{ $effect }% · { $price ->
        [0] 已學會
       *[other] 清明 { $price }
    }
lesson-4 = 全隊 { $rank }/{ $ranks } · 新的沉睡從更深 { $effect } 層開始 · { $price ->
        [0] 已學會
       *[other] 清明 { $price }
    }

arts-hint = 每個人都能學會第二項絕技，適合另一種戰鬥。再按一次就換回第一項。
art-0 = { $hero } · 堅守：較輕的一擊，並恢復自己的生命 · { $state }
art-1 = { $hero } · 長槍：全力擊向最強的敵人 · { $state }
art-2 = { $hero } · 餘燼：灼燒所有敵人，治療傷得最重的人 · { $state }
art-3 = { $hero } · 惡作劇：擦傷所有敵人，敵人越多拖得越久 · { $state }
art-price = 清明 { $price }
art-used = 使用中
art-rests = 休息中

awaken-title = 睜開眼睛？
awaken-text = 你會看見那個房間，只有一瞬間。接著睡意會把你帶回水面：深度、等級、羈絆、幻想與袋中的東西都會消失。記憶與戴著的紀念物會留下，並獲得 { $amount } 點清明。
awaken-hint = 每一點清明，都讓隊伍的力量與收穫提高 10%。
awaken-lesson = 這些清明足夠領悟一些東西：再次睡著後，按上方的「清明」。

vows-held = 誓約 ·{ $silence ->
        [0] {""}
       *[other] {" "}沉默
    }{ $solitude ->
        [0] {""}
       *[other] {" "}孤身
    }{ $dread ->
        [0] {""}
       *[other] {" "}畏懼
    }{ $haste ->
        [0] {""}
       *[other] {" "}疾速
    }
vows-hint = 為下一次沉睡立下誓約。每守住一項，那一覺結束時就會得到更多清明。每立一項，敵人也會更早失去耐心。
vow-0 = 沉默 +{ $gain }% · 夢湧不會蓄積 · { $taken ->
        [0] 未立
       *[other] 已立
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 守到深度 { $depth }
    }
vow-1 = 孤身 +{ $gain }% · 戴著的紀念物不起作用 · { $taken ->
        [0] 未立
       *[other] 已立
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 守到深度 { $depth }
    }
vow-2 = 畏懼 +{ $gain }% · 敵人的攻擊重 60% · { $taken ->
        [0] 未立
       *[other] 已立
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 守到深度 { $depth }
    }
vow-3 = 疾速 +{ $gain }% · 敵人的行動快 40% · { $taken ->
        [0] 未立
       *[other] 已立
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 守到深度 { $depth }
    }
surge-silent = 沉默

wake = 醒來
wake-again = 結局
wake-title = 真的要醒來嗎？
wake-text = 那扇門從來沒有上鎖。門後是一個房間，有個人在那裡等了很久。
wake-hint = 夢裡的一切都不會消失。它會從你離開的地方繼續，結局也可以再讀一次。
ending-0-title = 房間
ending-0-text = 月亮是一盞燈，而燈就只是燈。天花板上有一道裂縫，形狀像條河。你從沒見過這麼美的東西。你的手重得像一棟房子。你動了一根手指。
ending-1-title = 最後一頁
ending-1-text = 她站在翻倒的椅子旁，手裡拿著信，正念到鄰居那隻糟糕的貓。「你把它哼完了，」她說，「你從來不哼完的。」你想說對不起，說出口的卻是那首歌。
ending-2-title = 那個笑話
ending-2-text = 後來，有的是時間慢慢說：那場雨、那條路、那個空座位。她說從來就沒有什麼需要原諒的，然後還是原諒了你。她還記得那個笑話。其實並不好笑。你們卻笑到護理師跑來看出了什麼事。
ending-3-title = 那盞燈
ending-3-text = 夜裡，你像每個人一樣睡去。偶爾會有四個人影在那裡等你，每一個都有你的臉。他們一直為你留著燈。「再往下走嗎？」最勇敢的那個問。這一次，你知道回來的路。
sleep-title = 這一覺
sleep-time = 你睡了{ $hours ->
        [0] {""}
       *[other] {" "}{ $hours } 小時
    } { $minutes } 分鐘。
sleep-depth = 最深沉到深度 { $depth }。
sleep-awakenings = { $count ->
        [0] 途中你從未睜開眼睛。
       *[other] 途中你睜開過 { $count } 次眼睛。
    }
credits-title = 永眠
credits-text = 以 Rust 與 Bevy 引擎製作。字體是 LXGW WenKai TC、LXGW WenKai GB 與 Klee One，採用 SIL Open Font License 授權。圖像、鈴聲與那首歌，都由遊戲自己產生。
credits-libraries = 遊戲使用的程式庫與授權，列在隨附的 THIRD-PARTY.html。
credits-thanks = 謝謝你留到最後一小節。

memory-found = 一段記憶回來了
memory-0-title = 椅子
memory-0-text = 床邊有一張椅子。有人在上面坐了太久，坐墊都留下了那個人的形狀。椅背上那件外套，你認得。
memory-1-title = 雨
memory-1-text = 雨打在擋風玻璃上。你正為了什麼事大笑。你好想記起那是什麼事，比想要任何東西都更想。
memory-2-title = 那首歌
memory-2-text = 有個聲音哼著同樣的四個小節，總是停在結尾之前。原來這段時間，你一直踩著那個節奏戰鬥。
memory-3-title = 白光
memory-3-text = 那不是月亮，是天花板上的燈，有好多人俯身探進光裡。「撐住，」他們說。而你卻往下沉了。
memory-4-title = 四張臉
memory-4-text = 握著方向盤的是勇氣。數著秒數的是理性。朝另一個座位伸出手的是慈悲。說了那個笑話的是奇想。他們全都是你。
memory-5-title = 另一個座位
memory-5-text = 他們打開車門時，那個座位是空的。她已經自己爬了出去，是她打電話求救的。她沒事。她沒事。
memory-6-title = 日曆
memory-6-text = 有人一邊劃掉日子，一邊念出聲來，好讓你知道。你聽見了那個數字，黑暗變得非常安靜。
memory-7-title = 信
memory-7-text = 她念給你聽：天氣、八卦、鄰居那隻糟糕的貓。每晚她都用同一句話結尾：「不急。但是我在。」
memory-8-title = 門
memory-8-text = 沉睡的最底層沒有怪物，只有一扇門，而抵著門的人是你自己。你害怕她不會原諒你。
memory-9-title = 最後一小節
memory-9-text = 又是那首歌，這一次它沒有停。你哼出了結尾，而在上方某處，一張椅子翻倒了。現在你隨時都能醒來。這場夢會為你留一盞燈。

talk-0 = 有人在那張椅子上坐了好久好久。
talk-0-answer = 久到坐墊都變了形。我努力不去數。
talk-1 = 我們那時在笑。希望是因為我說了什麼。
talk-1-answer = 通常都是。
talk-2 = 原來我總在第四小節出手，是因為這個。
talk-2-answer = 也難怪你什麼都做不完。
talk-3 = 那從來不是月亮。它不會動。我早該注意到。
talk-3-answer = 你注意到了。你只是沒告訴我們。
talk-4 = 握著方向盤的是我。
talk-4-answer = 是我們大家一起。
talk-5 = 她沒事。讓我再說一次。她沒事。
talk-5-answer = 想說幾次就說幾次。
talk-6 = 我聽見了那個數字。我重新數過。沒有錯。
talk-6-answer = 那我們就別再多添幾天了。
talk-7 = 我想見見那隻貓。
talk-7-answer = 據說牠非常糟糕。
talk-8 = 我一直抵著那扇門。我還以為自己在守著它。
talk-8-answer = 你只是累了。現在可以退開了。
talk-9 = 原來結尾是這樣。我喜歡。
talk-9-answer = 你準備好了就走。
talk-10 = 水只到膝蓋。繼續走。
talk-11 = 如果這裡是淺水區，那泳池的其他部分呢？
talk-11-answer = 在我們下面。全部。
talk-12 = 這裡好安靜。幾乎讓人想睡。
talk-12-answer = 這個好笑。
talk-13 = 這裡每本書都翻開在同一頁。
talk-13-answer = 那一頁好看嗎？
talk-14 = 墨水暈開了。有人在這裡哭過，或者只是海水。
talk-15 = 請安靜。這裡是圖書館。
talk-15-answer = 是牠們先動手的。
talk-16 = 蘋果在滴答作響。我已經不問為什麼了。
talk-17 = 我吃了一顆蘋果。現在我總是早到四分鐘。
talk-18 = 這一切是誰上的發條？
talk-18-answer = 我一直希望你別問。
talk-19 = 這麼多紙頁，卻沒有人寄出過一張。
talk-20 = 被紙割到了。不准笑。
talk-20-answer = 我沒笑。我在摺一艘船。
talk-21 = 把它摺起來，它會浮。讀下去，我們會沉。
talk-22 = 繼續說話，不然這個地方會忘了我們在這裡。
talk-23 = …
talk-23-answer = 你從來沒有安靜過這麼久。
talk-24 = 我聽見自己的心跳。它在打拍子。
talk-25 = 起來。剛才只是練習。
talk-26 = 大家都還在嗎？那就不算太糟。
talk-27 = 現在我們知道了一件之前不知道的事。
talk-28 = 我是故意的。
talk-28-answer = 我們四個都是？
talk-29 = 我們又回到了上面，但清醒了一點。
talk-30 = 等等，這段我知道。我們往下走，對吧？
talk-30-answer = 往下。
talk-31 = 你差一點就醒了。沒關係。我們陪你等。
talk-32 = 又是牠。牠什麼都沒學會。我們學會了。
talk-33 = 牠記得我們。看牠站的樣子。
talk-34 = 喔，你好。想我們了嗎？
talk-35 = 待在我後面。
talk-35-answer = 從來沒有人待在你後面過。
talk-36 = 我數過步數了。比上次多。
talk-37 = 如果你累了，我們可以背你一會兒。
talk-38 = 你們覺得，沒人看的時候夢還會繼續嗎？
talk-38-answer = 會的。我數過。
talk-39 = 等我們醒來，我會第一個說對不起。
talk-39-answer = 我們一起說。
