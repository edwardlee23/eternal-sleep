# Eternal Sleep: Korean (the same ids and variables as en.ftl)

game-title = 영원한 잠
language-name = 한국어

hero-0 = 용기
hero-1 = 이성
hero-2 = 자비
hero-3 = 변덕

stratum-0 = 얕은 물
stratum-1 = 가라앉은 도서관
stratum-2 = 태엽 과수원
stratum-3 = 종이 바다
stratum-4 = 고요

foe-none = …
foe-0 = 등껍질 · 약한 공격은 미끄러진다
foe-1 = 날갯짓 · 빠르지만 여리다
foe-2 = 톱니바퀴 · 점점 빨리 돈다
foe-3 = 수선공 · 다친 동료를 치유한다
foe-4 = 응시 · 맞힌 상대를 느리게 한다
nightmare-0 = 이안류
nightmare-1 = 사서
nightmare-2 = 진자
nightmare-3 = 종이 물결
nightmare-4 = 고요한 자
nightmare-0-art = { $name } · 모두에게 파도를 덮친다
nightmare-1-art = { $name } · 모두의 차례를 처음으로 되돌린다
nightmare-2-art = { $name } · 가장 성한 자에게 큰 일격
nightmare-3-art = { $name } · 모두를 베고 제 상처를 깁는다
nightmare-4-art = { $name } · 모두를 치고 너울을 삼킨다
nightmare-gathers = { $name } · 힘을 모은다 · 너울로 끊을 수 있다
nightmare-gathers-silent = { $name } · 힘을 모은다
nightmare-burdened = { $line } · { $first }
nightmare-burdened-twice = { $line } · { $first } · { $second }
burden-0 = 갑옷
burden-1 = 조급
burden-2 = 굶주림
burden-3 = 무게
burden-4 = 앙심

depth = 깊이 { $depth }
depth-boss = 깊이 { $depth } · 악몽
reverie = 몽상 { $amount }
lucidity = 자각 { $amount }
level = Lv { $level }
hit-points = { $hp } / { $max }
bond = 유대 · { $cost }
bond-rank = 유대 { $rank }
surge = 너울
surge-charging = 너울 { $percent }%
awaken = 깨어나기 +{ $amount }
awaken-locked = 깊이 { $depth } 이후 깨어남
memories = 기억 { $found }/{ $total }
continue = 계속
cancel = 아직
page-count = { $at } / { $total }

settings = 설정
settings-keys = Tab과 Enter로 모든 버튼에 닿습니다. 1~4는 유대를 깊게 하고, B는 누가 유대를 깊게 할지 정하며, Space는 너울을 풀어놓습니다. T는 기다리는 이에게로, M은 기억, J는 책, O는 이 설정, L은 언어를 엽니다. R은 지금 형편을 알려 줍니다. F11은 전체 화면입니다.
settings-gamepad = 게임패드: 왼쪽 스틱이나 십자 키로 버튼 사이를 옮겨 다닙니다. 오른쪽 네 버튼 가운데 아래는 누르기, 오른쪽은 돌아가기, 왼쪽은 너울 풀기, 위는 책 열기입니다. 오른쪽 스틱은 긴 페이지를 움직이고, Start는 이 설정을, Select는 기다리는 이를 엽니다.
setting-bonds = 유대 · { $value }
bonds-themselves = 스스로 깊어짐
bonds-by-hand = 직접만
setting-awakening = 깨어남 · { $value }
awakening-first = 처음만 직접
awakening-by-hand = 직접만
awakening-itself = { $hours }시간 막히면
setting-language = 언어 · { $value }
setting-language-system = 언어 · { $value }, 시스템 설정
languages-title = 언어
language-system = 시스템 설정 · { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· AI 번역
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· 사용 중
    }
language-one = { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· AI 번역
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· 사용 중
    }
setting-music = 음악 · { $percent ->
        [0] 끔
       *[other] { $percent }%
    }
setting-effects = 효과음 · { $percent ->
        [0] 끔
       *[other] { $percent }%
    }
setting-text-size = 글자 크기 · { $percent }%
setting-motion = 움직임 · { $value }
motion-full = 전부
motion-calm = 차분히
setting-talk = 대화 · { $value }
talk-on = 마음 내킬 때
talk-off = 안 함
setting-news = 소식 읽기 · { $value }
news-on = 소리 내어
news-off = 조용히
news-depth = 깊이 { $depth }.
news-nightmare = 악몽: { $name }.
news-nightmare-beaten = 악몽을 잠재웠다.
news-fell = 넷이 쓰러졌다.
news-memory = 기억이 돌아왔다: { $title }.
news-keepsake = 정표를 하나 찾았다.
news-awoke = 꿈꾸는 이가 깨어났다: 자각 +{ $amount }.
news-hero = { $name }: { $health }.
health-well = 멀쩡함
health-hurt = 다침
health-badly = 크게 다침
health-fallen = 쓰러짐
setting-screen = 화면 · { $value }
screen-window = 창
screen-full = 전체
save-copy = 저장 복사
save-paste = 저장 붙여넣기
copy-title = 가지고 가기
copy-done = 저장이 긴 한 줄의 글로 클립보드에 담겼습니다. 메모에 두거나 자신에게 보내 두세요. 다른 브라우저나 다른 컴퓨터에서 이어 하려면 그곳에 글을 복사하고 설정에서 저장 붙여넣기를 고르세요.
copy-failed = 클립보드를 쓸 수 없어 아무것도 복사하지 못했습니다.
paste-title = 다른 꿈으로 이어 갈까요?
paste-pasted = 붙여넣은 꿈: 깊이 { $depth }, 기억 { $memories }, 깨어남 { $awakenings }.
paste-ours = 지금의 꿈: 깊이 { $depth }, 기억 { $memories }, 깨어남 { $awakenings }.
paste-hint = 붙여넣은 꿈이 이 꿈을 대신합니다. 이 꿈은 다른 이름으로 저장 옆에 남겨 둡니다.
paste-replace = 그 꿈으로
paste-refused = 이 꿈에 남기
paste-nothing = 클립보드에 저장이 없거나, 게임이 들여다보도록 허락받지 못했습니다. 먼저 저장을 복사하고, 브라우저가 물으면 허락해 주세요.
paste-damaged = 글이 손상되었거나 저장의 일부뿐입니다. 전부 다시 복사해 주세요.
paste-newer = 더 새로운 버전의 게임에서 온 저장입니다. 먼저 이 게임을 업데이트해 주세요.
version = 버전 { $number }

intro-title = 당신은 잠들어 있다
intro-text = 언제 누웠는지 기억나지 않는다. 어둠 속에서 네 사람이 기다리고, 모두 당신의 얼굴을 하고 있다. "아래로." 가장 용감한 이가 말한다. "우리가 잃은 것은 더 아래에 있어."
intro-hint = 넷은 당신이 없는 동안에도 스스로 싸우고, 가라앉고, 몽상으로 유대를 깊게 합니다. 원할 때 직접 유대를 깊게 하고, 너울이 차면 누르세요.

notice-title = 저장에 대하여
notice-not-saving = 지금은 게임이 저장을 쓸 수 없습니다. 닫으면 진행이 사라질 수 있습니다.
notice-set-aside = 저장을 읽을 수 없었습니다. 저장 폴더에 다른 이름으로 남아 있으며, 새 게임이 시작되었습니다.
notice-set-aside-browser = 저장을 읽을 수 없었습니다. 이 브라우저에 다른 이름으로 남아 있으며, 새 게임이 시작되었습니다.
notice-already-open = 게임이 이미 다른 창에서 열려 있습니다. 이 창에서 하는 일은 저장되지 않습니다.

journal-title = 당신이 없는 동안
journal-time = 꿈은 { $hours ->
        [0] {""}
       *[other] {" "}{ $hours }시간
    } { $minutes ->
       *[other] { $minutes }분
    } 동안 이어졌다.
journal-awakenings = { $count ->
       *[other] 꿈꾸는 이는 { $count }번 깨어났다가 다시 잠들었다. 자각 +{ $lucidity }
    }
journal-depth = 깊이 { $from }에서 깊이 { $to }까지.
journal-victories = { $count ->
       *[other] 그림자 무리 { $count }개를 잠재웠다.
    }
journal-falls = { $count ->
        [0] 일행은 한 번도 쓰러지지 않았다.
       *[other] 일행은 { $count }번 쓰러졌다가 다시 일어났다.
    }
journal-gains = 몽상 +{ $reverie } · 레벨 +{ $levels }
journal-bonds = { $count ->
       *[other] 유대가 { $count }번 깊어졌다.
    }
journal-keepsakes = { $count ->
       *[other] 정표 { $count }개를 찾았다.
    }

keepsakes-title = 정표 · { $hero }
keepsakes-hint = 한 사람이 하나씩 지닐 수 있습니다. 악몽은 언제나 하나를 남기고 갑니다. 깨어나면 지닌 것만 남습니다.
keepsakes-worn = 지닌 것
keepsakes-bag = 가방 속 · { $count }/{ $most }
keepsake-none = +
keepsake-let-go = 놓아주기 · { $amount }
keepsake-0 = { $rarity } 시계 · 행동 { $percent }% 빠름
keepsake-1 = { $rarity } 오르골 · 기술 +{ $percent }%
keepsake-2 = { $rarity } 편지 · 매 턴 { $percent }% 회복
keepsake-3 = { $rarity } 등불 · 너울 +{ $percent }%
keepsake-4 = { $rarity } 동전 · 몽상 +{ $percent }%
rarity-0 = 바랜
rarity-1 = 맑은
rarity-2 = 선명한

book = 책
book-foes = 적
book-rested = 잠재움 { $count }
book-nightmare = 잠재움 { $count } · 끊음 { $broken }
burdens-title = 짐
burdens-hint = 깊이 110부터 모든 악몽이 짐을 하나, 160부터는 둘을 짊어집니다.
burden-0-does = { $name } · 너울 외의 피해를 삼분의 일 덜 받는다
burden-1-does = { $name } · 기술을 위해 더 자주 힘을 모은다
burden-2-does = { $name } · 때린 만큼 회복한다
burden-3-does = { $name } · 맞은 자는 시간을 잃는다
burden-4-does = { $name } · 체력이 적을수록 세게 친다
book-finds = 정표
book-found = { $rarity } · { $count }
find-0 = 시계
find-1 = 오르골
find-2 = 편지
find-3 = 등불
find-4 = 동전
book-goals = 목표
goal-progress = { $done } / { $goal }
goal-reached = 달성
awoke = 꿈꾸는 이가 깨어났다가 다시 잠든다 · 자각 +{ $lucidity }
goal-told = 목표 달성 · { $goal }
goals-told = 목표 { $count }개 달성 · 책에 적혀 있습니다
goal-0 = 깊이 { $goal } 돌파
goal-1 = 깊이 { $goal } 돌파
goal-2 = 깊이 { $goal } 돌파
goal-3 = { $goal }번 깨어나기
goal-4 = { $goal }번 깨어나기
goal-5 = 기억 { $goal }개 모두 찾기
goal-6 = 완전히 깨어나기
goal-7 = 모든 악몽의 기술을 너울로 끊기
goal-8 = 모든 종류의 적을 백씩 잠재우기
goal-9 = 악몽 { $goal }체 잠재우기
goal-10 = 모든 정표 찾기: 바랜, 맑은, 선명한
goal-11 = 모든 가르침을 끝까지 익히기
goal-12 = 깊이 { $goal } 돌파
goal-13 = 깊이 { $goal } 돌파
goal-14 = 깊이 { $goal } 돌파
goal-15 = { $goal }번 깨어나기
goal-16 = 악몽 { $goal }체 잠재우기
goal-17 = { $goal }가지 짐을 각각 진 악몽 잠재우기

meeting-waits = { $name } · 기다림 · { $secs }초
meeting-answer = { $answer } · { $gift }
meeting-told = { $name } · { $gift }
meeting-went-by = { $name } · 지나침 · { $gift }
gift-reverie = 몽상 +{ $amount }
gift-surge = 너울이 가득 찼다
gift-health = 모두 회복한다
gift-keepsake = 정표 하나
gift-dare = 더 힘든 싸움, 몽상 +{ $amount }
book-meetings = 만남
book-met = { $first } { $firsts } · { $second } { $seconds } · 지나침 { $none }
meeting-0 = 그림자 없는 아이
meeting-0-text = 아이가 제 그림자를 찾고 있다. 먼저 달려가 버리고 기다려 주지 않았다고 한다.
meeting-0-0 = 함께 찾기
meeting-0-1 = 내 그림자를 빌려주기
meeting-1 = 밤기차
meeting-1-text = 선로도 없이 기차 한 대가 서 있다. 문은 열려 있고, 안에는 불이 켜져 있다.
meeting-1-0 = 자리에서 쉬기
meeting-1-1 = 두고 간 것을 챙기기
meeting-2 = 매표소
meeting-2-text = 물속에 매표소가 하나 서 있다. 역무원이 가까이 오라고 손짓한다.
meeting-2-0 = 편도로 한 장
meeting-2-1 = 분실물을 묻기
meeting-3 = 낚시꾼
meeting-3-text = 누군가 아래에서 낚시를 한다. 낚싯줄은 수면까지 올라가 있다.
meeting-3-0 = 함께 당기기
meeting-3-1 = 잡은 것을 사기
meeting-4 = 반납이 늦은 책
meeting-4-text = 당신에 관한 쪽이 펼쳐진 채 책 한 권이 놓여 있다. 반납 기한이 한참 지났다.
meeting-4-0 = 계속 읽기
meeting-4-1 = 반납하기
meeting-5 = 독서등
meeting-5-text = 등 하나가 아직 켜져 있다. 누군가 돌아올 생각이었나 보다.
meeting-5-0 = 그 불빛 아래 앉기
meeting-5-1 = 불빛을 가져가기
meeting-6 = 멈춘 시계
meeting-6-text = 태엽을 감아 달라고 한다. 무엇을 위해서인지는 말하지 않는다.
meeting-6-0 = 감아 주기
meeting-6-1 = 쉬게 두기
meeting-7 = 정원사
meeting-7-text = 정원사가 놋쇠 배를 딴다. 그중 하나가 째깍거린다.
meeting-7-0 = 그걸 맛보기
meeting-7-1 = 바구니 들어 주기
meeting-8 = 접힌 배
meeting-8-text = 넷이 탈 수 있는 종이배. 거기 적힌 잉크가 아직 마르지 않았다.
meeting-8-0 = 올라타기
meeting-8-1 = 펼쳐 보기
meeting-9 = 편지 쓰는 이
meeting-9-text = 누군가 아무도 부치지 않는 편지를 쓰고 있다.
meeting-9-0 = 한 통 불러 주기
meeting-9-1 = 한 통 찢기
meeting-10 = 잠든 이
meeting-10-text = 당신을 닮은 누군가가 여기 잠들어 있다.
meeting-10-0 = 곁을 지키기
meeting-10-1 = 이름을 속삭이기
meeting-11 = 빈 의자
meeting-11-text = 빈 침대 곁에 의자 하나가 놓여 있다. 아직 따뜻하다.
meeting-11-0 = 앉기
meeting-11-1 = 밑을 보기

lessons-title = 가르침
lessons-hint = 익힌 것은 몇 번을 깨어나도 남습니다. 여기 쓴 자각은 일행을 계속 강하게 합니다.
lessons-left = 쓸 수 있는 자각 · { $left } / { $all }
lesson-0 = { $hero } { $rank }/{ $ranks } · 받는 피해 { $effect }% 감소 · { $price ->
        [0] 익힘
       *[other] { $price } 자각
    }
lesson-1 = { $hero } { $rank }/{ $ranks } · 기술이 맞힌 적 하나마다 +{ $effect }% · { $price ->
        [0] 익힘
       *[other] { $price } 자각
    }
lesson-2 = { $hero } { $rank }/{ $ranks } · 기술이 쓰러진 이를 체력 { $effect }%로 일으킨다 · { $price ->
        [0] 익힘
       *[other] { $price } 자각
    }
lesson-3 = { $hero } { $rank }/{ $ranks } · 급소를 찌를 확률 +{ $effect }% · { $price ->
        [0] 익힘
       *[other] { $price } 자각
    }
lesson-4 = 모두 { $rank }/{ $ranks } · 새 잠이 깊이 { $effect }만큼 더 아래에서 시작 · { $price ->
        [0] 익힘
       *[other] { $price } 자각
    }

arts-hint = 저마다 다른 싸움을 위한 두 번째 기술을 익힐 수 있습니다. 다시 누르면 첫 번째로 돌아갑니다.
art-0 = { $hero } · 버팀: 가벼운 일격, 체력이 돌아온다 · { $state }
art-1 = { $hero } · 창: 가장 강한 적에게 전부를 · { $state }
art-2 = { $hero } · 불씨: 모든 적을 태우고 가장 다친 이를 치유 · { $state }
art-3 = { $hero } · 장난: 모든 적에게 생채기, 무리는 시간을 잃는다 · { $state }
art-price = { $price } 자각
art-used = 사용 중
art-rests = 쉬는 중

awaken-title = 눈을 뜰까요?
awaken-text = 잠시 방이 보일 것입니다. 그러고 나면 잠이 당신을 다시 수면으로 데려갑니다. 깊이, 레벨, 유대, 몽상, 가방은 사라집니다. 기억과 지닌 것은 남고, 자각 { $amount }을 얻습니다.
awaken-hint = 자각 한 점마다 일행이 10% 강해지고, 얻는 것도 그만큼 늘어납니다.
awaken-lesson = 무언가를 익히기에 충분합니다. 다시 잠들면 위쪽의 자각을 누르세요.

vows-held = 서약 ·{ $silence ->
        [0] {""}
       *[other] {" "}침묵
    }{ $solitude ->
        [0] {""}
       *[other] {" "}고독
    }{ $dread ->
        [0] {""}
       *[other] {" "}공포
    }{ $haste ->
        [0] {""}
       *[other] {" "}조급
    }
vows-hint = 다음 잠을 위한 서약입니다. 지킨 서약 하나마다 잠이 끝날 때 그만큼 자각을 더 얻습니다. 서약마다 적도 더 빨리 인내심을 잃습니다.
vow-0 = 침묵 +{ $gain }% · 너울이 차지 않음 · { $taken ->
        [0] 안 함
       *[other] 맹세함
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 깊이 { $depth }까지 지킴
    }
vow-1 = 고독 +{ $gain }% · 지닌 것이 효과 없음 · { $taken ->
        [0] 안 함
       *[other] 맹세함
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 깊이 { $depth }까지 지킴
    }
vow-2 = 공포 +{ $gain }% · 적의 공격 60% 강화 · { $taken ->
        [0] 안 함
       *[other] 맹세함
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 깊이 { $depth }까지 지킴
    }
vow-3 = 조급 +{ $gain }% · 적의 행동 40% 빠름 · { $taken ->
        [0] 안 함
       *[other] 맹세함
    }{ $depth ->
        [0] {""}
       *[other] {" "}· 깊이 { $depth }까지 지킴
    }
surge-silent = 침묵

wake = 깨어나기
wake-again = 결말
wake-title = 완전히 깨어날까요?
wake-text = 문은 한 번도 잠긴 적이 없었다. 그 뒤에는 방이 있고, 그곳에서 오랫동안 기다려 온 누군가가 있다.
wake-hint = 꿈속의 무엇도 사라지지 않습니다. 꿈은 떠난 자리에서 이어지고, 결말은 다시 읽을 수 있습니다.
ending-0-title = 방
ending-0-text = 달은 전등이고, 전등은 그저 전등일 뿐이다. 천장에 강 모양의 금이 하나 있다. 이토록 아름다운 것은 본 적이 없다. 손이 집채만큼 무겁다. 당신은 손가락 하나를 움직인다.
ending-1-title = 마지막 쪽
ending-1-text = 그녀는 쓰러진 의자 곁에 편지를 손에 든 채 서 있다. 이웃집의 고약한 고양이 이야기를 읽다 만 참이다. "끝까지 불렀네." 그녀가 말한다. "한 번도 끝까지 안 부르더니." 미안하다고 말하고 싶다. 입에서 나오는 것은 그 노래다.
ending-2-title = 농담
ending-2-text = 나중에 그 모든 것을 이야기할 시간이 있다. 비, 길, 빈 자리. 용서할 것은 처음부터 아무것도 없었다고 그녀는 말하고, 그래도 당신을 용서한다. 그녀는 아직 그 농담을 기억한다. 좋은 농담은 아니었다. 둘이서 웃다가, 무슨 일인가 싶어 간호사가 들여다본다.
ending-3-title = 불빛
ending-3-text = 밤이면 당신도 남들처럼 잠든다. 이따금 그곳에서 네 사람이 기다리고, 모두 당신의 얼굴을 하고 있다. 그들은 불을 켜 두었다. "더 아래로?" 가장 용감한 이가 묻는다. 이번에는 돌아오는 길을 안다.
sleep-title = 이번 잠
sleep-time = 당신은 { $hours ->
        [0] {""}
       *[other] {" "}{ $hours }시간
    } { $minutes ->
       *[other] { $minutes }분
    } 동안 잠들었다.
sleep-depth = 깊이 { $depth }까지 가라앉았다.
sleep-awakenings = { $count ->
        [0] 가는 길에 한 번도 눈을 뜨지 않았다.
       *[other] 가는 길에 { $count }번 눈을 떴다.
    }
credits-title = 영원한 잠
credits-text = Rust와 Bevy 엔진으로 만들었습니다. 글꼴은 LXGW WenKai TC와 GB, Klee One이며 SIL Open Font License를 따릅니다. 그림과 종소리와 노래는 게임이 스스로 만듭니다.
credits-libraries = 안에 든 라이브러리와 그 라이선스는 게임과 함께 오는 THIRD-PARTY.html에 적혀 있습니다.
credits-thanks = 마지막 마디까지 함께해 주셔서 고맙습니다.

memory-found = 기억이 돌아온다
memory-0-title = 의자
memory-0-text = 침대 곁의 의자. 누군가 너무 오래 앉아 있어서 방석이 그 사람의 모양을 닮았다. 등받이에 걸린 저 외투를 당신은 안다.
memory-1-title = 비
memory-1-text = 앞유리에 떨어지는 비. 당신은 무언가에 웃고 있었다. 그게 무엇이었는지, 그 무엇보다도 기억해 내고 싶다.
memory-2-title = 노래
memory-2-text = 어떤 목소리가 같은 네 마디를 흥얼거리고, 언제나 끝나기 전에 멈춘다. 당신은 내내 그 박자에 맞추어 싸워 왔다.
memory-3-title = 하얀 빛
memory-3-text = 달이 아니다. 천장의 전등, 그리고 그 아래로 몸을 숙인 사람들. "우리 곁에 있어요." 그들은 말했고, 당신은 대신 아래로 내려갔다.
memory-4-title = 네 얼굴
memory-4-text = 운전대를 잡은 용기. 초를 센 이성. 옆자리로 손을 뻗은 자비. 농담을 한 변덕. 모두 당신이었다.
memory-5-title = 옆자리
memory-5-text = 그들이 문을 열었을 때 그 자리는 비어 있었다. 그녀는 이미 빠져나와 있었다. 도움을 부른 것도 그녀였다. 그녀는 괜찮다. 그녀는 괜찮다.
memory-6-title = 달력
memory-6-text = 누군가 당신이 알 수 있도록 소리 내어 날짜를 지워 간다. 그 숫자가 들리고, 어둠이 아주 고요해진다.
memory-7-title = 편지
memory-7-text = 그녀가 읽어 준다. 날씨, 소문, 이웃집의 고약한 고양이. 밤마다 그녀는 같은 말로 끝맺는다. "서두르지 마. 하지만 나 여기 있어."
memory-8-title = 문
memory-8-text = 잠의 밑바닥에 괴물은 없다. 문 하나뿐이고, 그 문에 기대어 선 것은 당신이다. 당신은 그녀가 용서하지 않을까 봐 두려웠다.
memory-9-title = 마지막 마디
memory-9-text = 다시 그 노래. 이번에는 멈추지 않는다. 당신이 끝을 흥얼거리자, 저 위 어딘가에서 의자가 쓰러진다. 이제 원할 때 언제든 깨어날 수 있다. 꿈은 불을 켜 둘 것이다.

# What the four say to each other, and sometimes what another answers.
talk-0 = 누군가 저 의자에 아주 오래 앉아 있었어요.
talk-0-answer = 방석이 휠 만큼요. 세지 않으려고 애쓰는 중이에요.
talk-1 = 우리는 웃고 있었어요. 내가 한 말 때문이었으면 좋겠네요.
talk-1-answer = 보통은 그렇죠.
talk-2 = 그래서 내가 늘 넷째 마디에 치는 거였군요.
talk-2-answer = 그래서 당신이 아무것도 끝맺지 못하는 거고요.
talk-3 = 처음부터 달이 아니었어요. 움직이지 않잖아요. 알아챘어야 했는데.
talk-3-answer = 알아챘잖아요. 우리한테 말하지 않았을 뿐.
talk-4 = 운전대를 잡은 건 나예요.
talk-4-answer = 우리 모두였어요.
talk-5 = 그녀는 괜찮아요. 한 번만 더 말할게요. 그녀는 괜찮아요.
talk-5-answer = 몇 번이고 말해요.
talk-6 = 그 숫자를 들었어요. 다시 세어 봤어요. 맞아요.
talk-6-answer = 그럼 필요 이상으로 날을 늘리지 말아요.
talk-7 = 그 고양이를 만나 보고 싶어요.
talk-7-answer = 듣기로는 고약하다던데요.
talk-8 = 이제껏 그 문에 기대 있었어요. 지키고 있는 줄 알았죠.
talk-8-answer = 지쳤던 거예요. 이제 물러나도 돼요.
talk-9 = 그렇게 끝나는군요. 마음에 들어요.
talk-9-answer = 준비되면 언제든.
talk-10 = 물은 무릎까지밖에 안 와요. 계속 가요.
talk-11 = 여기가 얕은 쪽이면, 수영장의 나머지는 어디죠?
talk-11-answer = 우리 아래에요. 전부.
talk-12 = 여긴 정말 고요하네요. 하마터면 잠들 뻔했어요.
talk-12-answer = 좋은 농담이네요.
talk-13 = 여기 있는 책은 전부 같은 쪽이 펼쳐져 있어요.
talk-13-answer = 좋은 쪽이에요?
talk-14 = 잉크가 번졌어요. 누가 여기서 울었거나, 그냥 바다겠죠.
talk-15 = 조용히 해 주세요. 여긴 도서관이에요.
talk-15-answer = 저쪽이 먼저 시작했어요.
talk-16 = 사과가 째깍거려요. 왜냐고 묻는 건 그만뒀어요.
talk-17 = 사과를 하나 먹었더니 이제 늘 사 분 일찍 와요.
talk-18 = 이걸 다 누가 감는 걸까요?
talk-18-answer = 당신이 묻지 않기를 바랐는데.
talk-19 = 이렇게 많은 종이인데, 한 장도 부쳐지지 않았어요.
talk-20 = 종이에 베였어요. 웃지 마요.
talk-20-answer = 안 웃어요. 배를 접는 중이에요.
talk-21 = 접으면 뜨고, 읽으면 가라앉아요.
talk-22 = 계속 말해요. 안 그러면 이곳이 우리가 여기 있다는 걸 잊을 거예요.
talk-23 = …
talk-23-answer = 당신이 이렇게 오래 말이 없던 적은 없었어요.
talk-24 = 내 심장 소리가 들려요. 박자를 맞추고 있어요.
talk-25 = 일어나요. 방금 건 연습이었어요.
talk-26 = 다들 아직 여기 있어요? 그럼 그리 나쁘지 않았네요.
talk-27 = 이제 전에는 몰랐던 걸 하나 알게 됐어요.
talk-28 = 일부러 그런 거예요.
talk-28-answer = 우리 넷 다요?
talk-29 = 다시 맨 위로 돌아왔지만, 조금 더 맑아졌어요.
talk-30 = 잠깐, 이 부분 알아요. 아래로 가는 거죠?
talk-30-answer = 아래로.
talk-31 = 하마터면 깰 뻔했네요. 괜찮아요. 우리가 같이 기다릴게요.
talk-32 = 또 이 녀석이네요. 저건 아무것도 배우지 못했어요. 우리는 배웠죠.
talk-33 = 우리를 기억하고 있어요. 서 있는 모습을 봐요.
talk-34 = 아, 안녕. 우리가 보고 싶었니?
talk-35 = 내 뒤에 있어요.
talk-35-answer = 당신 뒤에 머문 사람은 한 번도 없었어요.
talk-36 = 계단을 세어 봤어요. 지난번보다 많아요.
talk-37 = 지쳤다면 한동안 우리가 업고 갈게요.
talk-38 = 아무도 보지 않을 때도 꿈은 계속될까요?
talk-38-answer = 계속돼요. 내가 세어 봤어요.
talk-39 = 깨어나면 내가 제일 먼저 미안하다고 말할게요.
talk-39-answer = 같이 말해요.
