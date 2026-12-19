# Eternal Sleep: German (the same ids and variables as en.ftl)

game-title = Ewiger Schlaf
language-name = Deutsch

hero-0 = Mut
hero-1 = Vernunft
hero-2 = Milde
hero-3 = Laune

stratum-0 = Die Untiefen
stratum-1 = Die Versunkene Bibliothek
stratum-2 = Der Uhrwerkgarten
stratum-3 = Das Papiermeer
stratum-4 = Die Stille

foe-none = …
foe-0 = Panzerrücken · leichte Schläge prallen ab
foe-1 = Flatter · schnell und zerbrechlich
foe-2 = Zahnrad · dreht sich immer schneller
foe-3 = Flickerin · heilt die Verwundeten
foe-4 = Blick · bremst, wen er trifft
nightmare-0 = Der Sog
nightmare-1 = Die Bibliothekarin
nightmare-2 = Das Pendel
nightmare-3 = Die Papierflut
nightmare-4 = Die Stille Gestalt
nightmare-0-art = { $name } · schickt eine Welle über alle
nightmare-1-art = { $name } · lässt alle ihren Zug von vorn beginnen
nightmare-2-art = { $name } · ein gewaltiger Schlag gegen den Gesündesten
nightmare-3-art = { $name } · schneidet alle und flickt sich selbst
nightmare-4-art = { $name } · trifft alle und verschluckt die Woge
nightmare-gathers = { $name } sammelt sich · eine Woge bricht es
nightmare-gathers-silent = { $name } sammelt sich
nightmare-burdened = { $line } · { $first }
nightmare-burdened-twice = { $line } · { $first } · { $second }
burden-0 = Gepanzert
burden-1 = Ruhelos
burden-2 = Hungrig
burden-3 = Schwer
burden-4 = Rachsüchtig

depth = Tiefe { $depth }
depth-boss = Tiefe { $depth } · Albtraum
reverie = Träumerei { $amount }
lucidity = Klarheit { $amount }
level = St. { $level }
hit-points = { $hp } / { $max }
bond = Band · { $cost }
bond-rank = Band { $rank }
surge = Woge
surge-charging = Woge { $percent }%
awaken = Erwachen +{ $amount }
awaken-locked = Erwachen ab Tiefe { $depth }
memories = Erinnerungen { $found }/{ $total }
continue = Weiter
cancel = Noch nicht
page-count = { $at } / { $total }

settings = Einstellungen
settings-keys = Tab und Enter erreichen jede Schaltfläche. 1 bis 4 vertiefen ein Band, B legt fest, wer sie vertieft, Space entfesselt die Woge, T wendet sich dem zu, der wartet, M öffnet die Erinnerungen, J das Buch, O diese Einstellungen, L die Sprachen, R sagt, wie es steht, F11 füllt den Bildschirm.
settings-gamepad = Gamepad: Der linke Stick oder das Steuerkreuz geht von Schaltfläche zu Schaltfläche. Von den vier Tasten rechts drückt die untere, die rechte geht zurück, die linke entfesselt die Woge und die obere öffnet das Buch. Der rechte Stick bewegt eine lange Seite, Start öffnet diese Einstellungen, und Select wendet sich dem zu, der wartet.
setting-bonds = Bande · { $value }
bonds-themselves = vertiefen sich selbst
bonds-by-hand = nur von Hand
setting-awakening = Erwachen · { $value }
awakening-first = beim ersten Mal von Hand
awakening-by-hand = nur von Hand
awakening-itself = wenn { $hours } h festgefahren
setting-language = Sprache · { $value }
setting-language-system = Sprache · { $value }, wie das System
languages-title = Sprache
language-system = Wie das System · { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· KI-Übersetzung
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· in Gebrauch
    }
language-one = { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· KI-Übersetzung
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· in Gebrauch
    }
setting-music = Musik · { $percent ->
        [0] aus
       *[other] { $percent }%
    }
setting-effects = Effekte · { $percent ->
        [0] aus
       *[other] { $percent }%
    }
setting-text-size = Textgröße · { $percent }%
setting-motion = Bewegung · { $value }
motion-full = voll
motion-calm = ruhig
setting-talk = Gespräche · { $value }
talk-on = wann sie wollen
talk-off = nie
setting-news = Ansagen · { $value }
news-on = gesprochen
news-off = still
news-depth = Tiefe { $depth }.
news-nightmare = Ein Albtraum: { $name }.
news-nightmare-beaten = Der Albtraum ist besiegt.
news-fell = Die vier sind gefallen.
news-memory = Eine Erinnerung kehrt zurück: { $title }.
news-keepsake = Ein Andenken wurde gefunden.
news-awoke = Der Träumer erwachte: Klarheit +{ $amount }.
news-hero = { $name }: { $health }.
health-well = wohlauf
health-hurt = verletzt
health-badly = schwer verletzt
health-fallen = gefallen
setting-screen = Bildschirm · { $value }
screen-window = Fenster
screen-full = voll
save-copy = Stand kopieren
save-paste = Stand einfügen
copy-title = Zum Mitnehmen
copy-done = Der Spielstand liegt in der Zwischenablage, als eine lange Zeile Text. Bewahre ihn in einer Notiz auf oder schick ihn dir selbst. Um in einem anderen Browser oder auf einem anderen Computer weiterzuspielen, kopiere den Text dort und wähle in den Einstellungen Stand einfügen.
copy-failed = Die Zwischenablage ließ sich nicht verwenden, also wurde nichts kopiert.
paste-title = Mit dem anderen Traum weitermachen?
paste-pasted = Der eingefügte: Tiefe { $depth }, Erinnerungen { $memories }, Erwachen { $awakenings }.
paste-ours = Dieser hier: Tiefe { $depth }, Erinnerungen { $memories }, Erwachen { $awakenings }.
paste-hint = Der eingefügte Traum tritt an die Stelle von diesem. Dieser hier bleibt unter einem anderen Namen neben dem Spielstand erhalten.
paste-replace = Mit ihm weiter
paste-refused = Dieser bleibt
paste-nothing = In der Zwischenablage ist kein Spielstand, oder das Spiel durfte nicht nachsehen. Kopiere zuerst einen und sag Ja, falls der Browser fragt.
paste-damaged = Der Text ist beschädigt oder nur ein Teil eines Spielstands. Kopiere ihn noch einmal, ganz.
paste-newer = Der Spielstand stammt aus einer neueren Version des Spiels. Aktualisiere zuerst dieses hier.
version = Version { $number }

intro-title = Du schläfst
intro-text = Du weißt nicht mehr, wann du dich hingelegt hast. Vier Gestalten warten im Dunkeln, und jede von ihnen trägt dein Gesicht. „Hinab“, sagt die Tapferste. „Was wir verloren haben, liegt weiter unten.“
intro-hint = Sie kämpfen, sinken und vertiefen ihre Bande mit Träumerei von selbst, auch wenn du fort bist. Vertiefe selbst eines, wann immer du willst, und drück Woge, wenn sie voll ist.

notice-title = Über deinen Spielstand
notice-not-saving = Das Spiel kann seinen Spielstand gerade nicht schreiben, dein Fortschritt geht beim Schließen also vielleicht verloren.
notice-set-aside = Dein Spielstand ließ sich nicht lesen. Er liegt noch unter einem anderen Namen im Speicherordner, und ein neues Spiel hat begonnen.
notice-set-aside-browser = Dein Spielstand ließ sich nicht lesen. Dieser Browser bewahrt ihn noch unter einem anderen Namen auf, und ein neues Spiel hat begonnen.
notice-already-open = Das Spiel ist schon in einem anderen Fenster geöffnet. Nichts, was du in diesem tust, wird gespeichert.

journal-title = Während du fort warst
journal-time = Der Traum ging weiter, { $hours ->
        [0] {""}
        [one] { $hours } Stunde und{" "}
       *[other] { $hours } Stunden und{" "}
    }{ $minutes ->
        [one] { $minutes } Minute lang.
       *[other] { $minutes } Minuten lang.
    }
journal-awakenings = { $count ->
        [one] Der Träumer erwachte einmal und schlief wieder ein. Klarheit +{ $lucidity }
       *[other] Der Träumer erwachte { $count }-mal und schlief wieder ein. Klarheit +{ $lucidity }
    }
journal-depth = Von Tiefe { $from } bis Tiefe { $to }.
journal-victories = { $count ->
        [one] { $count } Schattenschar zur Ruhe gebettet.
       *[other] { $count } Schattenscharen zur Ruhe gebettet.
    }
journal-falls = { $count ->
        [0] Die Gruppe fiel kein einziges Mal.
        [one] Die Gruppe fiel einmal und stand wieder auf.
       *[other] Die Gruppe fiel { $count }-mal und stand wieder auf.
    }
journal-gains = Träumerei +{ $reverie } · Stufen +{ $levels }
journal-bonds = { $count ->
        [one] Ein Band wurde tiefer.
       *[other] Bande wurden { $count }-mal tiefer.
    }
journal-keepsakes = { $count ->
        [one] Ein Andenken wurde gefunden.
       *[other] { $count } Andenken wurden gefunden.
    }

keepsakes-title = Andenken · { $hero }
keepsakes-hint = Jeder von euch kann eines tragen. Albträume lassen immer eines zurück. Beim Erwachen bleibt nur, was getragen wird.
keepsakes-worn = Getragen
keepsakes-bag = In der Tasche · { $count }/{ $most }
keepsake-none = +
keepsake-let-go = Loslassen · { $amount }
keepsake-0 = { $rarity } Uhr · handelt { $percent }% schneller
keepsake-1 = { $rarity } Spieldose · Künste +{ $percent }%
keepsake-2 = { $rarity } Brief · heilt { $percent }% pro Zug
keepsake-3 = { $rarity } Laterne · Woge +{ $percent }%
keepsake-4 = { $rarity } Münze · Träumerei +{ $percent }%
rarity-0 = Verblasst
rarity-1 = Klar
rarity-2 = Lebhaft

book = Buch
book-foes = Feinde
book-rested = zur Ruhe gebettet { $count }
book-nightmare = zur Ruhe gebettet { $count } · gebrochen { $broken }
burdens-title = Lasten
burdens-hint = Ab Tiefe 110 trägt jeder Albtraum eine, ab 160 zwei.
burden-0-does = { $name } · nimmt ein Drittel weniger, außer von einer Woge
burden-1-does = { $name } · sammelt sich öfter für seine Kunst
burden-2-does = { $name } · heilt sich um das, was es trifft
burden-3-does = { $name } · wen es trifft, der verliert Zeit
burden-4-does = { $name } · trifft härter, je weniger Leben es hat
book-finds = Andenken
book-found = { $rarity } · { $count }
find-0 = Uhr
find-1 = Spieldose
find-2 = Brief
find-3 = Laterne
find-4 = Münze
book-goals = Ziele
goal-progress = { $done } / { $goal }
goal-reached = erreicht
awoke = Der Träumer erwachte und schläft wieder · Klarheit +{ $lucidity }
goal-told = Ziel erreicht · { $goal }
goals-told = { $count } Ziele erreicht · sie stehen im Buch
goal-0 = Tiefe { $goal } meistern
goal-1 = Tiefe { $goal } meistern
goal-2 = Tiefe { $goal } meistern
goal-3 = { $goal }-mal erwachen
goal-4 = { $goal }-mal erwachen
goal-5 = Alle { $goal } Erinnerungen finden
goal-6 = Für immer aufwachen
goal-7 = Die Kunst jedes Albtraums mit einer Woge brechen
goal-8 = Hundert Feinde jeder Art zur Ruhe betten
goal-9 = { $goal } Albträume zur Ruhe betten
goal-10 = Jedes Andenken finden: verblasst, klar und lebhaft
goal-11 = Jede Lehre bis zum Ende lernen
goal-12 = Tiefe { $goal } meistern
goal-13 = Tiefe { $goal } meistern
goal-14 = Tiefe { $goal } meistern
goal-15 = { $goal }-mal erwachen
goal-16 = { $goal } Albträume zur Ruhe betten
goal-17 = Einen Albtraum mit jeder der { $goal } Lasten zur Ruhe betten

meeting-waits = { $name } wartet · { $secs } s
meeting-answer = { $answer } · { $gift }
meeting-told = { $name } · { $gift }
meeting-went-by = { $name } ging vorbei · { $gift }
gift-reverie = Träumerei +{ $amount }
gift-surge = die Woge ist voll
gift-health = alle erholen sich
gift-keepsake = ein Andenken
gift-dare = ein härterer Kampf für Träumerei +{ $amount }
book-meetings = Begegnungen
book-met = { $first } { $firsts } · { $second } { $seconds } · vorbei { $none }
meeting-0 = Das Kind ohne Schatten
meeting-0-text = Ein Kind sucht seinen Schatten. Er sei vorausgelaufen, sagt das Kind, und habe nicht warten wollen.
meeting-0-0 = Mitsuchen
meeting-0-1 = Deinen leihen
meeting-1 = Der Nachtzug
meeting-1-text = Hier steht ein Zug ohne Schienen. Seine Türen sind offen, und drinnen brennt Licht.
meeting-1-0 = Auf einem Sitz ruhen
meeting-1-1 = Nehmen, was liegen blieb
meeting-2 = Der Fahrkartenschalter
meeting-2-text = Ein Fahrkartenschalter steht unter Wasser. Der Beamte winkt dich näher.
meeting-2-0 = Einfach, bitte
meeting-2-1 = Nach Fundsachen fragen
meeting-3 = Der Angler
meeting-3-text = Jemand angelt von unten. Die Schnur reicht hinauf bis zur Oberfläche.
meeting-3-0 = Mitziehen
meeting-3-1 = Den Fang kaufen
meeting-4 = Das überfällige Buch
meeting-4-text = Ein Buch liegt aufgeschlagen auf einer Seite über dich. Es ist längst überfällig.
meeting-4-0 = Weiterlesen
meeting-4-1 = Es zurückbringen
meeting-5 = Die Leselampe
meeting-5-text = Eine Lampe brennt noch. Jemand wollte wohl zurückkommen.
meeting-5-0 = In ihr Licht setzen
meeting-5-1 = Das Licht mitnehmen
meeting-6 = Die stehen gebliebene Uhr
meeting-6-text = Sie bittet darum, aufgezogen zu werden. Wofür, sagt sie nicht.
meeting-6-0 = Aufziehen
meeting-6-1 = Ruhen lassen
meeting-7 = Der Gärtner
meeting-7-text = Der Gärtner pflückt Messingbirnen. Eine davon tickt.
meeting-7-0 = Die kosten
meeting-7-1 = Den Korb tragen
meeting-8 = Das gefaltete Boot
meeting-8-text = Ein Papierboot mit Platz für vier. Die Tinte darauf ist noch nicht trocken.
meeting-8-0 = Einsteigen
meeting-8-1 = Entfalten
meeting-9 = Der Briefschreiber
meeting-9-text = Jemand schreibt die Briefe, die niemand abschickt.
meeting-9-0 = Einen diktieren
meeting-9-1 = Einen zerreißen
meeting-10 = Der Schläfer
meeting-10-text = Hier schläft jemand, der aussieht wie du.
meeting-10-0 = Wache halten
meeting-10-1 = Einen Namen flüstern
meeting-11 = Der leere Stuhl
meeting-11-text = Ein Stuhl steht neben einem leeren Bett. Er ist noch warm.
meeting-11-0 = Hinsetzen
meeting-11-1 = Darunter schauen

lessons-title = Lehren
lessons-hint = Was gelernt ist, bleibt über jedes Erwachen hinweg. Klarheit, die hier ausgegeben wird, macht die Gruppe weiterhin stärker.
lessons-left = Klarheit übrig · { $left } von { $all }
lesson-0 = { $hero } { $rank }/{ $ranks } · nimmt { $effect }% weniger Schaden · { $price ->
        [0] gelernt
       *[other] { $price } Klarheit
    }
lesson-1 = { $hero } { $rank }/{ $ranks } · Kunst +{ $effect }% für jeden getroffenen Feind · { $price ->
        [0] gelernt
       *[other] { $price } Klarheit
    }
lesson-2 = { $hero } { $rank }/{ $ranks } · Kunst richtet Gefallene mit { $effect }% Leben auf · { $price ->
        [0] gelernt
       *[other] { $price } Klarheit
    }
lesson-3 = { $hero } { $rank }/{ $ranks } · +{ $effect }% Chance, genau zu treffen · { $price ->
        [0] gelernt
       *[other] { $price } Klarheit
    }
lesson-4 = Alle { $rank }/{ $ranks } · ein neuer Schlaf beginnt { $effect } Tiefen tiefer · { $price ->
        [0] gelernt
       *[other] { $price } Klarheit
    }

arts-hint = Jeder von ihnen kann eine zweite Kunst lernen, für eine andere Art von Kampf. Drück sie noch einmal, um zur ersten zurückzukehren.
art-0 = { $hero } · Standhalten: ein leichterer Schlag, und Leben kehrt zurück · { $state }
art-1 = { $hero } · Lanze: alles auf den stärksten Feind · { $state }
art-2 = { $hero } · Glut: verbrennt jeden Feind und heilt den am schwersten Verwundeten · { $state }
art-3 = { $hero } · Streich: ein Kratzer für jeden Feind, und eine Menge verliert Zeit · { $state }
art-price = { $price } Klarheit
art-used = in Gebrauch
art-rests = ruht

awaken-title = Die Augen öffnen?
awaken-text = Für einen Moment wirst du das Zimmer sehen. Dann trägt dich der Schlaf zurück an die Oberfläche: Tiefe, Stufen, Bande, Träumerei und die Tasche sind fort. Deine Erinnerungen und was du trägst bleiben, und du gewinnst { $amount } Klarheit.
awaken-hint = Jeder Punkt Klarheit macht die Gruppe 10% stärker, und ebenso alles, was sie verdient.
awaken-lesson = Es wird reichen, um etwas zu lernen: Drück oben auf Klarheit, wenn du wieder schläfst.

vows-held = Gelobt ·{ $silence ->
        [0] {""}
       *[other] {" "}Schweigen
    }{ $solitude ->
        [0] {""}
       *[other] {" "}Einsamkeit
    }{ $dread ->
        [0] {""}
       *[other] {" "}Grauen
    }{ $haste ->
        [0] {""}
       *[other] {" "}Hast
    }
vows-hint = Gelübde für den nächsten Schlaf. Jedes, das du hältst, bringt an seinem Ende entsprechend mehr Klarheit. Unter jedem verlieren die Feinde auch früher die Geduld.
vow-0 = Schweigen +{ $gain }% · die Woge füllt sich nicht · { $taken ->
        [0] nicht abgelegt
       *[other] abgelegt
    }{ $depth ->
        [0] {""}
       *[other] {" "}· gehalten bis Tiefe { $depth }
    }
vow-1 = Einsamkeit +{ $gain }% · was du trägst, wirkt nicht · { $taken ->
        [0] nicht abgelegt
       *[other] abgelegt
    }{ $depth ->
        [0] {""}
       *[other] {" "}· gehalten bis Tiefe { $depth }
    }
vow-2 = Grauen +{ $gain }% · Feinde treffen 60% härter · { $taken ->
        [0] nicht abgelegt
       *[other] abgelegt
    }{ $depth ->
        [0] {""}
       *[other] {" "}· gehalten bis Tiefe { $depth }
    }
vow-3 = Hast +{ $gain }% · Feinde handeln 40% schneller · { $taken ->
        [0] nicht abgelegt
       *[other] abgelegt
    }{ $depth ->
        [0] {""}
       *[other] {" "}· gehalten bis Tiefe { $depth }
    }
surge-silent = Schweigen

wake = Aufwachen
wake-again = Das Ende
wake-title = Für immer aufwachen?
wake-text = Die Tür war nie verschlossen. Dahinter liegt ein Zimmer, und jemand, der dort lange gewartet hat.
wake-hint = Nichts im Traum geht verloren. Er geht dort weiter, wo du ihn verlässt, und das Ende lässt sich noch einmal lesen.
ending-0-title = Das Zimmer
ending-0-text = Der Mond ist eine Lampe, und die Lampe ist nur eine Lampe. In der Decke ist ein Riss, geformt wie ein Fluss. Du hast nie etwas so Schönes gesehen. Deine Hand ist schwer wie ein Haus. Du bewegst einen Finger.
ending-1-title = Die letzte Seite
ending-1-text = Sie steht neben einem umgefallenen Stuhl, einen Brief in der Hand, mitten in der Geschichte von der schrecklichen Katze der Nachbarn. „Du hast es zu Ende gebracht“, sagt sie. „Du bringst es nie zu Ende.“ Du willst sagen, dass es dir leidtut. Was herauskommt, ist das Lied.
ending-2-title = Der Witz
ending-2-text = Später ist Zeit für alles: den Regen, die Straße, den leeren Sitz. Es gab nie etwas zu vergeben, sagt sie, und dann vergibt sie dir trotzdem. Sie erinnert sich noch an den Witz. Er war kein guter. Ihr lacht beide, bis eine Pflegerin nachsehen kommt, was los ist.
ending-3-title = Das Licht
ending-3-text = Nachts schläfst du wie alle anderen. Ab und zu warten dort vier Gestalten, und jede von ihnen trägt dein Gesicht. Sie haben das Licht angelassen. „Weiter hinab?“, fragt die Tapferste. Diesmal kennst du den Weg zurück.
sleep-title = Dieser Schlaf
sleep-time = Du hast geschlafen, { $hours ->
        [0] {""}
        [one] { $hours } Stunde und{" "}
       *[other] { $hours } Stunden und{" "}
    }{ $minutes ->
        [one] { $minutes } Minute lang.
       *[other] { $minutes } Minuten lang.
    }
sleep-depth = Du bist bis Tiefe { $depth } gesunken.
sleep-awakenings = { $count ->
        [0] Unterwegs hast du nie die Augen geöffnet.
        [one] Unterwegs hast du einmal die Augen geöffnet.
       *[other] Unterwegs hast du { $count }-mal die Augen geöffnet.
    }
credits-title = Ewiger Schlaf
credits-text = Gemacht in Rust mit der Bevy-Engine. Die Schriften sind LXGW WenKai TC und GB sowie Klee One, unter der SIL Open Font License. Die Bilder, die Glocken und das Lied macht das Spiel selbst.
credits-libraries = Die enthaltenen Bibliotheken und ihre Lizenzen stehen in THIRD-PARTY.html, die mit dem Spiel kommt.
credits-thanks = Danke, dass du bis zum letzten Takt geblieben bist.

memory-found = Eine Erinnerung kehrt zurück
memory-0-title = Der Stuhl
memory-0-text = Ein Stuhl neben einem Bett. Jemand hat so lange darin gesessen, dass das Kissen seine Form angenommen hat. Du kennst den Mantel auf der Lehne.
memory-1-title = Regen
memory-1-text = Regen auf einer Windschutzscheibe. Du hast über irgendetwas gelacht. Du wünschst dir, du wüsstest noch, worüber, mehr als alles andere.
memory-2-title = Das Lied
memory-2-text = Eine Stimme summt immer dieselben vier Takte und hört stets vor dem Ende auf. In diesem Rhythmus hast du die ganze Zeit gekämpft.
memory-3-title = Weißes Licht
memory-3-text = Kein Mond. Eine Lampe an der Decke, und Menschen, die sich in ihr Licht beugen. „Bleib bei uns“, sagten sie, und du bist stattdessen hinabgegangen.
memory-4-title = Vier Gesichter
memory-4-text = Mut, der das Steuer hielt. Vernunft, die die Sekunden zählte. Milde, die nach dem anderen Sitz griff. Laune, die den Witz erzählte. Sie alle waren du.
memory-5-title = Der andere Sitz
memory-5-text = Er war leer, als sie die Tür öffneten. Sie war schon hinausgeklettert. Sie war es, die um Hilfe rief. Es geht ihr gut. Es geht ihr gut.
memory-6-title = Kalender
memory-6-text = Jemand streicht laut die Tage ab, damit du es weißt. Du hörst die Zahl, und das Dunkel wird ganz still.
memory-7-title = Briefe
memory-7-text = Sie liest dir vor: Wetter, Klatsch, die schreckliche Katze der Nachbarn. Jeden Abend endet sie mit denselben Worten. „Keine Eile. Aber ich bin da.“
memory-8-title = Die Tür
memory-8-text = Am Grund des Schlafs gibt es kein Ungeheuer, nur eine Tür, und du bist es, der sich dagegenlehnt. Du hattest Angst, sie würde dir nicht vergeben.
memory-9-title = Der letzte Takt
memory-9-text = Wieder das Lied. Diesmal bricht es nicht ab. Du summst das Ende, und irgendwo über dir fällt ein Stuhl um. Du kannst jetzt aufwachen, wann immer du willst. Der Traum lässt das Licht an.

# What the four say to each other, and sometimes what another answers.
talk-0 = Jemand hat sehr lange auf diesem Stuhl gesessen.
talk-0-answer = Lange genug, um das Kissen zu verbiegen. Ich versuche, nicht zu zählen.
talk-1 = Wir haben gelacht. Ich hoffe, es war etwas, das ich gesagt habe.
talk-1-answer = Meistens ist es das.
talk-2 = Darum schlage ich also immer im vierten Takt zu.
talk-2-answer = Und darum bringst du nie etwas zu Ende.
talk-3 = Es war nie ein Mond. Er bewegt sich nicht. Das hätte mir auffallen müssen.
talk-3-answer = Es ist dir aufgefallen. Du hast es uns nicht gesagt.
talk-4 = Ich hielt das Steuer.
talk-4-answer = Wir alle.
talk-5 = Es geht ihr gut. Lass es mich noch einmal sagen. Es geht ihr gut.
talk-5-answer = Sag es, so oft du willst.
talk-6 = Ich habe die Zahl gehört. Ich habe nachgezählt. Sie stimmt.
talk-6-answer = Dann lass uns nicht mehr Tage hinzufügen als nötig.
talk-7 = Ich will diese Katze kennenlernen.
talk-7-answer = Allen Berichten nach ist sie schrecklich.
talk-8 = Ich habe mich die ganze Zeit gegen diese Tür gelehnt. Ich dachte, ich bewache sie.
talk-8-answer = Du warst müde. Du kannst jetzt zurücktreten.
talk-9 = So endet es also. Das gefällt mir.
talk-9-answer = Wann immer du bereit bist.
talk-10 = Das Wasser reicht nur bis zu den Knien. Weiter.
talk-11 = Wenn das hier das flache Ende ist, wo ist dann der Rest des Beckens?
talk-11-answer = Unter uns. Alles.
talk-12 = Es ist so still hier. Man könnte fast einschlafen.
talk-12-answer = Sehr witzig.
talk-13 = Jedes Buch hier ist auf derselben Seite aufgeschlagen.
talk-13-answer = Ist es eine gute Seite?
talk-14 = Die Tinte ist verlaufen. Jemand hat hier geweint, oder es ist nur das Meer.
talk-15 = Ruhe, bitte. Das ist eine Bibliothek.
talk-15-answer = Die haben angefangen.
talk-16 = Die Äpfel ticken. Ich habe aufgehört, nach dem Warum zu fragen.
talk-17 = Ich habe einen der Äpfel gegessen. Jetzt bin ich immer vier Minuten zu früh.
talk-18 = Wer zieht das alles hier auf?
talk-18-answer = Ich hatte gehofft, dass du nicht fragst.
talk-19 = So viele Seiten, und keine wurde je abgeschickt.
talk-20 = Ein Papierschnitt. Nicht lachen.
talk-20-answer = Ich lache nicht. Ich falte ein Boot.
talk-21 = Falten wir es, schwimmt es. Lesen wir es, sinken wir.
talk-22 = Redet weiter, sonst vergisst dieser Ort, dass wir hier sind.
talk-23 = …
talk-23-answer = So lange hast du noch nie geschwiegen.
talk-24 = Ich höre mein eigenes Herz. Es hält den Takt.
talk-25 = Hoch. Das war nur Übung.
talk-26 = Sind noch alle da? Dann war es nicht so schlimm.
talk-27 = Jetzt wissen wir etwas, das wir vorher nicht wussten.
talk-28 = Das war Absicht.
talk-28-answer = Von uns allen vieren?
talk-29 = Wir sind wieder oben, und doch ein wenig klarer.
talk-30 = Moment, den Teil kenne ich. Wir gehen hinab, oder?
talk-30-answer = Hinab.
talk-31 = Du wärst fast aufgewacht. Das ist in Ordnung. Wir warten mit dir.
talk-32 = Der schon wieder. Er hat nichts gelernt. Wir schon.
talk-33 = Er erinnert sich an uns. Sieh nur, wie er dasteht.
talk-34 = Oh, hallo. Hast du uns vermisst?
talk-35 = Bleibt hinter mir.
talk-35-answer = Noch nie ist jemand hinter dir geblieben.
talk-36 = Ich habe die Stufen gezählt. Es sind mehr als beim letzten Mal.
talk-37 = Wenn du müde bist, können wir dich eine Weile tragen.
talk-38 = Glaubst du, der Traum geht weiter, wenn niemand hinsieht?
talk-38-answer = Das tut er. Ich habe gezählt.
talk-39 = Wenn wir aufwachen, sage ich als Erste, dass es mir leidtut.
talk-39-answer = Wir sagen es gemeinsam.
