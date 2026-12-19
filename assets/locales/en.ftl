# Eternal Sleep: English (the reference; every other language has the same ids)

game-title = Eternal Sleep
language-name = English

hero-0 = Valor
hero-1 = Reason
hero-2 = Mercy
hero-3 = Whimsy

stratum-0 = The Shallows
stratum-1 = The Drowned Library
stratum-2 = The Clockwork Orchard
stratum-3 = The Paper Sea
stratum-4 = The Quiet

foe-none = …
foe-0 = Shellback · small blows glance off
foe-1 = Flutter · quick and frail
foe-2 = Cogwheel · turns ever faster
foe-3 = Mender · heals the wounded
foe-4 = Gaze · slows whoever it strikes
nightmare-0 = The Undertow
nightmare-1 = The Librarian
nightmare-2 = The Pendulum
nightmare-3 = The Paper Tide
nightmare-4 = The Quiet One
nightmare-0-art = { $name } · sends a wave over all
nightmare-1-art = { $name } · makes all begin their turn again
nightmare-2-art = { $name } · one great blow, at the healthiest
nightmare-3-art = { $name } · cuts all and patches itself
nightmare-4-art = { $name } · strikes all and swallows Surge
nightmare-gathers = { $name } gathers itself · a Surge breaks it
nightmare-gathers-silent = { $name } gathers itself
nightmare-burdened = { $line } · { $first }
nightmare-burdened-twice = { $line } · { $first } · { $second }
burden-0 = Armoured
burden-1 = Restless
burden-2 = Hungry
burden-3 = Heavy
burden-4 = Vengeful

depth = Depth { $depth }
depth-boss = Depth { $depth } · Nightmare
reverie = Reverie { $amount }
lucidity = Lucidity { $amount }
level = Lv { $level }
hit-points = { $hp } / { $max }
bond = Bond · { $cost }
bond-rank = Bond { $rank }
surge = Surge
surge-charging = Surge { $percent }%
awaken = Awaken +{ $amount }
awaken-locked = Awaken after depth { $depth }
memories = Memories { $found }/{ $total }
continue = Continue
cancel = Not yet
page-count = { $at } / { $total }

settings = Settings
settings-keys = Tab and Enter reach every button. 1 to 4 deepen a bond, B decides who deepens them, Space releases the Surge, T turns to whoever waits, M opens the memories, J the book, O these settings, L the languages, R tells how things stand, F11 fills the screen.
settings-gamepad = Gamepad: the left stick or the cross goes from button to button. Of the four buttons on the right, the lower one presses, the right one goes back, the left one releases the Surge and the upper one opens the book. The right stick moves a long page, Start opens these settings, and Select turns to whoever waits.
setting-bonds = Bonds · { $value }
bonds-themselves = deepen by themselves
bonds-by-hand = only by hand
setting-awakening = Awakening · { $value }
awakening-first = by hand, the first time
awakening-by-hand = only by hand
awakening-itself = when stuck for { $hours } h
setting-language = Language · { $value }
setting-language-system = Language · { $value }, as the system
languages-title = Language
language-system = As the system · { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· AI translation
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· in use
    }
language-one = { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· AI translation
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· in use
    }
setting-music = Music · { $percent ->
        [0] off
       *[other] { $percent }%
    }
setting-effects = Effects · { $percent ->
        [0] off
       *[other] { $percent }%
    }
setting-text-size = Text size · { $percent }%
setting-motion = Motion · { $value }
motion-full = full
motion-calm = calm
setting-talk = Talk · { $value }
talk-on = when they like
talk-off = never
setting-news = News · { $value }
news-on = spoken
news-off = silent
news-depth = Depth { $depth }.
news-nightmare = A Nightmare: { $name }.
news-nightmare-beaten = The Nightmare is beaten.
news-fell = The four fell.
news-memory = A memory came back: { $title }.
news-keepsake = A keepsake was found.
news-awoke = The dreamer awoke: Lucidity +{ $amount }.
news-hero = { $name }: { $health }.
health-well = well
health-hurt = hurt
health-badly = badly hurt
health-fallen = fallen
setting-screen = Screen · { $value }
screen-window = window
screen-full = full
save-copy = Copy save
save-paste = Paste save
copy-title = To take along
copy-done = The save is on the clipboard, as one long line of text. Keep it in a note, or send it to yourself. To go on in another browser or on another computer, copy the text there and choose Paste save in the settings.
copy-failed = The clipboard could not be used, so nothing was copied.
paste-title = Go on with the other dream?
paste-pasted = The pasted one: depth { $depth }, memories { $memories }, awakenings { $awakenings }.
paste-ours = This one: depth { $depth }, memories { $memories }, awakenings { $awakenings }.
paste-hint = The pasted dream takes the place of this one. This one is kept beside the save, under another name.
paste-replace = Go on with it
paste-refused = This dream stays
paste-nothing = There is no save on the clipboard, or the game was not allowed to look. Copy one first, and say yes if the browser asks.
paste-damaged = The text is damaged, or only part of a save. Copy it again, all of it.
paste-newer = The save comes from a newer version of the game. Update this one first.
version = Version { $number }

intro-title = You are asleep
intro-text = You do not remember lying down. Four figures wait in the dark, and each of them has your face. "Down," says the bravest one. "What we lost is further down."
intro-hint = They fight, sink and deepen their bonds with Reverie on their own, even while you are away. Deepen one yourself whenever you like, and press Surge when it is full.

notice-title = About your save
notice-not-saving = The game cannot write its save right now, so your progress may be lost when you close it.
notice-set-aside = Your save could not be read. It is still in the save folder under another name, and a new game has begun.
notice-set-aside-browser = Your save could not be read. This browser still keeps it under another name, and a new game has begun.
notice-already-open = The game is already open in another window. Nothing you do in this one will be saved.

journal-title = While you were away
journal-time = The dream went on for { $hours ->
        [0] {""}
        [one] { $hours } hour{" "}
       *[other] { $hours } hours{" "}
    }{ $minutes ->
        [one] { $minutes } minute.
       *[other] { $minutes } minutes.
    }
journal-awakenings = { $count ->
        [one] The dreamer awoke once and fell asleep again. Lucidity +{ $lucidity }
       *[other] The dreamer awoke { $count } times and fell asleep again. Lucidity +{ $lucidity }
    }
journal-depth = From depth { $from } to depth { $to }.
journal-victories = { $count ->
        [one] { $count } shadow band laid to rest.
       *[other] { $count } shadow bands laid to rest.
    }
journal-falls = { $count ->
        [0] The party never fell.
        [one] The party fell once, and got up again.
       *[other] The party fell { $count } times, and got up again.
    }
journal-gains = Reverie +{ $reverie } · Levels +{ $levels }
journal-bonds = { $count ->
        [one] One bond grew deeper.
       *[other] Bonds grew deeper { $count } times.
    }
journal-keepsakes = { $count ->
        [one] A keepsake was found.
       *[other] { $count } keepsakes were found.
    }

keepsakes-title = Keepsakes · { $hero }
keepsakes-hint = Each of you can wear one. Nightmares always leave one behind. On awakening only what is worn stays.
keepsakes-worn = Worn
keepsakes-bag = In the bag · { $count }/{ $most }
keepsake-none = +
keepsake-let-go = Let go · { $amount }
keepsake-0 = { $rarity } watch · acts { $percent }% faster
keepsake-1 = { $rarity } music box · arts +{ $percent }%
keepsake-2 = { $rarity } letter · heals { $percent }% a turn
keepsake-3 = { $rarity } lantern · Surge +{ $percent }%
keepsake-4 = { $rarity } coin · Reverie +{ $percent }%
rarity-0 = Faded
rarity-1 = Clear
rarity-2 = Vivid

book = Book
book-foes = Foes
book-rested = laid to rest { $count }
book-nightmare = laid to rest { $count } · broken { $broken }
burdens-title = Burdens
burdens-hint = From depth 110 on every Nightmare carries one, and from 160 two.
burden-0-does = { $name } · takes a third less, except from a Surge
burden-1-does = { $name } · gathers itself for its art more often
burden-2-does = { $name } · heals by what it strikes
burden-3-does = { $name } · whoever it strikes loses time
burden-4-does = { $name } · strikes harder, the less health it has
book-finds = Keepsakes
book-found = { $rarity } · { $count }
find-0 = Watch
find-1 = Music box
find-2 = Letter
find-3 = Lantern
find-4 = Coin
book-goals = Goals
goal-progress = { $done } / { $goal }
goal-reached = reached
awoke = The dreamer awoke, and sleeps again · Lucidity +{ $lucidity }
goal-told = Goal reached · { $goal }
goals-told = { $count } goals reached · they are in the book
goal-0 = Clear depth { $goal }
goal-1 = Clear depth { $goal }
goal-2 = Clear depth { $goal }
goal-3 = Awaken { $goal } times
goal-4 = Awaken { $goal } times
goal-5 = Find all { $goal } memories
goal-6 = Wake up for good
goal-7 = Break the art of each Nightmare with a Surge
goal-8 = Lay a hundred foes of each kind to rest
goal-9 = Lay { $goal } Nightmares to rest
goal-10 = Find every keepsake: faded, clear and vivid
goal-11 = Learn every lesson to the end
goal-12 = Clear depth { $goal }
goal-13 = Clear depth { $goal }
goal-14 = Clear depth { $goal }
goal-15 = Awaken { $goal } times
goal-16 = Lay { $goal } Nightmares to rest
goal-17 = Lay a Nightmare with each of the { $goal } burdens to rest

meeting-waits = { $name } waits · { $secs } s
meeting-answer = { $answer } · { $gift }
meeting-told = { $name } · { $gift }
meeting-went-by = { $name } went by · { $gift }
gift-reverie = Reverie +{ $amount }
gift-surge = the Surge is full
gift-health = everyone recovers
gift-keepsake = a keepsake
gift-dare = a harder fight for Reverie +{ $amount }
book-meetings = Meetings
book-met = { $first } { $firsts } · { $second } { $seconds } · went by { $none }
meeting-0 = The child without a shadow
meeting-0-text = A child looks for its shadow. It ran ahead, the child says, and would not wait.
meeting-0-0 = Look with it
meeting-0-1 = Lend it yours
meeting-1 = The night train
meeting-1-text = A train stands here without rails. Its doors are open, and a light is on inside.
meeting-1-0 = Rest in a seat
meeting-1-1 = Take what was left behind
meeting-2 = The ticket booth
meeting-2-text = A ticket booth stands under water. The clerk waves you closer.
meeting-2-0 = One way, please
meeting-2-1 = Ask for lost property
meeting-3 = The fisher
meeting-3-text = Someone fishes from below. The line goes up to the surface.
meeting-3-0 = Pull along
meeting-3-1 = Buy the catch
meeting-4 = The overdue book
meeting-4-text = A book lies open at a page about you. It is long overdue.
meeting-4-0 = Read on
meeting-4-1 = Bring it back
meeting-5 = The reading lamp
meeting-5-text = One lamp still burns. Somebody must have meant to come back.
meeting-5-0 = Sit down in its light
meeting-5-1 = Take the light along
meeting-6 = The clock that stopped
meeting-6-text = It asks to be wound. It does not say what for.
meeting-6-0 = Wind it
meeting-6-1 = Let it rest
meeting-7 = The gardener
meeting-7-text = The gardener picks brass pears. One of them ticks.
meeting-7-0 = Taste that one
meeting-7-1 = Carry the basket
meeting-8 = The folded boat
meeting-8-text = A paper boat with room for four. The ink on it is not dry yet.
meeting-8-0 = Climb in
meeting-8-1 = Unfold it
meeting-9 = The letter writer
meeting-9-text = Someone writes the letters that nobody sends.
meeting-9-0 = Dictate one
meeting-9-1 = Tear one up
meeting-10 = The sleeper
meeting-10-text = Somebody sleeps here who looks like you.
meeting-10-0 = Keep watch
meeting-10-1 = Whisper a name
meeting-11 = The empty chair
meeting-11-text = A chair stands beside an empty bed. It is still warm.
meeting-11-0 = Sit down
meeting-11-1 = Look under it

lessons-title = Lessons
lessons-hint = What is learned stays through every awakening. Lucidity spent here goes on making the party stronger.
lessons-left = Lucidity to spend · { $left } of { $all }
lesson-0 = { $hero } { $rank }/{ $ranks } · takes { $effect }% less damage · { $price ->
        [0] learned
       *[other] { $price } Lucidity
    }
lesson-1 = { $hero } { $rank }/{ $ranks } · art +{ $effect }% for each foe it strikes · { $price ->
        [0] learned
       *[other] { $price } Lucidity
    }
lesson-2 = { $hero } { $rank }/{ $ranks } · art raises the fallen with { $effect }% health · { $price ->
        [0] learned
       *[other] { $price } Lucidity
    }
lesson-3 = { $hero } { $rank }/{ $ranks } · +{ $effect }% chance to strike true · { $price ->
        [0] learned
       *[other] { $price } Lucidity
    }
lesson-4 = Everyone { $rank }/{ $ranks } · a new sleep begins { $effect } depths deeper · { $price ->
        [0] learned
       *[other] { $price } Lucidity
    }

arts-hint = Each of them can learn a second art, for another kind of fight. Press it again to go back to the first.
art-0 = { $hero } · Stand: a lighter blow, and health comes back · { $state }
art-1 = { $hero } · Lance: everything on the strongest foe · { $state }
art-2 = { $hero } · Ember: burns every foe and heals the most wounded · { $state }
art-3 = { $hero } · Prank: a scratch for every foe, and a crowd loses time · { $state }
art-price = { $price } Lucidity
art-used = in use
art-rests = resting

awaken-title = Open your eyes?
awaken-text = For a moment you will see the room. Then sleep takes you back to the surface: depth, levels, bonds, Reverie and the bag are gone. Your memories and what you wear stay, and you gain { $amount } Lucidity.
awaken-hint = Each point of Lucidity makes the party 10% stronger, and so is all they earn.
awaken-lesson = It will be enough to learn something: press Lucidity, at the top, when you are asleep again.

vows-held = Vowed ·{ $silence ->
        [0] {""}
       *[other] {" "}Silence
    }{ $solitude ->
        [0] {""}
       *[other] {" "}Solitude
    }{ $dread ->
        [0] {""}
       *[other] {" "}Dread
    }{ $haste ->
        [0] {""}
       *[other] {" "}Haste
    }
vows-hint = Vows for the next sleep. Each one you keep brings that much more Lucidity at its end. Under each, foes also lose their patience sooner.
vow-0 = Silence +{ $gain }% · the Surge does not fill · { $taken ->
        [0] not taken
       *[other] taken
    }{ $depth ->
        [0] {""}
       *[other] {" "}· kept to depth { $depth }
    }
vow-1 = Solitude +{ $gain }% · what you wear does nothing · { $taken ->
        [0] not taken
       *[other] taken
    }{ $depth ->
        [0] {""}
       *[other] {" "}· kept to depth { $depth }
    }
vow-2 = Dread +{ $gain }% · foes strike 60% harder · { $taken ->
        [0] not taken
       *[other] taken
    }{ $depth ->
        [0] {""}
       *[other] {" "}· kept to depth { $depth }
    }
vow-3 = Haste +{ $gain }% · foes act 40% faster · { $taken ->
        [0] not taken
       *[other] taken
    }{ $depth ->
        [0] {""}
       *[other] {" "}· kept to depth { $depth }
    }
surge-silent = Silence

wake = Wake up
wake-again = The ending
wake-title = Wake up for good?
wake-text = The door was never locked. Behind it is a room, and someone who has waited there for a long time.
wake-hint = Nothing in the dream is lost. It goes on where you leave it, and the ending can be read again.
ending-0-title = The Room
ending-0-text = The moon is a lamp, and the lamp is only a lamp. There is a crack in the ceiling, shaped like a river. You have never seen anything so beautiful. Your hand is as heavy as a house. You move one finger.
ending-1-title = The Last Page
ending-1-text = She stands beside a fallen chair with a letter in her hand, halfway through the neighbour's terrible cat. "You finished it," she says. "You never finish it." You want to say that you are sorry. What comes out is the song.
ending-2-title = The Joke
ending-2-text = Later there is time for all of it: the rain, the road, the empty seat. There was never anything to forgive, she says, and then she forgives you anyway. She still remembers the joke. It was not a good one. You both laugh until a nurse comes to see what is wrong.
ending-3-title = The Light
ending-3-text = At night you sleep the way everyone does. Now and then four figures wait there, and each of them has your face. They have kept the light on. "Further down?" asks the bravest one. This time you know the way back.
sleep-title = This Sleep
sleep-time = You slept for { $hours ->
        [0] {""}
        [one] { $hours } hour{" "}
       *[other] { $hours } hours{" "}
    }{ $minutes ->
        [one] { $minutes } minute.
       *[other] { $minutes } minutes.
    }
sleep-depth = You sank as deep as { $depth }.
sleep-awakenings = { $count ->
        [0] You never opened your eyes on the way.
        [one] You opened your eyes once on the way.
       *[other] You opened your eyes { $count } times on the way.
    }
credits-title = Eternal Sleep
credits-text = Made in Rust with the Bevy engine. The letters are LXGW WenKai TC and GB and Klee One, under the SIL Open Font License. The pictures, the bells and the song are made by the game itself.
credits-libraries = The libraries inside and their licences are listed in THIRD-PARTY.html, which comes with the game.
credits-thanks = Thank you for staying until the last bar.

memory-found = A memory returns
memory-0-title = The Chair
memory-0-text = A chair beside a bed. Someone has sat in it so long that the cushion has taken their shape. You know that coat on the back of it.
memory-1-title = Rain
memory-1-text = Rain on a windscreen. You were laughing about something. You wish you could remember what it was, more than you wish for anything else.
memory-2-title = The Song
memory-2-text = A voice hums the same four bars, always stopping before the end. You have been fighting to that rhythm all this time.
memory-3-title = White Light
memory-3-text = Not a moon. A lamp on the ceiling, with people leaning into it. "Stay with us," they said, and you went down instead.
memory-4-title = Four Faces
memory-4-text = Valor, who held the wheel. Reason, who counted the seconds. Mercy, who reached for the other seat. Whimsy, who told the joke. All of them were you.
memory-5-title = The Other Seat
memory-5-text = It was empty when they opened the door. She had already climbed out. She was the one who called for help. She is all right. She is all right.
memory-6-title = Calendar
memory-6-text = Someone crosses off the days out loud, so that you will know. You hear the number, and the dark grows very still.
memory-7-title = Letters
memory-7-text = She reads to you: weather, gossip, the neighbour's terrible cat. Each night she ends with the same words. "No hurry. But I'm here."
memory-8-title = The Door
memory-8-text = At the bottom of the sleep there is no monster, only a door, and you are the one leaning on it. You were afraid she would not forgive you.
memory-9-title = The Last Bar
memory-9-text = The song again. This time it does not stop. You hum the ending, and somewhere above you a chair falls over. You can wake now, whenever you like. The dream will keep the light on.

# What the four say to each other, and sometimes what another answers.
talk-0 = Someone sat in that chair for a very long time.
talk-0-answer = Long enough to bend the cushion. I am trying not to count.
talk-1 = We were laughing. I hope it was something I said.
talk-1-answer = It usually is.
talk-2 = So that is why I always strike on the fourth bar.
talk-2-answer = And why you never finish anything.
talk-3 = It was never a moon. It does not move. I should have noticed.
talk-3-answer = You did notice. You did not tell us.
talk-4 = I held the wheel.
talk-4-answer = We all did.
talk-5 = She is all right. Let me say it once more. She is all right.
talk-5-answer = Say it as often as you like.
talk-6 = I heard the number. I counted again. It is right.
talk-6-answer = Then let us not add more days than we must.
talk-7 = I want to meet that cat.
talk-7-answer = By all accounts it is terrible.
talk-8 = I leaned on that door all this time. I thought I was guarding it.
talk-8-answer = You were tired. You can step back now.
talk-9 = So that is how it ends. I like it.
talk-9-answer = Whenever you are ready.
talk-10 = The water only comes up to the knees. Keep going.
talk-11 = If this is the shallow end, where is the rest of the pool?
talk-11-answer = Below us. All of it.
talk-12 = It is so still here. One could almost fall asleep.
talk-12-answer = Good one.
talk-13 = Every book here is open at the same page.
talk-13-answer = Is it a good page?
talk-14 = The ink has run. Someone wept here, or it is only the sea.
talk-15 = Quiet, please. This is a library.
talk-15-answer = They started it.
talk-16 = The apples tick. I have stopped asking why.
talk-17 = I ate one of the apples. Now I am always four minutes early.
talk-18 = Who winds all of this up?
talk-18-answer = I was hoping that you would not ask.
talk-19 = So many pages, and nobody ever sent one.
talk-20 = A paper cut. Do not laugh.
talk-20-answer = I am not laughing. I am folding a boat.
talk-21 = If we fold it, it floats. If we read it, we sink.
talk-22 = Keep talking, or this place will forget that we are here.
talk-23 = …
talk-23-answer = You have never been silent for so long.
talk-24 = I can hear my own heart. It keeps time.
talk-25 = Up. That was only practice.
talk-26 = Is everyone still here? Then it was not so bad.
talk-27 = Now we know something that we did not know before.
talk-28 = I meant to do that.
talk-28-answer = All four of us?
talk-29 = We are back at the top, and yet a little clearer.
talk-30 = Wait, I know this part. We go down, right?
talk-30-answer = Down.
talk-31 = You almost woke. That is all right. We will wait with you.
talk-32 = This one again. It has learned nothing. We have.
talk-33 = It remembers us. Look how it stands.
talk-34 = Oh, hello. Did you miss us?
talk-35 = Stay behind me.
talk-35-answer = Nobody has ever stayed behind you.
talk-36 = I have counted the steps. There are more of them than last time.
talk-37 = If you are tired, we can carry you for a while.
talk-38 = Do you think the dream goes on when nobody looks?
talk-38-answer = It does. I have counted.
talk-39 = When we wake, I will be the first to say sorry.
talk-39-answer = We will say it together.
