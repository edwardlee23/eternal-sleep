# Eternal Sleep: French (the same ids and variables as en.ftl)

game-title = Sommeil éternel
language-name = Français

hero-0 = Vaillance
hero-1 = Raison
hero-2 = Clémence
hero-3 = Fantaisie

stratum-0 = Les Bas-fonds
stratum-1 = La Bibliothèque engloutie
stratum-2 = Le Verger d’horlogerie
stratum-3 = La Mer de papier
stratum-4 = Le Grand Calme

foe-none = …
foe-0 = Carapace · les petits coups glissent dessus
foe-1 = Frisson · vif et fragile
foe-2 = Rouage · tourne toujours plus vite
foe-3 = Ravaudeuse · soigne les blessés
foe-4 = Regard · ralentit qui il frappe
nightmare-0 = Le Ressac
nightmare-1 = La Bibliothécaire
nightmare-2 = Le Pendule
nightmare-3 = La Marée de papier
nightmare-4 = La Silencieuse
nightmare-0-art = { $name } · lance une vague sur tous
nightmare-1-art = { $name } · fait recommencer leur tour à tous
nightmare-2-art = { $name } · un grand coup, sur le plus valide
nightmare-3-art = { $name } · entaille tout le monde et se rapièce
nightmare-4-art = { $name } · frappe tous et avale l’Élan
nightmare-gathers = { $name } se ramasse · un Élan l’en empêche
nightmare-gathers-silent = { $name } se ramasse
nightmare-burdened = { $line } · { $first }
nightmare-burdened-twice = { $line } · { $first } · { $second }
burden-0 = Cuirassé
burden-1 = Sans repos
burden-2 = Affamé
burden-3 = Pesant
burden-4 = Rancunier

depth = Profondeur { $depth }
depth-boss = Profondeur { $depth } · Cauchemar
reverie = Rêverie { $amount }
lucidity = Lucidité { $amount }
level = Niv. { $level }
hit-points = { $hp } / { $max }
bond = Lien · { $cost }
bond-rank = Lien { $rank }
surge = Élan
surge-charging = Élan { $percent } %
awaken = S’éveiller +{ $amount }
awaken-locked = Éveil après la profondeur { $depth }
memories = Souvenirs { $found }/{ $total }
continue = Continuer
cancel = Pas encore
page-count = { $at } / { $total }

settings = Réglages
settings-keys = Tab et Enter atteignent chaque bouton. 1 à 4 resserrent un lien, B décide qui les resserre, Space libère l’Élan, T se tourne vers qui attend, M ouvre les souvenirs, J le livre, O ces réglages, L les langues, R dit où en sont les choses, F11 remplit l’écran.
settings-gamepad = Manette : le stick gauche ou la croix passe d’un bouton à l’autre. Des quatre boutons de droite, celui du bas appuie, celui de droite revient en arrière, celui de gauche libère l’Élan et celui du haut ouvre le livre. Le stick droit fait défiler une longue page, Start ouvre ces réglages et Select se tourne vers qui attend.
setting-bonds = Liens · { $value }
bonds-themselves = se resserrent seuls
bonds-by-hand = à la main seulement
setting-awakening = Éveil · { $value }
awakening-first = à la main, la première fois
awakening-by-hand = à la main seulement
awakening-itself = après { $hours } h sans avancer
setting-language = Langue · { $value }
setting-language-system = Langue · { $value }, comme le système
languages-title = Langue
language-system = Comme le système · { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· traduction par IA
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· utilisée
    }
language-one = { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· traduction par IA
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· utilisée
    }
setting-music = Musique · { $percent ->
        [0] coupée
       *[other] { $percent } %
    }
setting-effects = Effets · { $percent ->
        [0] coupés
       *[other] { $percent } %
    }
setting-text-size = Taille du texte · { $percent } %
setting-motion = Mouvement · { $value }
motion-full = complet
motion-calm = calme
setting-talk = Paroles · { $value }
talk-on = quand ils veulent
talk-off = jamais
setting-news = Annonces · { $value }
news-on = à voix haute
news-off = muettes
news-depth = Profondeur { $depth }.
news-nightmare = Un Cauchemar : { $name }.
news-nightmare-beaten = Le Cauchemar est vaincu.
news-fell = Les quatre sont tombées.
news-memory = Un souvenir revient : { $title }.
news-keepsake = Une relique a été trouvée.
news-awoke = Le rêveur s’est éveillé : Lucidité +{ $amount }.
news-hero = { $name } : { $health }.
health-well = en forme
health-hurt = blessée
health-badly = gravement blessée
health-fallen = à terre
setting-screen = Écran · { $value }
screen-window = fenêtre
screen-full = plein
save-copy = Copier la partie
save-paste = Coller la partie
copy-title = À emporter
copy-done = La partie est dans le presse-papiers, en une seule longue ligne de texte. Gardez-la dans une note, ou envoyez-la-vous. Pour continuer dans un autre navigateur ou sur un autre ordinateur, collez-y le texte et choisissez Coller la partie dans les réglages.
copy-failed = Le presse-papiers n’a pas pu être utilisé, rien n’a donc été copié.
paste-title = Continuer l’autre rêve ?
paste-pasted = Celui qui est collé : profondeur { $depth }, souvenirs { $memories }, éveils { $awakenings }.
paste-ours = Celui-ci : profondeur { $depth }, souvenirs { $memories }, éveils { $awakenings }.
paste-hint = Le rêve collé prend la place de celui-ci. Celui-ci est gardé à côté de la sauvegarde, sous un autre nom.
paste-replace = Le continuer
paste-refused = Ce rêve reste
paste-nothing = Il n’y a pas de partie dans le presse-papiers, ou le jeu n’a pas eu le droit de regarder. Copiez-en une d’abord, et acceptez si le navigateur le demande.
paste-damaged = Le texte est abîmé, ou n’est qu’une partie d’une sauvegarde. Copiez-le de nouveau, en entier.
paste-newer = La partie vient d’une version plus récente du jeu. Mettez d’abord celle-ci à jour.
version = Version { $number }

intro-title = Vous dormez
intro-text = Vous ne vous souvenez pas de vous être couché. Quatre silhouettes attendent dans le noir, et chacune a votre visage. « En bas », dit la plus vaillante. « Ce que nous avons perdu est plus bas. »
intro-hint = Elles combattent, s’enfoncent et resserrent leurs liens avec la Rêverie d’elles-mêmes, même en votre absence. Resserrez-en un vous-même quand vous voulez, et appuyez sur Élan quand il est plein.

notice-title = À propos de votre partie
notice-not-saving = Le jeu ne peut pas enregistrer sa sauvegarde pour l’instant ; votre progression risque d’être perdue à la fermeture.
notice-set-aside = Votre sauvegarde n’a pas pu être lue. Elle est toujours dans le dossier des sauvegardes sous un autre nom, et une nouvelle partie a commencé.
notice-set-aside-browser = Votre sauvegarde n’a pas pu être lue. Ce navigateur la garde toujours sous un autre nom, et une nouvelle partie a commencé.
notice-already-open = Le jeu est déjà ouvert dans une autre fenêtre. Rien de ce que vous faites dans celle-ci ne sera enregistré.

journal-title = Pendant votre absence
journal-time = Le rêve a continué { $hours ->
        [0] {""}
        [one] { $hours } heure et{" "}
        [many] { $hours } heures et{" "}
       *[other] { $hours } heures et{" "}
    }{ $minutes ->
        [one] { $minutes } minute.
        [many] { $minutes } minutes.
       *[other] { $minutes } minutes.
    }
journal-awakenings = { $count ->
        [one] Le rêveur s’est éveillé une fois et s’est rendormi. Lucidité +{ $lucidity }
        [many] Le rêveur s’est éveillé { $count } fois et s’est rendormi. Lucidité +{ $lucidity }
       *[other] Le rêveur s’est éveillé { $count } fois et s’est rendormi. Lucidité +{ $lucidity }
    }
journal-depth = De la profondeur { $from } à la profondeur { $to }.
journal-victories = { $count ->
        [one] { $count } bande d’ombres mise au repos.
        [many] { $count } bandes d’ombres mises au repos.
       *[other] { $count } bandes d’ombres mises au repos.
    }
journal-falls = { $count ->
        [0] Le groupe n’est jamais tombé.
        [one] Le groupe est tombé une fois, et s’est relevé.
        [many] Le groupe est tombé { $count } fois, et s’est relevé.
       *[other] Le groupe est tombé { $count } fois, et s’est relevé.
    }
journal-gains = Rêverie +{ $reverie } · Niveaux +{ $levels }
journal-bonds = { $count ->
        [one] Un lien s’est resserré.
        [many] Les liens se sont resserrés { $count } fois.
       *[other] Les liens se sont resserrés { $count } fois.
    }
journal-keepsakes = { $count ->
        [one] Une relique a été trouvée.
        [many] { $count } reliques ont été trouvées.
       *[other] { $count } reliques ont été trouvées.
    }

keepsakes-title = Reliques · { $hero }
keepsakes-hint = Chacune peut en porter une. Les Cauchemars en laissent toujours une derrière eux. À l’éveil, seul ce qui est porté reste.
keepsakes-worn = Portée
keepsakes-bag = Dans le sac · { $count }/{ $most }
keepsake-none = +
keepsake-let-go = Lâcher · { $amount }
keepsake-0 = Montre { $rarity } · agit { $percent } % plus vite
keepsake-1 = Boîte à musique { $rarity } · arts +{ $percent } %
keepsake-2 = Lettre { $rarity } · soigne { $percent } % par tour
keepsake-3 = Lanterne { $rarity } · Élan +{ $percent } %
keepsake-4 = Pièce { $rarity } · Rêverie +{ $percent } %
rarity-0 = pâle
rarity-1 = claire
rarity-2 = vive

book = Livre
book-foes = Ennemis
book-rested = au repos { $count }
book-nightmare = au repos { $count } · brisés { $broken }
burdens-title = Fardeaux
burdens-hint = À partir de la profondeur 110, chaque Cauchemar en porte un, et à partir de 160, deux.
burden-0-does = { $name } · subit un tiers de moins, sauf d’un Élan
burden-1-does = { $name } · se ramasse plus souvent pour son art
burden-2-does = { $name } · se soigne de ce qu’il frappe
burden-3-does = { $name } · qui il frappe perd du temps
burden-4-does = { $name } · frappe d’autant plus fort qu’il lui reste peu de vie
book-finds = Reliques
book-found = { $rarity } · { $count }
find-0 = Montre
find-1 = Boîte à musique
find-2 = Lettre
find-3 = Lanterne
find-4 = Pièce
book-goals = Objectifs
goal-progress = { $done } / { $goal }
goal-reached = atteint
awoke = Le rêveur s’est éveillé, et se rendort · Lucidité +{ $lucidity }
goal-told = Objectif atteint · { $goal }
goals-told = { $count } objectifs atteints · ils sont dans le livre
goal-0 = Franchir la profondeur { $goal }
goal-1 = Franchir la profondeur { $goal }
goal-2 = Franchir la profondeur { $goal }
goal-3 = S’éveiller { $goal } fois
goal-4 = S’éveiller { $goal } fois
goal-5 = Retrouver les { $goal } souvenirs
goal-6 = Se réveiller pour de bon
goal-7 = Briser l’art de chaque Cauchemar avec un Élan
goal-8 = Mettre au repos cent ennemis de chaque sorte
goal-9 = Mettre au repos { $goal } Cauchemars
goal-10 = Trouver toutes les reliques : pâles, claires et vives
goal-11 = Apprendre chaque leçon jusqu’au bout
goal-12 = Franchir la profondeur { $goal }
goal-13 = Franchir la profondeur { $goal }
goal-14 = Franchir la profondeur { $goal }
goal-15 = S’éveiller { $goal } fois
goal-16 = Mettre au repos { $goal } Cauchemars
goal-17 = Mettre au repos un Cauchemar portant chacun des { $goal } fardeaux

meeting-waits = { $name } attend · { $secs } s
meeting-answer = { $answer } · { $gift }
meeting-told = { $name } · { $gift }
meeting-went-by = { $name } a passé son chemin · { $gift }
gift-reverie = Rêverie +{ $amount }
gift-surge = l’Élan est plein
gift-health = tout le monde se remet
gift-keepsake = une relique
gift-dare = un combat plus dur pour Rêverie +{ $amount }
book-meetings = Rencontres
book-met = { $first } { $firsts } · { $second } { $seconds } · passés { $none }
meeting-0 = L’enfant sans ombre
meeting-0-text = Un enfant cherche son ombre. Elle a couru devant, dit l’enfant, et n’a pas voulu attendre.
meeting-0-0 = Chercher avec lui
meeting-0-1 = Lui prêter la vôtre
meeting-1 = Le train de nuit
meeting-1-text = Un train se tient là, sans rails. Ses portes sont ouvertes, et une lumière brille à l’intérieur.
meeting-1-0 = Se reposer sur un siège
meeting-1-1 = Prendre ce qui a été oublié
meeting-2 = Le guichet
meeting-2-text = Un guichet se dresse sous l’eau. L’employé vous fait signe d’approcher.
meeting-2-0 = Un aller simple, s’il vous plaît
meeting-2-1 = Demander les objets trouvés
meeting-3 = Le pêcheur
meeting-3-text = Quelqu’un pêche depuis le fond. La ligne monte jusqu’à la surface.
meeting-3-0 = Tirer avec lui
meeting-3-1 = Acheter la prise
meeting-4 = Le livre en retard
meeting-4-text = Un livre est ouvert à une page qui parle de vous. Il aurait dû être rendu depuis longtemps.
meeting-4-0 = Lire la suite
meeting-4-1 = Le rapporter
meeting-5 = La lampe de lecture
meeting-5-text = Une lampe brûle encore. Quelqu’un comptait sûrement revenir.
meeting-5-0 = S’asseoir à sa lumière
meeting-5-1 = Emporter la lumière
meeting-6 = L’horloge arrêtée
meeting-6-text = Elle demande qu’on la remonte. Elle ne dit pas pour quoi faire.
meeting-6-0 = La remonter
meeting-6-1 = La laisser reposer
meeting-7 = Le jardinier
meeting-7-text = Le jardinier cueille des poires de laiton. L’une d’elles fait tic-tac.
meeting-7-0 = Goûter celle-là
meeting-7-1 = Porter le panier
meeting-8 = Le bateau plié
meeting-8-text = Un bateau de papier avec de la place pour quatre. L’encre n’y est pas encore sèche.
meeting-8-0 = Monter à bord
meeting-8-1 = Le déplier
meeting-9 = L’écrivain public
meeting-9-text = Quelqu’un écrit les lettres que personne n’envoie.
meeting-9-0 = En dicter une
meeting-9-1 = En déchirer une
meeting-10 = Le dormeur
meeting-10-text = Quelqu’un dort ici, qui vous ressemble.
meeting-10-0 = Veiller sur lui
meeting-10-1 = Murmurer un nom
meeting-11 = La chaise vide
meeting-11-text = Une chaise près d’un lit vide. Elle est encore tiède.
meeting-11-0 = S’asseoir
meeting-11-1 = Regarder dessous

lessons-title = Leçons
lessons-hint = Ce qui est appris reste à chaque éveil. La Lucidité dépensée ici continue de rendre le groupe plus fort.
lessons-left = Lucidité à dépenser · { $left } sur { $all }
lesson-0 = { $hero } { $rank }/{ $ranks } · subit { $effect } % de dégâts en moins · { $price ->
        [0] apprise
       *[other] { $price } Lucidité
    }
lesson-1 = { $hero } { $rank }/{ $ranks } · art +{ $effect } % par ennemi touché · { $price ->
        [0] apprise
       *[other] { $price } Lucidité
    }
lesson-2 = { $hero } { $rank }/{ $ranks } · son art relève les tombés avec { $effect } % de vie · { $price ->
        [0] apprise
       *[other] { $price } Lucidité
    }
lesson-3 = { $hero } { $rank }/{ $ranks } · +{ $effect } % de chances de frapper juste · { $price ->
        [0] apprise
       *[other] { $price } Lucidité
    }
lesson-4 = Tous { $rank }/{ $ranks } · un nouveau sommeil commence { $effect } profondeurs plus bas · { $price ->
        [0] apprise
       *[other] { $price } Lucidité
    }

arts-hint = Chacune peut apprendre un second art, pour une autre sorte de combat. Appuyez de nouveau pour revenir au premier.
art-0 = { $hero } · Garde : un coup plus léger, et la vie revient · { $state }
art-1 = { $hero } · Lance : tout sur l’ennemi le plus fort · { $state }
art-2 = { $hero } · Braise : brûle chaque ennemi et soigne le plus blessé · { $state }
art-3 = { $hero } · Farce : une égratignure à chaque ennemi, et la foule perd du temps · { $state }
art-price = { $price } Lucidité
art-used = utilisé
art-rests = au repos

awaken-title = Ouvrir les yeux ?
awaken-text = Un instant, vous verrez la chambre. Puis le sommeil vous ramène à la surface : profondeur, niveaux, liens, Rêverie et sac sont perdus. Vos souvenirs et ce que vous portez restent, et vous gagnez { $amount } Lucidité.
awaken-hint = Chaque point de Lucidité rend le groupe 10 % plus fort, et tout ce qu’il gagne aussi.
awaken-lesson = Ce sera assez pour apprendre quelque chose : appuyez sur Lucidité, en haut, une fois rendormi.

vows-held = Vœux ·{ $silence ->
        [0] {""}
       *[other] {" "}Silence
    }{ $solitude ->
        [0] {""}
       *[other] {" "}Solitude
    }{ $dread ->
        [0] {""}
       *[other] {" "}Effroi
    }{ $haste ->
        [0] {""}
       *[other] {" "}Hâte
    }
vows-hint = Des vœux pour le prochain sommeil. Chacun que vous tenez rapporte d’autant plus de Lucidité à sa fin. Sous chacun, les ennemis perdent aussi patience plus tôt.
vow-0 = Silence +{ $gain } % · l’Élan ne se remplit pas · { $taken ->
        [0] non prononcé
       *[other] prononcé
    }{ $depth ->
        [0] {""}
       *[other] {" "}· tenu jusqu’à la profondeur { $depth }
    }
vow-1 = Solitude +{ $gain } % · ce que vous portez ne fait rien · { $taken ->
        [0] non prononcé
       *[other] prononcé
    }{ $depth ->
        [0] {""}
       *[other] {" "}· tenu jusqu’à la profondeur { $depth }
    }
vow-2 = Effroi +{ $gain } % · les ennemis frappent 60 % plus fort · { $taken ->
        [0] non prononcé
       *[other] prononcé
    }{ $depth ->
        [0] {""}
       *[other] {" "}· tenu jusqu’à la profondeur { $depth }
    }
vow-3 = Hâte +{ $gain } % · les ennemis agissent 40 % plus vite · { $taken ->
        [0] non prononcé
       *[other] prononcé
    }{ $depth ->
        [0] {""}
       *[other] {" "}· tenu jusqu’à la profondeur { $depth }
    }
surge-silent = Silence

wake = Se réveiller
wake-again = La fin
wake-title = Se réveiller pour de bon ?
wake-text = La porte n’a jamais été fermée à clé. Derrière, il y a une chambre, et quelqu’un qui y attend depuis longtemps.
wake-hint = Rien du rêve n’est perdu. Il reprend là où vous le laissez, et la fin peut se relire.
ending-0-title = La Chambre
ending-0-text = La lune est une lampe, et la lampe n’est qu’une lampe. Au plafond, une fissure a la forme d’un fleuve. Vous n’avez jamais rien vu d’aussi beau. Votre main est lourde comme une maison. Vous bougez un doigt.
ending-1-title = La Dernière Page
ending-1-text = Elle se tient près d’une chaise renversée, une lettre à la main, au beau milieu de l’affreux chat du voisin. « Tu l’as finie », dit-elle. « Tu ne la finis jamais. » Vous voulez lui dire que vous êtes désolé. Ce qui sort, c’est la chanson.
ending-2-title = La Blague
ending-2-text = Plus tard, il y a du temps pour tout : la pluie, la route, le siège vide. Il n’y a jamais rien eu à pardonner, dit-elle, et elle vous pardonne quand même. Elle se souvient encore de la blague. Elle n’était pas bonne. Vous riez tous les deux jusqu’à ce qu’une infirmière vienne voir ce qui ne va pas.
ending-3-title = La Lumière
ending-3-text = La nuit, vous dormez comme tout le monde. Parfois, quatre silhouettes y attendent, et chacune a votre visage. Elles ont laissé la lumière allumée. « Plus bas ? » demande la plus vaillante. Cette fois, vous connaissez le chemin du retour.
sleep-title = Ce sommeil
sleep-time = Vous avez dormi { $hours ->
        [0] {""}
        [one] { $hours } heure et{" "}
        [many] { $hours } heures et{" "}
       *[other] { $hours } heures et{" "}
    }{ $minutes ->
        [one] { $minutes } minute.
        [many] { $minutes } minutes.
       *[other] { $minutes } minutes.
    }
sleep-depth = Vous êtes descendu jusqu’à la profondeur { $depth }.
sleep-awakenings = { $count ->
        [0] Vous n’avez jamais ouvert les yeux en chemin.
        [one] Vous avez ouvert les yeux une fois en chemin.
        [many] Vous avez ouvert les yeux { $count } fois en chemin.
       *[other] Vous avez ouvert les yeux { $count } fois en chemin.
    }
credits-title = Sommeil éternel
credits-text = Fait en Rust avec le moteur Bevy. Les lettres sont LXGW WenKai TC et GB et Klee One, sous la SIL Open Font License. Les images, les clochettes et la chanson sont faites par le jeu lui-même.
credits-libraries = Les bibliothèques incluses et leurs licences sont listées dans THIRD-PARTY.html, fourni avec le jeu.
credits-thanks = Merci d’être resté jusqu’à la dernière mesure.

memory-found = Un souvenir revient
memory-0-title = La Chaise
memory-0-text = Une chaise près d’un lit. Quelqu’un s’y est assis si longtemps que le coussin a pris sa forme. Vous connaissez ce manteau sur le dossier.
memory-1-title = La Pluie
memory-1-text = De la pluie sur un pare-brise. Vous riiez de quelque chose. Vous voudriez vous rappeler quoi, plus que vous ne voulez quoi que ce soit d’autre.
memory-2-title = La Chanson
memory-2-text = Une voix fredonne les quatre mêmes mesures, et s’arrête toujours avant la fin. C’est sur ce rythme que vous combattez depuis le début.
memory-3-title = Lumière blanche
memory-3-text = Pas une lune. Une lampe au plafond, et des gens penchés dessous. « Restez avec nous », disaient-ils, et vous êtes descendu à la place.
memory-4-title = Quatre visages
memory-4-text = Vaillance, qui tenait le volant. Raison, qui comptait les secondes. Clémence, qui tendait la main vers l’autre siège. Fantaisie, qui racontait la blague. Toutes étaient vous.
memory-5-title = L’Autre Siège
memory-5-text = Il était vide quand ils ont ouvert la portière. Elle était déjà sortie. C’est elle qui a appelé à l’aide. Elle va bien. Elle va bien.
memory-6-title = Calendrier
memory-6-text = Quelqu’un barre les jours à voix haute, pour que vous sachiez. Vous entendez le nombre, et le noir devient très immobile.
memory-7-title = Lettres
memory-7-text = Elle vous fait la lecture : le temps qu’il fait, les potins, l’affreux chat du voisin. Chaque soir, elle finit par les mêmes mots. « Rien ne presse. Mais je suis là. »
memory-8-title = La Porte
memory-8-text = Au fond du sommeil, il n’y a pas de monstre, seulement une porte, et c’est vous qui pesez dessus. Vous aviez peur qu’elle ne vous pardonne pas.
memory-9-title = La Dernière Mesure
memory-9-text = La chanson encore. Cette fois, elle ne s’arrête pas. Vous fredonnez la fin, et quelque part au-dessus de vous, une chaise se renverse. Vous pouvez vous réveiller maintenant, quand vous voudrez. Le rêve laissera la lumière allumée.

# Ce que les quatre se disent, et parfois ce qu’une autre répond.
talk-0 = Quelqu’un s’est assis sur cette chaise très, très longtemps.
talk-0-answer = Assez pour creuser le coussin. J’essaie de ne pas compter.
talk-1 = Nous riions. J’espère que c’était à cause de moi.
talk-1-answer = C’est souvent le cas.
talk-2 = Voilà pourquoi je frappe toujours à la quatrième mesure.
talk-2-answer = Et pourquoi tu ne finis jamais rien.
talk-3 = Ce n’était pas une lune. Elle ne bouge pas. J’aurais dû le remarquer.
talk-3-answer = Tu l’as remarqué. Tu ne nous l’as pas dit.
talk-4 = Je tenais le volant.
talk-4-answer = Nous le tenions toutes.
talk-5 = Elle va bien. Laisse-moi le redire. Elle va bien.
talk-5-answer = Redis-le autant que tu veux.
talk-6 = J’ai entendu le nombre. J’ai recompté. C’est juste.
talk-6-answer = Alors n’ajoutons pas plus de jours qu’il ne faut.
talk-7 = Je veux rencontrer ce chat.
talk-7-answer = De l’avis de tous, il est affreux.
talk-8 = J’ai pesé sur cette porte tout ce temps. Je croyais la garder.
talk-8-answer = Tu étais fatiguée. Tu peux reculer maintenant.
talk-9 = C’est donc ainsi que ça finit. Ça me plaît.
talk-9-answer = Quand tu seras prête.
talk-10 = L’eau ne monte qu’aux genoux. Continuons.
talk-11 = Si c’est le petit bain, où est le reste de la piscine ?
talk-11-answer = Sous nous. Tout entier.
talk-12 = C’est si calme ici. On pourrait presque s’endormir.
talk-12-answer = Très drôle.
talk-13 = Tous les livres ici sont ouverts à la même page.
talk-13-answer = C’est une bonne page ?
talk-14 = L’encre a coulé. Quelqu’un a pleuré ici, ou ce n’est que la mer.
talk-15 = Silence, s’il vous plaît. Nous sommes dans une bibliothèque.
talk-15-answer = Ce sont eux qui ont commencé.
talk-16 = Les pommes font tic-tac. J’ai cessé de demander pourquoi.
talk-17 = J’ai mangé une des pommes. Maintenant j’ai toujours quatre minutes d’avance.
talk-18 = Qui remonte tout cela ?
talk-18-answer = J’espérais que tu ne poserais pas la question.
talk-19 = Tant de pages, et personne n’en a jamais envoyé une seule.
talk-20 = Une coupure de papier. Ne riez pas.
talk-20-answer = Je ne ris pas. Je plie un bateau.
talk-21 = Si on le plie, il flotte. Si on le lit, on coule.
talk-22 = Continuez de parler, sinon cet endroit va oublier que nous sommes là.
talk-23 = …
talk-23-answer = Tu n’as jamais été silencieuse aussi longtemps.
talk-24 = J’entends mon propre cœur. Il bat la mesure.
talk-25 = Debout. Ce n’était qu’un entraînement.
talk-26 = Tout le monde est encore là ? Alors ce n’était pas si terrible.
talk-27 = Maintenant, nous savons quelque chose que nous ignorions.
talk-28 = Je l’ai fait exprès.
talk-28-answer = Toutes les quatre ?
talk-29 = Nous revoilà en haut, et pourtant un peu plus lucides.
talk-30 = Attendez, je connais ce passage. On descend, c’est ça ?
talk-30-answer = On descend.
talk-31 = Tu as failli te réveiller. Ce n’est rien. Nous attendrons avec toi.
talk-32 = Encore celui-là. Il n’a rien appris. Nous, si.
talk-33 = Il se souvient de nous. Regarde comme il se tient.
talk-34 = Oh, bonjour. Nous vous avons manqué ?
talk-35 = Reste derrière moi.
talk-35-answer = Personne n’est jamais resté derrière toi.
talk-36 = J’ai compté les marches. Il y en a plus que la dernière fois.
talk-37 = Si tu es fatigué, nous pouvons te porter un moment.
talk-38 = Tu crois que le rêve continue quand personne ne regarde ?
talk-38-answer = Oui. J’ai compté.
talk-39 = Quand nous nous réveillerons, je serai la première à demander pardon.
talk-39-answer = Nous le dirons ensemble.
