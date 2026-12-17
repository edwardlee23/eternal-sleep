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
settings-keys = Tab and Enter reach every button. 1 to 4 deepen a bond, B decides who deepens them, Space releases the Surge, M opens the memories, J the book, O these settings, L the languages, F11 fills the screen.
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
vows-hint = Vows for the next sleep. Each one you keep brings that much more Lucidity at its end.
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
vow-2 = Dread +{ $gain }% · foes strike 25% harder · { $taken ->
        [0] not taken
       *[other] taken
    }{ $depth ->
        [0] {""}
       *[other] {" "}· kept to depth { $depth }
    }
vow-3 = Haste +{ $gain }% · foes act 20% faster · { $taken ->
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
