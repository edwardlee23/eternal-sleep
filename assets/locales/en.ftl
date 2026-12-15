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
settings-keys = Tab and Enter reach every button. 1 to 4 deepen a bond, Space releases the Surge, M opens the memories, O these settings, L changes the language, F11 fills the screen.
setting-language = Language · { $value }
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

intro-title = You are asleep
intro-text = You do not remember lying down. Four figures wait in the dark, and each of them has your face. "Down," says the bravest one. "What we lost is further down."
intro-hint = They fight and sink on their own, even while you are away. Spend Reverie to deepen your bond with them, and press Surge when it is full.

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

awaken-title = Open your eyes?
awaken-text = For a moment you will see the room. Then sleep takes you back to the surface: depth, levels, bonds, Reverie and the bag are gone. Your memories and what you wear stay, and you gain { $amount } Lucidity.
awaken-hint = Each point of Lucidity makes the party 10% stronger, and so is all they earn.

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
