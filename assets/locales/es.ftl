# Eternal Sleep: Spanish (the same ids and variables as en.ftl)

game-title = Sueño eterno
language-name = Español

hero-0 = Valor
hero-1 = Razón
hero-2 = Piedad
hero-3 = Capricho

stratum-0 = Los Bajíos
stratum-1 = La Biblioteca Hundida
stratum-2 = El Huerto de Relojería
stratum-3 = El Mar de Papel
stratum-4 = La Quietud

foe-none = …
foe-0 = Coraza · los golpes leves resbalan
foe-1 = Aleteo · veloz y frágil
foe-2 = Engranaje · gira cada vez más rápido
foe-3 = Zurcidora · cura a los heridos
foe-4 = Mirada · frena a quien golpea
nightmare-0 = La Resaca
nightmare-1 = La Bibliotecaria
nightmare-2 = El Péndulo
nightmare-3 = La Marea de Papel
nightmare-4 = La Sombra Callada
nightmare-0-art = { $name } · lanza una ola sobre todos
nightmare-1-art = { $name } · hace que todos empiecen su turno de nuevo
nightmare-2-art = { $name } · un gran golpe a quien tiene más vida
nightmare-3-art = { $name } · corta a todos y se remienda
nightmare-4-art = { $name } · golpea a todos y se traga la Oleada
nightmare-gathers = { $name } reúne fuerzas · una Oleada lo impide
nightmare-gathers-silent = { $name } reúne fuerzas
nightmare-burdened = { $line } · { $first }
nightmare-burdened-twice = { $line } · { $first } · { $second }
burden-0 = Con coraza
burden-1 = Sin sosiego
burden-2 = Con hambre
burden-3 = Con peso
burden-4 = Con rencor

depth = Profundidad { $depth }
depth-boss = Profundidad { $depth } · Pesadilla
reverie = Ensueño { $amount }
lucidity = Lucidez { $amount }
level = Nv { $level }
hit-points = { $hp } / { $max }
bond = Lazo · { $cost }
bond-rank = Lazo { $rank }
surge = Oleada
surge-charging = Oleada { $percent }%
awaken = Despertar +{ $amount }
awaken-locked = Despertar tras la profundidad { $depth }
memories = Recuerdos { $found }/{ $total }
continue = Continuar
cancel = Todavía no
page-count = { $at } / { $total }

settings = Ajustes
settings-keys = Tab y Enter llegan a todos los botones. De 1 a 4 se estrecha un lazo, B decide quién los estrecha, Espacio suelta la Oleada, T atiende a quien espera, M abre los recuerdos, J el libro, O estos ajustes, L los idiomas, R cuenta cómo van las cosas y F11 llena la pantalla.
settings-gamepad = Mando: la palanca izquierda o la cruceta va de botón en botón. De los cuatro botones de la derecha, el de abajo pulsa, el derecho vuelve atrás, el izquierdo suelta la Oleada y el de arriba abre el libro. La palanca derecha mueve una página larga, Start abre estos ajustes y Select atiende a quien espera.
setting-bonds = Lazos · { $value }
bonds-themselves = se estrechan solos
bonds-by-hand = solo a mano
setting-awakening = Despertar · { $value }
awakening-first = la primera vez, a mano
awakening-by-hand = solo a mano
awakening-itself = tras { $hours } h sin avanzar
setting-language = Idioma · { $value }
setting-language-system = Idioma · { $value }, como el sistema
languages-title = Idioma
language-system = Como el sistema · { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· traducción de IA
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· en uso
    }
language-one = { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· traducción de IA
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· en uso
    }
setting-music = Música · { $percent ->
        [0] no
       *[other] { $percent }%
    }
setting-effects = Efectos · { $percent ->
        [0] no
       *[other] { $percent }%
    }
setting-text-size = Tamaño del texto · { $percent }%
setting-motion = Movimiento · { $value }
motion-full = completo
motion-calm = tranquilo
setting-talk = Charla · { $value }
talk-on = cuando quieran
talk-off = nunca
setting-news = Avisos · { $value }
news-on = en voz alta
news-off = en silencio
news-depth = Profundidad { $depth }.
news-nightmare = Una Pesadilla: { $name }.
news-nightmare-beaten = La Pesadilla ha sido vencida.
news-fell = Los cuatro cayeron.
news-memory = Volvió un recuerdo: { $title }.
news-keepsake = Se encontró una reliquia.
news-awoke = Te despertaste: Lucidez +{ $amount }.
news-hero = { $name }: { $health }.
health-well = bien
health-hurt = con heridas
health-badly = con heridas graves
health-fallen = fuera de combate
setting-screen = Pantalla · { $value }
screen-window = ventana
screen-full = completa
save-copy = Copiar partida
save-paste = Pegar partida
copy-title = Para llevar
copy-done = La partida está en el portapapeles, como una sola línea larga de texto. Guárdala en una nota o envíatela. Para seguir en otro navegador o en otro equipo, copia allí el texto y elige Pegar partida en los ajustes.
copy-failed = No se pudo usar el portapapeles, así que no se ha copiado nada.
paste-title = ¿Seguir con el otro sueño?
paste-pasted = El pegado: profundidad { $depth }, recuerdos { $memories }, despertares { $awakenings }.
paste-ours = Este: profundidad { $depth }, recuerdos { $memories }, despertares { $awakenings }.
paste-hint = El sueño pegado ocupa el lugar de este. Este se conserva junto a la partida, con otro nombre.
paste-replace = Seguir con él
paste-refused = Este sueño se queda
paste-nothing = No hay ninguna partida en el portapapeles, o el juego no tuvo permiso para mirar. Copia una antes y acepta si el navegador pregunta.
paste-damaged = El texto está dañado o es solo una parte de la partida. Cópialo otra vez, entero.
paste-newer = La partida viene de una versión más nueva del juego. Actualiza antes esta.
version = Versión { $number }

intro-title = Duermes
intro-text = No recuerdas haberte acostado. Cuatro figuras esperan en la oscuridad, y todas tienen tu cara. «Abajo», dice la más valiente. «Lo que perdimos está más abajo».
intro-hint = Luchan, se hunden y estrechan sus lazos con Ensueño por su cuenta, también cuando no estás. Estrecha uno tú cuando quieras, y pulsa Oleada cuando esté llena.

notice-title = Sobre tu partida
notice-not-saving = El juego no puede guardar la partida en este momento, así que tu progreso puede perderse al cerrarlo.
notice-set-aside = No se pudo leer tu partida. Sigue en la carpeta de partidas con otro nombre, y ha empezado un juego nuevo.
notice-set-aside-browser = No se pudo leer tu partida. Este navegador la sigue guardando con otro nombre, y ha empezado un juego nuevo.
notice-already-open = El juego ya está abierto en otra ventana. Nada de lo que hagas en esta se guardará.

journal-title = Mientras no estabas
journal-time = El sueño siguió durante { $hours ->
        [0] {""}
        [one] { $hours } hora y{" "}
       *[other] { $hours } horas y{" "}
    }{ $minutes ->
        [one] { $minutes } minuto.
       *[other] { $minutes } minutos.
    }
journal-awakenings = { $count ->
        [one] Te despertaste una vez y volviste a dormirte. Lucidez +{ $lucidity }
       *[other] Te despertaste { $count } veces y volviste a dormirte. Lucidez +{ $lucidity }
    }
journal-depth = De la profundidad { $from } a la { $to }.
journal-victories = { $count ->
        [one] { $count } grupo de sombras descansa en paz.
       *[other] { $count } grupos de sombras descansan en paz.
    }
journal-falls = { $count ->
        [0] El grupo no cayó nunca.
        [one] El grupo cayó una vez y se levantó de nuevo.
       *[other] El grupo cayó { $count } veces y se levantó de nuevo.
    }
journal-gains = Ensueño +{ $reverie } · Niveles +{ $levels }
journal-bonds = { $count ->
        [one] Un lazo se hizo más estrecho.
       *[other] Los lazos se estrecharon { $count } veces.
    }
journal-keepsakes = { $count ->
        [one] Apareció una reliquia.
       *[other] Aparecieron { $count } reliquias.
    }

keepsakes-title = Reliquias · { $hero }
keepsakes-hint = Cada uno puede llevar una. Las Pesadillas siempre dejan una atrás. Al despertar solo queda la que se lleva puesta.
keepsakes-worn = Puesta
keepsakes-bag = En la bolsa · { $count }/{ $most }
keepsake-none = +
keepsake-let-go = Soltar · { $amount }
keepsake-0 = Reloj { $rarity } · actúa un { $percent }% más rápido
keepsake-1 = Caja de música { $rarity } · artes +{ $percent }%
keepsake-2 = Carta { $rarity } · cura un { $percent }% por turno
keepsake-3 = Farol { $rarity } · Oleada +{ $percent }%
keepsake-4 = Moneda { $rarity } · Ensueño +{ $percent }%
rarity-0 = tenue
rarity-1 = reluciente
rarity-2 = radiante

book = Libro
book-foes = Enemigos
book-rested = en paz { $count }
book-nightmare = en paz { $count } · artes rotas { $broken }
burdens-title = Cargas
burdens-hint = Desde la profundidad 110 cada Pesadilla lleva una, y desde la 160, dos.
burden-0-does = { $name } · recibe un tercio menos, salvo de una Oleada
burden-1-does = { $name } · reúne fuerzas para su arte más a menudo
burden-2-does = { $name } · se cura con lo que golpea
burden-3-does = { $name } · quien recibe su golpe pierde tiempo
burden-4-does = { $name } · golpea más fuerte cuanta menos vida tiene
book-finds = Reliquias
book-found = { $rarity } · { $count }
find-0 = Reloj
find-1 = Caja de música
find-2 = Carta
find-3 = Farol
find-4 = Moneda
book-goals = Metas
goal-progress = { $done } / { $goal }
goal-reached = cumplida
awoke = Te despertaste y vuelves a dormir · Lucidez +{ $lucidity }
goal-told = Meta cumplida · { $goal }
goals-told = { $count } metas cumplidas · están en el libro
goal-0 = Supera la profundidad { $goal }
goal-1 = Supera la profundidad { $goal }
goal-2 = Supera la profundidad { $goal }
goal-3 = Despierta { $goal } veces
goal-4 = Despierta { $goal } veces
goal-5 = Encuentra los { $goal } recuerdos
goal-6 = Despierta de verdad
goal-7 = Rompe el arte de cada Pesadilla con una Oleada
goal-8 = Da descanso a cien enemigos de cada clase
goal-9 = Da descanso a { $goal } Pesadillas
goal-10 = Encuentra todas las reliquias: tenues, relucientes y radiantes
goal-11 = Aprende todas las lecciones hasta el final
goal-12 = Supera la profundidad { $goal }
goal-13 = Supera la profundidad { $goal }
goal-14 = Supera la profundidad { $goal }
goal-15 = Despierta { $goal } veces
goal-16 = Da descanso a { $goal } Pesadillas
goal-17 = Da descanso a una Pesadilla con cada una de las { $goal } cargas

meeting-waits = { $name } espera · { $secs } s
meeting-answer = { $answer } · { $gift }
meeting-told = { $name } · { $gift }
meeting-went-by = { $name } siguió su camino · { $gift }
gift-reverie = Ensueño +{ $amount }
gift-surge = la Oleada está llena
gift-health = todos se recuperan
gift-keepsake = una reliquia
gift-dare = un combate más duro por Ensueño +{ $amount }
book-meetings = Encuentros
book-met = { $first } { $firsts } · { $second } { $seconds } · sin respuesta { $none }
meeting-0 = La niña sin sombra
meeting-0-text = Una niña busca su sombra. Dice que se adelantó y no quiso esperar.
meeting-0-0 = Buscar con ella
meeting-0-1 = Prestarle la tuya
meeting-1 = El tren nocturno
meeting-1-text = Hay un tren sin vías. Tiene las puertas abiertas y una luz encendida.
meeting-1-0 = Descansar en un asiento
meeting-1-1 = Llevarse lo olvidado
meeting-2 = La taquilla
meeting-2-text = Hay una taquilla bajo el agua. Quien atiende te hace señas.
meeting-2-0 = Solo ida, por favor
meeting-2-1 = Preguntar por objetos perdidos
meeting-3 = El pescador
meeting-3-text = Alguien pesca desde abajo. El sedal sube hasta la superficie.
meeting-3-0 = Tirar del sedal
meeting-3-1 = Comprarle la pesca
meeting-4 = El libro sin devolver
meeting-4-text = Un libro está abierto por una página que habla de ti. El plazo venció hace mucho.
meeting-4-0 = Seguir leyendo
meeting-4-1 = Devolverlo
meeting-5 = La lámpara de lectura
meeting-5-text = Una lámpara sigue encendida. Alguien pensaba volver.
meeting-5-0 = Sentarse a su luz
meeting-5-1 = Llevarse la luz
meeting-6 = El reloj parado
meeting-6-text = Pide que le den cuerda. No dice para qué.
meeting-6-0 = Darle cuerda
meeting-6-1 = Dejarlo descansar
meeting-7 = El jardinero
meeting-7-text = El jardinero recoge peras de latón. Una hace tictac.
meeting-7-0 = Probar esa
meeting-7-1 = Llevar la cesta
meeting-8 = El barco plegado
meeting-8-text = Un barco de papel con sitio para cuatro. La tinta aún no está seca.
meeting-8-0 = Subir a bordo
meeting-8-1 = Desplegarlo
meeting-9 = Quien escribe cartas
meeting-9-text = Alguien escribe las cartas que nadie envía.
meeting-9-0 = Dictar una
meeting-9-1 = Romper una
meeting-10 = Quien duerme
meeting-10-text = Aquí duerme alguien que se parece a ti.
meeting-10-0 = Velar su sueño
meeting-10-1 = Susurrar un nombre
meeting-11 = La silla vacía
meeting-11-text = Una silla junto a una cama vacía. Aún está tibia.
meeting-11-0 = Sentarse
meeting-11-1 = Mirar debajo

lessons-title = Lecciones
lessons-hint = Lo aprendido queda tras cada despertar. La Lucidez gastada aquí sigue haciendo más fuerte al grupo.
lessons-left = Lucidez por gastar · { $left } de { $all }
lesson-0 = { $hero } { $rank }/{ $ranks } · recibe un { $effect }% menos de daño · { $price ->
        [0] aprendida
       *[other] { $price } de Lucidez
    }
lesson-1 = { $hero } { $rank }/{ $ranks } · arte +{ $effect }% por cada enemigo que alcanza · { $price ->
        [0] aprendida
       *[other] { $price } de Lucidez
    }
lesson-2 = { $hero } { $rank }/{ $ranks } · su arte levanta a los caídos con un { $effect }% de vida · { $price ->
        [0] aprendida
       *[other] { $price } de Lucidez
    }
lesson-3 = { $hero } { $rank }/{ $ranks } · +{ $effect }% de probabilidad de golpe certero · { $price ->
        [0] aprendida
       *[other] { $price } de Lucidez
    }
lesson-4 = Todos { $rank }/{ $ranks } · un nuevo sueño empieza { $effect } niveles más abajo · { $price ->
        [0] aprendida
       *[other] { $price } de Lucidez
    }

arts-hint = Cada cual puede aprender un segundo arte, para otra clase de combate. Púlsalo otra vez para volver al primero.
art-0 = { $hero } · Firmeza: un golpe más leve, y recupera vida · { $state }
art-1 = { $hero } · Lanza: todo contra el enemigo más fuerte · { $state }
art-2 = { $hero } · Brasa: quema a todos los enemigos y cura a quien esté peor · { $state }
art-3 = { $hero } · Travesura: un rasguño a cada enemigo, y la multitud pierde tiempo · { $state }
art-price = { $price } de Lucidez
art-used = en uso
art-rests = en reposo

awaken-title = ¿Abrir los ojos?
awaken-text = Por un momento verás la habitación. Luego el sueño te devuelve a la superficie: la profundidad, los niveles, los lazos, el Ensueño y la bolsa se pierden. Tus recuerdos y lo que llevas puesto quedan, y ganas { $amount } de Lucidez.
awaken-hint = Cada punto de Lucidez hace al grupo un 10% más fuerte, y aumenta igual todo lo que gana.
awaken-lesson = Bastará para aprender algo: pulsa Lucidez, arriba, cuando duermas de nuevo.

vows-held = Votos ·{ $silence ->
        [0] {""}
       *[other] {" "}Silencio
    }{ $solitude ->
        [0] {""}
       *[other] {" "}Soledad
    }{ $dread ->
        [0] {""}
       *[other] {" "}Pavor
    }{ $haste ->
        [0] {""}
       *[other] {" "}Prisa
    }
vows-hint = Votos para el próximo sueño. Cada uno que cumplas trae esa Lucidez de más al final. Con cada uno, los enemigos también pierden antes la paciencia.
vow-0 = Silencio +{ $gain }% · la Oleada no se llena · { $taken ->
        [0] sin hacer
       *[other] hecho
    }{ $depth ->
        [0] {""}
       *[other] {" "}· cumplido hasta la profundidad { $depth }
    }
vow-1 = Soledad +{ $gain }% · lo que llevas puesto no hace nada · { $taken ->
        [0] sin hacer
       *[other] hecho
    }{ $depth ->
        [0] {""}
       *[other] {" "}· cumplido hasta la profundidad { $depth }
    }
vow-2 = Pavor +{ $gain }% · los enemigos golpean un 60% más fuerte · { $taken ->
        [0] sin hacer
       *[other] hecho
    }{ $depth ->
        [0] {""}
       *[other] {" "}· cumplido hasta la profundidad { $depth }
    }
vow-3 = Prisa +{ $gain }% · los enemigos actúan un 40% más rápido · { $taken ->
        [0] sin hacer
       *[other] hecho
    }{ $depth ->
        [0] {""}
       *[other] {" "}· cumplido hasta la profundidad { $depth }
    }
surge-silent = Silencio

wake = Despertar
wake-again = El final
wake-title = ¿Despertar de verdad?
wake-text = La puerta nunca estuvo cerrada con llave. Detrás hay una habitación, y alguien que lleva mucho tiempo esperando allí.
wake-hint = Nada del sueño se pierde. Sigue donde lo dejes, y el final se puede volver a leer.
ending-0-title = La habitación
ending-0-text = La luna es una lámpara, y la lámpara es solo una lámpara. En el techo hay una grieta con forma de río. Nunca has visto nada tan hermoso. La mano te pesa como una casa. Mueves un dedo.
ending-1-title = La última página
ending-1-text = Ella está de pie junto a una silla caída, con una carta en la mano, a mitad de la historia del horrible gato del vecino. «La has terminado», dice. «Nunca la terminas». Quieres decirle que lo sientes. Lo que sale es la canción.
ending-2-title = El chiste
ending-2-text = Después hay tiempo para todo: la lluvia, la carretera, el asiento vacío. Nunca hubo nada que perdonar, dice ella, y luego te perdona de todos modos. Todavía se acuerda del chiste. No era bueno. Y la risa no para hasta que viene una enfermera a ver qué pasa.
ending-3-title = La luz
ending-3-text = Por la noche duermes como todo el mundo. De vez en cuando cuatro figuras esperan allí, y todas tienen tu cara. Han dejado la luz encendida. «¿Más abajo?», pregunta la más valiente. Esta vez conoces el camino de vuelta.
sleep-title = Este sueño
sleep-time = Dormiste { $hours ->
        [0] {""}
        [one] { $hours } hora y{" "}
       *[other] { $hours } horas y{" "}
    }{ $minutes ->
        [one] { $minutes } minuto.
       *[other] { $minutes } minutos.
    }
sleep-depth = Te hundiste hasta la profundidad { $depth }.
sleep-awakenings = { $count ->
        [0] No abriste los ojos ni una vez por el camino.
        [one] Abriste los ojos una vez por el camino.
       *[other] Abriste los ojos { $count } veces por el camino.
    }
credits-title = Sueño eterno
credits-text = Hecho en Rust con el motor Bevy. Las letras son LXGW WenKai TC y GB y Klee One, con la licencia SIL Open Font License. Las imágenes, las campanas y la canción las crea el propio juego.
credits-libraries = Las bibliotecas que contiene y sus licencias están en THIRD-PARTY.html, que viene con el juego.
credits-thanks = Gracias por quedarte hasta el último compás.

memory-found = Vuelve un recuerdo
memory-0-title = La silla
memory-0-text = Una silla junto a una cama. Alguien ha pasado tanto tiempo en ella que el cojín ha tomado su forma. Conoces ese abrigo del respaldo.
memory-1-title = Lluvia
memory-1-text = Lluvia en un parabrisas. Te reías de algo. Querrías recordar qué era, más de lo que quieres ninguna otra cosa.
memory-2-title = La canción
memory-2-text = Una voz tararea los mismos cuatro compases y se detiene siempre antes del final. Todo este tiempo has luchado a ese ritmo.
memory-3-title = Luz blanca
memory-3-text = No es una luna. Es una lámpara en el techo, con gente que se inclina hacia ella. «Quédate con nosotros», dijeron, y tú te fuiste hacia abajo.
memory-4-title = Cuatro caras
memory-4-text = Valor, que sujetaba el volante. Razón, que contaba los segundos. Piedad, que tendió la mano hacia el otro asiento. Capricho, que contó el chiste. Todas eran tú.
memory-5-title = El otro asiento
memory-5-text = Estaba vacío cuando abrieron la puerta. Ella ya había salido. Fue ella quien pidió ayuda. Está bien. Está bien.
memory-6-title = Calendario
memory-6-text = Alguien tacha los días en voz alta, para que lo sepas. Oyes el número, y la oscuridad se queda muy quieta.
memory-7-title = Cartas
memory-7-text = Ella te lee: el tiempo, los chismes, el horrible gato del vecino. Cada noche termina con las mismas palabras. «Sin prisa. Pero aquí estoy».
memory-8-title = La puerta
memory-8-text = En el fondo del sueño no hay ningún monstruo, solo una puerta, y eres tú quien la empuja para que no se abra. Temías que ella no te perdonara.
memory-9-title = El último compás
memory-9-text = Otra vez la canción. Esta vez no se detiene. Tarareas el final, y en algún lugar por encima de ti cae una silla. Ya puedes despertar, cuando quieras. El sueño dejará la luz encendida.

talk-0 = Alguien pasó mucho tiempo en esa silla.
talk-0-answer = Tanto que hundió el cojín. Intento no contar.
talk-1 = Nos reíamos. Espero que fuera por algo que dije yo.
talk-1-answer = Suele serlo.
talk-2 = Así que por eso golpeo siempre en el cuarto compás.
talk-2-answer = Y por eso nunca terminas nada.
talk-3 = Nunca fue una luna. No se mueve. Debí darme cuenta.
talk-3-answer = Te diste cuenta. No nos lo dijiste.
talk-4 = Yo llevaba el volante.
talk-4-answer = Lo llevábamos todos.
talk-5 = Ella está bien. Déjame decirlo otra vez. Ella está bien.
talk-5-answer = Dilo cuantas veces quieras.
talk-6 = Oí el número. Volví a contar. Es correcto.
talk-6-answer = Pues no sumemos más días de los necesarios.
talk-7 = Quiero conocer a ese gato.
talk-7-answer = Según dicen, es horrible.
talk-8 = Todo este tiempo me apoyé en esa puerta. Creía que la guardaba.
talk-8-answer = Estabas cansado. Ya puedes apartarte.
talk-9 = Así que termina así. Me gusta.
talk-9-answer = Cuando quieras.
talk-10 = El agua solo llega a las rodillas. Adelante.
talk-11 = Si esta es la parte baja, ¿dónde está el resto de la piscina?
talk-11-answer = Debajo de nosotros. Toda.
talk-12 = Qué calma hay aquí. Casi da sueño.
talk-12-answer = Muy buena.
talk-13 = Todos los libros están abiertos por la misma página.
talk-13-answer = ¿Es una buena página?
talk-14 = La tinta se ha corrido. Alguien lloró aquí, o es solo el mar.
talk-15 = Silencio, por favor. Esto es una biblioteca.
talk-15-answer = Empezaron ellos.
talk-16 = Las manzanas hacen tictac. Ya no pregunto por qué.
talk-17 = Me comí una manzana. Ahora siempre llego cuatro minutos antes.
talk-18 = ¿Quién da cuerda a todo esto?
talk-18-answer = Esperaba que no lo preguntaras.
talk-19 = Tantas páginas, y nadie envió ninguna.
talk-20 = Un corte con papel. No os riáis.
talk-20-answer = No me río. Estoy plegando un barco.
talk-21 = Si la plegamos, flota. Si la leemos, nos hundimos.
talk-22 = Seguid hablando, o este lugar olvidará que estamos aquí.
talk-23 = …
talk-23-answer = Nunca habías callado tanto tiempo.
talk-24 = Oigo mi propio corazón. Lleva el compás.
talk-25 = Arriba. Solo era un ensayo.
talk-26 = ¿Seguimos todos aquí? Entonces no fue tan malo.
talk-27 = Ahora sabemos algo que antes no sabíamos.
talk-28 = Lo hice a propósito.
talk-28-answer = ¿Los cuatro?
talk-29 = Estamos otra vez arriba, y aun así algo más lúcidos.
talk-30 = Espera, esta parte me la sé. Vamos hacia abajo, ¿no?
talk-30-answer = Abajo.
talk-31 = Casi despiertas. No pasa nada. Esperaremos contigo.
talk-32 = Otra vez esta. No ha aprendido nada. Nosotros sí.
talk-33 = Nos recuerda. Mirad cómo se planta.
talk-34 = Ah, hola. ¿Nos echabas de menos?
talk-35 = Quedaos detrás de mí.
talk-35-answer = Nadie se ha quedado nunca detrás de ti.
talk-36 = He contado los pasos. Hay más que la última vez.
talk-37 = Si te cansas, podemos llevarte un rato.
talk-38 = ¿Creéis que el sueño sigue cuando nadie mira?
talk-38-answer = Sigue. Lo he contado.
talk-39 = Cuando despertemos, seré la primera en pedir perdón.
talk-39-answer = Lo diremos juntos.
