# Eternal Sleep: Japanese (the same ids and variables as en.ftl)

game-title = 永眠
language-name = 日本語

hero-0 = 勇気
hero-1 = 理性
hero-2 = 慈悲
hero-3 = 気まぐれ

stratum-0 = 浅瀬
stratum-1 = 沈んだ図書館
stratum-2 = ぜんまいの果樹園
stratum-3 = 紙の海
stratum-4 = 静寂

foe-none = …
foe-0 = 甲羅 · 軽い攻撃は滑る
foe-1 = はばたき · 速いがもろい
foe-2 = 歯車 · だんだん速く回る
foe-3 = 繕い手 · 仲間の傷を癒やす
foe-4 = まなざし · 当てた相手を遅くする
nightmare-0 = 引き波
nightmare-1 = 司書
nightmare-2 = 振り子
nightmare-3 = 紙の潮
nightmare-4 = 黙する者
nightmare-0-art = { $name } · 全員に波を浴びせる
nightmare-1-art = { $name } · 全員の行動をやり直させる
nightmare-2-art = { $name } · 最も元気な者に重い一撃
nightmare-3-art = { $name } · 全員を切り、自分を繕う
nightmare-4-art = { $name } · 全員を打ち、うねりを呑み込む
nightmare-gathers = { $name }が力を溜めている · うねりで砕ける
nightmare-gathers-silent = { $name }が力を溜めている
nightmare-burdened = { $line } · { $first }
nightmare-burdened-twice = { $line } · { $first } · { $second }
burden-0 = 鎧
burden-1 = 焦り
burden-2 = 飢え
burden-3 = 重み
burden-4 = 恨み

depth = 深度 { $depth }
depth-boss = 深度 { $depth } · 悪夢
reverie = 夢想 { $amount }
lucidity = 明晰 { $amount }
level = Lv { $level }
hit-points = { $hp } / { $max }
bond = 絆 · { $cost }
bond-rank = 絆 { $rank }
surge = うねり
surge-charging = うねり { $percent }%
awaken = 目覚め +{ $amount }
awaken-locked = 深度 { $depth } の先で目覚め
memories = 記憶 { $found }/{ $total }
continue = 続ける
cancel = まだ
page-count = { $at } / { $total }

settings = 設定
settings-keys = Tab と Enter ですべてのボタンを使えます。1 から 4 で絆を深め、B で深め方を切り替え、スペースでうねりを放ちます。T は待っている相手、M は記憶、J は夢の本、O はこの設定、L は言語、R は今の様子、F11 は全画面です。
settings-gamepad = ゲームパッド：左スティックか十字キーでボタンを移ります。右側の四つのボタンは、下で押し、右で戻り、左でうねりを放ち、上で夢の本を開きます。右スティックで長いページを動かし、Start でこの設定、Select で待っている相手を開きます。
setting-bonds = 絆 · { $value }
bonds-themselves = 自然に深まる
bonds-by-hand = 手動のみ
setting-awakening = 目覚め · { $value }
awakening-first = 最初の一度は手動
awakening-by-hand = 手動のみ
awakening-itself = { $hours } 時間進めないとき
setting-language = 言語 · { $value }
setting-language-system = 言語 · { $value }（システムに合わせる）
languages-title = 言語
language-system = システムに合わせる · { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· AI翻訳
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· 使用中
    }
language-one = { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· AI翻訳
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· 使用中
    }
setting-music = 音楽 · { $percent ->
        [0] オフ
       *[other] { $percent }%
    }
setting-effects = 効果音 · { $percent ->
        [0] オフ
       *[other] { $percent }%
    }
setting-text-size = 文字の大きさ · { $percent }%
setting-motion = 動き · { $value }
motion-full = すべて
motion-calm = 穏やか
setting-talk = おしゃべり · { $value }
talk-on = 気の向くまま
talk-off = しない
setting-news = 読み上げ · { $value }
news-on = する
news-off = しない
news-depth = 深度 { $depth }。
news-nightmare = 悪夢：{ $name }。
news-nightmare-beaten = 悪夢を鎮めた。
news-fell = 四人が倒れた。
news-memory = 記憶が一つ戻った：{ $title }。
news-keepsake = 形見を一つ見つけた。
news-awoke = 夢見る人は目を覚ました：明晰 +{ $amount }。
news-hero = { $name }：{ $health }。
health-well = 元気
health-hurt = 傷あり
health-badly = 重傷
health-fallen = 倒れている
setting-screen = 画面 · { $value }
screen-window = ウィンドウ
screen-full = 全画面
save-copy = セーブをコピー
save-paste = セーブを貼り付け
copy-title = 持っていく
copy-done = セーブは長い一行の文字としてクリップボードに入りました。メモに残すか、自分宛てに送ってください。別のブラウザやパソコンで続けるには、そこでこの文字をコピーし、設定の「セーブを貼り付け」を選びます。
copy-failed = クリップボードを使えなかったため、何もコピーされませんでした。
paste-title = もう一つの夢を続けますか？
paste-pasted = 貼り付けた夢：深度 { $depth }、記憶 { $memories }、目覚め { $awakenings } 回。
paste-ours = この夢：深度 { $depth }、記憶 { $memories }、目覚め { $awakenings } 回。
paste-hint = 貼り付けた夢がこの夢と入れ替わります。この夢は別の名前でセーブの隣に残ります。
paste-replace = そちらを続ける
paste-refused = この夢のまま
paste-nothing = クリップボードにセーブがないか、読み取りが許可されませんでした。先にセーブをコピーし、ブラウザに尋ねられたら許可してください。
paste-damaged = 文字が壊れているか、セーブの一部しかありません。もう一度、全体をコピーしてください。
paste-newer = このセーブは新しいバージョンのゲームのものです。先にこちらを更新してください。
version = バージョン { $number }

intro-title = あなたは眠っている
intro-text = 横になった覚えはない。暗闇で四つの人影が待っている。どれもあなたの顔をしている。「下へ」と、いちばん勇敢な一人が言う。「なくしたものは、もっと下にある」
intro-hint = 四人は自分で戦い、沈み、夢想で絆を深めます。あなたがいない間も続きます。好きなときに自分の手で絆を深め、うねりが満ちたら押してください。

notice-title = セーブについて
notice-not-saving = 現在セーブを書き込めません。ゲームを閉じると、進行が失われるかもしれません。
notice-set-aside = セーブを読み込めませんでした。別の名前でセーブのフォルダに残してあり、新しいゲームが始まっています。
notice-set-aside-browser = セーブを読み込めませんでした。このブラウザが別の名前で残してあり、新しいゲームが始まっています。
notice-already-open = ゲームはすでに別のウィンドウで開いています。このウィンドウでの進行は保存されません。

journal-title = あなたがいない間に
journal-time = 夢は{ $hours ->
        [0] {""}
       *[other] {" "}{ $hours } 時間
    } { $minutes } 分続いた。
journal-awakenings = 夢見る人は { $count } 回目を覚まし、また眠った。明晰 +{ $lucidity }
journal-depth = 深度 { $from } から深度 { $to } へ。
journal-victories = 影の群れを { $count } 組鎮めた。
journal-falls = { $count ->
        [0] 一行は一度も倒れなかった。
       *[other] 一行は { $count } 回倒れ、また立ち上がった。
    }
journal-gains = 夢想 +{ $reverie } · レベル +{ $levels }
journal-bonds = 絆が { $count } 回深まった。
journal-keepsakes = 形見を { $count } 個見つけた。

keepsakes-title = 形見 · { $hero }
keepsakes-hint = 一人が一つ身につけられます。悪夢は必ず一つ残していきます。目覚めると、身につけたものだけが残ります。
keepsakes-worn = 身につけている
keepsakes-bag = 袋の中 · { $count }/{ $most }
keepsake-none = +
keepsake-let-go = 手放す · { $amount }
keepsake-0 = { $rarity }時計 · 行動が { $percent }% 速い
keepsake-1 = { $rarity }オルゴール · 奥義 +{ $percent }%
keepsake-2 = { $rarity }手紙 · 行動ごとに { $percent }% 回復
keepsake-3 = { $rarity }ランタン · うねり +{ $percent }%
keepsake-4 = { $rarity }硬貨 · 夢想 +{ $percent }%
rarity-0 = 色あせた
rarity-1 = 澄んだ
rarity-2 = 鮮やかな

book = 夢の本
book-foes = 敵
book-rested = 鎮めた数 { $count }
book-nightmare = 鎮めた数 { $count } · 砕いた奥義 { $broken }
burdens-title = 重荷
burdens-hint = 深度 110 から悪夢は重荷を一つ、160 からは二つ背負っています。
burden-0-does = { $name } · うねり以外のダメージが三分の一減る
burden-1-does = { $name } · 奥義の力をより頻繁に溜める
burden-2-does = { $name } · 与えたダメージで自分を癒す
burden-3-does = { $name } · 打たれた者の行動が遅れる
burden-4-does = { $name } · 体力が減るほど強く打つ
book-finds = 形見
book-found = { $rarity } · { $count }
find-0 = 時計
find-1 = オルゴール
find-2 = 手紙
find-3 = ランタン
find-4 = 硬貨
book-goals = 目標
goal-progress = { $done } / { $goal }
goal-reached = 達成
awoke = 夢見る人は目を覚まし、また眠った · 明晰 +{ $lucidity }
goal-told = 目標達成 · { $goal }
goals-told = { $count } 個の目標を達成 · 夢の本にあります
goal-0 = 深度 { $goal } を越える
goal-1 = 深度 { $goal } を越える
goal-2 = 深度 { $goal } を越える
goal-3 = { $goal } 回目覚める
goal-4 = { $goal } 回目覚める
goal-5 = { $goal } の記憶をすべて見つける
goal-6 = 本当に目を覚ます
goal-7 = すべての悪夢の奥義をうねりで砕く
goal-8 = どの敵も百体ずつ鎮める
goal-9 = 悪夢を { $goal } 体鎮める
goal-10 = 形見をすべて見つける：色あせた、澄んだ、鮮やかな
goal-11 = すべての学びを最後まで修める
goal-12 = 深度 { $goal } を越える
goal-13 = 深度 { $goal } を越える
goal-14 = 深度 { $goal } を越える
goal-15 = { $goal } 回目覚める
goal-16 = 悪夢を { $goal } 体鎮める
goal-17 = { $goal } つの重荷を背負った悪夢をそれぞれ鎮める

meeting-waits = { $name }が待っている · { $secs } 秒
meeting-answer = { $answer } · { $gift }
meeting-told = { $name } · { $gift }
meeting-went-by = { $name }は去っていった · { $gift }
gift-reverie = 夢想 +{ $amount }
gift-surge = うねりが満ちる
gift-health = 全員が回復する
gift-keepsake = 形見を一つ
gift-dare = 手ごわい戦いで夢想 +{ $amount }
book-meetings = 出会い
book-met = { $first } { $firsts } · { $second } { $seconds } · 返事なし { $none }
meeting-0 = 影のない子
meeting-0-text = 子どもが自分の影を探している。先に走っていって、待ってくれなかったという。
meeting-0-0 = 一緒に探す
meeting-0-1 = 自分の影を貸す
meeting-1 = 夜の列車
meeting-1-text = 線路もないのに列車が止まっている。扉は開き、中に明かりがともっている。
meeting-1-0 = 席で休む
meeting-1-1 = 忘れ物をもらう
meeting-2 = 切符売り場
meeting-2-text = 水の底に切符売り場がある。係の人が手招きしている。
meeting-2-0 = 片道を一枚
meeting-2-1 = 落とし物を尋ねる
meeting-3 = 釣り人
meeting-3-text = 誰かが底から釣りをしている。糸は水面へ伸びている。
meeting-3-0 = 一緒に引く
meeting-3-1 = 獲物を買う
meeting-4 = 返し忘れた本
meeting-4-text = あなたのことを書いたページが開いている。期限はとうに過ぎている。
meeting-4-0 = 続きを読む
meeting-4-1 = 返しにいく
meeting-5 = 読書灯
meeting-5-text = 明かりが一つだけ残っている。誰かが戻るつもりだったのだろう。
meeting-5-0 = 明かりのそばに座る
meeting-5-1 = 明かりを持っていく
meeting-6 = 止まった時計
meeting-6-text = ねじを巻いてほしいという。何のためかは言わない。
meeting-6-0 = ねじを巻く
meeting-6-1 = 休ませておく
meeting-7 = 庭師
meeting-7-text = 庭師が真鍮の梨を摘んでいる。一つだけ時を刻んでいる。
meeting-7-0 = それを味わう
meeting-7-1 = かごを運ぶ
meeting-8 = 折り紙の舟
meeting-8-text = 四人乗れる紙の舟。インクはまだ乾いていない。
meeting-8-0 = 乗りこむ
meeting-8-1 = 広げてみる
meeting-9 = 手紙を書く人
meeting-9-text = 誰も出さない手紙を書いている人がいる。
meeting-9-0 = 一通頼む
meeting-9-1 = 一通破る
meeting-10 = 眠る人
meeting-10-text = あなたに似た誰かが眠っている。
meeting-10-0 = 見守る
meeting-10-1 = 名前をささやく
meeting-11 = 空の椅子
meeting-11-text = 空の寝台のそばに椅子がある。まだ温かい。
meeting-11-0 = 座る
meeting-11-1 = 下をのぞく

lessons-title = 学び
lessons-hint = 学んだことは、何度目覚めても残ります。ここで使った明晰も、一行を強くし続けます。
lessons-left = 使える明晰 · { $left } / { $all }
lesson-0 = { $hero } { $rank }/{ $ranks } · 受けるダメージ -{ $effect }% · { $price ->
        [0] 修了
       *[other] 明晰 { $price }
    }
lesson-1 = { $hero } { $rank }/{ $ranks } · 奥義が当たる敵一体ごとに +{ $effect }% · { $price ->
        [0] 修了
       *[other] 明晰 { $price }
    }
lesson-2 = { $hero } { $rank }/{ $ranks } · 奥義で倒れた仲間が体力 { $effect }% で起きる · { $price ->
        [0] 修了
       *[other] 明晰 { $price }
    }
lesson-3 = { $hero } { $rank }/{ $ranks } · 会心の確率 +{ $effect }% · { $price ->
        [0] 修了
       *[other] 明晰 { $price }
    }
lesson-4 = 全員 { $rank }/{ $ranks } · 新しい眠りが { $effect } 深く始まる · { $price ->
        [0] 修了
       *[other] 明晰 { $price }
    }

arts-hint = それぞれ、別の戦いに向いた二つ目の奥義を学べます。もう一度押すと、一つ目に戻ります。
art-0 = { $hero } · 不動：軽い一撃、自分の体力が戻る · { $state }
art-1 = { $hero } · 槍：すべてを最も強い敵へ · { $state }
art-2 = { $hero } · 残り火：敵全体を焼き、最も傷ついた仲間を癒す · { $state }
art-3 = { $hero } · いたずら：敵全体にかすり傷、数が多いほど遅らせる · { $state }
art-price = 明晰 { $price }
art-used = 使用中
art-rests = 休み

awaken-title = 目を開けますか？
awaken-text = ほんの一瞬、部屋が見えます。そして眠りがあなたを水面へ連れ戻します。深度、レベル、絆、夢想、袋の中身は消えます。記憶と身につけたものは残り、明晰を { $amount } 得ます。
awaken-hint = 明晰 1 につき、一行の強さも得るものも 10% 増えます。
awaken-lesson = 何かを学ぶのに足ります。また眠ったら、上の「明晰」を押してください。

vows-held = 誓い ·{ $silence ->
        [0] {""}
       *[other] {" "}沈黙
    }{ $solitude ->
        [0] {""}
       *[other] {" "}孤独
    }{ $dread ->
        [0] {""}
       *[other] {" "}畏れ
    }{ $haste ->
        [0] {""}
       *[other] {" "}疾さ
    }
vows-hint = 次の眠りへの誓い。守った分だけ、眠りの終わりに得る明晰が増えます。誓いひとつごとに、敵もより早く痺れを切らします。
vow-0 = 沈黙 +{ $gain }% · うねりが満ちない · { $taken ->
        [0] まだ
       *[other] 誓った
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 深度 { $depth } まで守った
    }
vow-1 = 孤独 +{ $gain }% · 身につけたものが働かない · { $taken ->
        [0] まだ
       *[other] 誓った
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 深度 { $depth } まで守った
    }
vow-2 = 畏れ +{ $gain }% · 敵の攻撃が 60% 重い · { $taken ->
        [0] まだ
       *[other] 誓った
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 深度 { $depth } まで守った
    }
vow-3 = 疾さ +{ $gain }% · 敵の行動が 40% 速い · { $taken ->
        [0] まだ
       *[other] 誓った
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 深度 { $depth } まで守った
    }
surge-silent = 沈黙

wake = 目を覚ます
wake-again = 結末
wake-title = 本当に目を覚ましますか？
wake-text = 扉に鍵がかかっていたことは一度もない。その向こうには部屋があり、誰かが長いあいだ待っている。
wake-hint = 夢の中のものは何も失われません。離れたところから続き、結末はまた読めます。
ending-0-title = 部屋
ending-0-text = 月は明かりで、明かりはただの明かりだ。天井に、川の形をしたひびがある。こんなに美しいものは見たことがない。手は家のように重い。あなたは指を一本動かす。
ending-1-title = 最後のページ
ending-1-text = 倒れた椅子のそばに彼女が立っている。手には手紙、隣の家のひどい猫の話の途中だった。「歌い終えたね」と彼女は言う。「いつも最後まで歌わないのに」ごめんと言いたかった。出てきたのは、あの歌だった。
ending-2-title = あの冗談
ending-2-text = それからは、何を話す時間もある。雨のこと、道のこと、空の座席のこと。許すことなんて最初からなかった、と彼女は言い、それでも許してくれる。あの冗談もまだ覚えていた。出来はよくなかった。二人で笑っていると、看護師が何事かと見に来る。
ending-3-title = 明かり
ending-3-text = 夜、あなたはみんなと同じように眠る。ときどき四つの人影が待っていて、どれもあなたの顔をしている。明かりはつけたままにしてくれている。「もっと下へ？」と、いちばん勇敢な一人が聞く。今度は、帰り道を知っている。
sleep-title = この眠り
sleep-time = あなたは{ $hours ->
        [0] {""}
       *[other] {" "}{ $hours } 時間
    } { $minutes } 分眠った。
sleep-depth = いちばん深いところは深度 { $depth }。
sleep-awakenings = { $count ->
        [0] 途中で目を開けたことは一度もなかった。
       *[other] 途中で { $count } 回目を開けた。
    }
credits-title = 永眠
credits-text = Rust と Bevy エンジンで作りました。文字は LXGW WenKai TC、LXGW WenKai GB、Klee One で、SIL Open Font License によるものです。絵も、鐘の音も、あの歌も、ゲーム自身が作り出しています。
credits-libraries = 使用しているライブラリとライセンスは、ゲームに付属の THIRD-PARTY.html にあります。
credits-thanks = 最後の一小節まで、ありがとうございました。

memory-found = 記憶が一つ戻った
memory-0-title = 椅子
memory-0-text = ベッドのそばに椅子がある。誰かがずっと座っていたので、座面がその人の形になっている。背にかかったあの上着を、あなたは知っている。
memory-1-title = 雨
memory-1-text = フロントガラスに雨。あなたは何かに笑っていた。何だったのか思い出したい。ほかの何を望むよりも。
memory-2-title = あの歌
memory-2-text = 誰かの声が同じ四小節を口ずさみ、いつも終わりの手前で止まる。あなたはずっと、その拍子で戦っていた。
memory-3-title = 白い光
memory-3-text = 月ではない。天井の明かりと、それをのぞき込む人たち。「しっかりして」と声がした。あなたは、下へ沈んでいった。
memory-4-title = 四つの顔
memory-4-text = ハンドルを握っていた勇気。秒を数えていた理性。隣の座席へ手を伸ばした慈悲。冗談を言った気まぐれ。みんな、あなただった。
memory-5-title = 隣の座席
memory-5-text = 扉が開けられたとき、そこは空だった。彼女はもう自分で外へ出ていた。助けを呼んだのは彼女だった。彼女は無事だ。彼女は無事だ。
memory-6-title = 暦
memory-6-text = 誰かが、あなたに分かるように、声に出して日付を消していく。その数が聞こえて、暗闇はとても静かになる。
memory-7-title = 手紙
memory-7-text = 彼女が読んでくれる。天気、うわさ話、隣の家のひどい猫。毎晩、同じ言葉で終わる。「急がなくていいよ。でも、ここにいるから」
memory-8-title = 扉
memory-8-text = 眠りの底に怪物はいない。扉があるだけで、それを押さえているのはあなただ。彼女が許してくれないのが怖かった。
memory-9-title = 最後の一小節
memory-9-text = またあの歌。今度は止まらない。あなたは終わりを口ずさみ、どこか上のほうで椅子が倒れる。もう、いつでも目を覚ませる。夢は明かりをつけたままにしておく。

talk-0 = あの椅子に、誰かがとても長く座っていたのね。
talk-0-answer = クッションがへこむほどにね。数えないようにしている。
talk-1 = 笑ってたんだ。わたしの言ったことでだといいな。
talk-1-answer = たいていそうだ。
talk-2 = それでいつも四小節目に斬っていたのか。
talk-2-answer = 何ひとつ終わらせないのも、それでだね。
talk-3 = 月ではなかった。動かないのだから。気づくべきだった。
talk-3-answer = 気づいていたでしょう。言わなかっただけで。
talk-4 = ハンドルを握っていたのは俺だ。
talk-4-answer = みんなで握っていたのよ。
talk-5 = 彼女は無事。もう一度言わせて。彼女は無事。
talk-5-answer = 好きなだけ言うといい。
talk-6 = 数を聞いた。数え直した。合っている。
talk-6-answer = じゃあ、これ以上よけいな日を足さないようにしよう。
talk-7 = あの猫に会ってみたい。
talk-7-answer = 聞くかぎり、ひどい猫だ。
talk-8 = ずっとあの扉にもたれていた。守っているつもりだった。
talk-8-answer = 疲れていたのよ。もう離れていいの。
talk-9 = そうやって終わるんだ。気に入った。
talk-9-answer = いつでもいいぞ。
talk-10 = 水は膝までしかない。進むぞ。
talk-11 = ここが浅いほうなら、残りのプールはどこ？
talk-11-answer = 私たちの下だ。全部。
talk-12 = ここは静かね。眠ってしまいそう。
talk-12-answer = うまいこと言うね。
talk-13 = ここの本は、どれも同じページが開いている。
talk-13-answer = いいページ？
talk-14 = インクがにじんでいる。誰かが泣いたのか、ただの海なのか。
talk-15 = お静かに。ここは図書館だよ。
talk-15-answer = 先に始めたのはあっちだ。
talk-16 = りんごが時を刻んでいる。理由を聞くのはやめた。
talk-17 = りんごをひとつ食べたら、いつも四分早くなっちゃった。
talk-18 = これのぜんまいは誰が巻いているんだ？
talk-18-answer = 聞かないでほしかった。
talk-19 = こんなにたくさんの紙。なのに誰も一枚も出さなかった。
talk-20 = 紙で切った。笑うな。
talk-20-answer = 笑ってないよ。舟を折ってるの。
talk-21 = 折れば浮く。読めば沈む。
talk-22 = 話し続けて。ここは私たちがいることを忘れてしまうから。
talk-23 = …
talk-23-answer = 君がこんなに長く黙っていたことはない。
talk-24 = 自分の心臓が聞こえる。拍子を刻んでいる。
talk-25 = 立て。今のは練習だ。
talk-26 = みんないる？それなら、そう悪くなかったわ。
talk-27 = これで、さっきまで知らなかったことを知った。
talk-28 = わざとだよ。
talk-28-answer = 四人ともか？
talk-29 = また上に戻った。それでも少し澄んでいる。
talk-30 = 待って、ここ知ってる。下に行くんだよね？
talk-30-answer = 下だ。
talk-31 = もう少しで目が覚めるところだったのね。大丈夫。一緒に待つわ。
talk-32 = またこいつか。向こうは何も学んでいない。俺たちは学んだ。
talk-33 = 向こうも覚えている。あの構えを見るといい。
talk-34 = やあ、久しぶり。寂しかった？
talk-35 = 俺の後ろにいろ。
talk-35-answer = 後ろにいたことなんて、誰も一度もないよ。
talk-36 = 歩数を数えた。前より増えている。
talk-37 = 疲れたなら、しばらく私たちが運ぶわ。
talk-38 = 誰も見ていないときも、夢は続いてると思う？
talk-38-answer = 続いている。数えたから。
talk-39 = 目が覚めたら、最初にごめんねと言うのは私。
talk-39-answer = 一緒に言おう。
