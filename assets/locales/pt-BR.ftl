# Eternal Sleep: Brazilian Portuguese (the same ids and variables as en.ftl)

game-title = Sono Eterno
language-name = Português (Brasil)

hero-0 = Valor
hero-1 = Razão
hero-2 = Piedade
hero-3 = Capricho

stratum-0 = Os Baixios
stratum-1 = A Biblioteca Submersa
stratum-2 = O Pomar de Engrenagens
stratum-3 = O Mar de Papel
stratum-4 = A Quietude

foe-none = …
foe-0 = Carapaça · golpes leves resvalam
foe-1 = Adejo · rápido e frágil
foe-2 = Roda Dentada · gira cada vez mais rápido
foe-3 = Remendeira · cura os feridos
foe-4 = Olhar · retarda quem atinge
nightmare-0 = A Ressaca
nightmare-1 = A Bibliotecária
nightmare-2 = O Pêndulo
nightmare-3 = A Maré de Papel
nightmare-4 = A Silenciosa
nightmare-0-art = { $name } · lança uma onda sobre todos
nightmare-1-art = { $name } · faz todos recomeçarem o turno
nightmare-2-art = { $name } · um grande golpe em quem tem mais vida
nightmare-3-art = { $name } · corta todos e se remenda
nightmare-4-art = { $name } · atinge todos e engole o Ímpeto
nightmare-gathers = { $name } reúne forças · um Ímpeto o interrompe
nightmare-gathers-silent = { $name } reúne forças
nightmare-burdened = { $line } · { $first }
nightmare-burdened-twice = { $line } · { $first } · { $second }
burden-0 = Blindado
burden-1 = Inquieto
burden-2 = Faminto
burden-3 = Pesado
burden-4 = Vingativo

depth = Profundidade { $depth }
depth-boss = Profundidade { $depth } · Pesadelo
reverie = Devaneio { $amount }
lucidity = Lucidez { $amount }
level = Nv { $level }
hit-points = { $hp } / { $max }
bond = Laço · { $cost }
bond-rank = Laço { $rank }
surge = Ímpeto
surge-charging = Ímpeto { $percent }%
awaken = Despertar +{ $amount }
awaken-locked = Despertar após a profundidade { $depth }
memories = Lembranças { $found }/{ $total }
continue = Continuar
cancel = Ainda não
page-count = { $at } / { $total }

settings = Ajustes
settings-keys = Tab e Enter alcançam todos os botões. De 1 a 4 se estreita um laço, B decide quem os estreita, Space libera o Ímpeto, T atende quem espera, M abre as lembranças, J o livro, O estes ajustes, L os idiomas, R conta como as coisas estão e F11 preenche a tela.
settings-gamepad = Controle: o direcional analógico esquerdo ou a cruz vai de botão em botão. Dos quatro botões da direita, o de baixo aperta, o da direita volta, o da esquerda libera o Ímpeto e o de cima abre o livro. O analógico direito rola uma página longa, Start abre estes ajustes e Select atende quem espera.
setting-bonds = Laços · { $value }
bonds-themselves = se estreitam sozinhos
bonds-by-hand = só à mão
setting-awakening = Despertar · { $value }
awakening-first = à mão, da primeira vez
awakening-by-hand = só à mão
awakening-itself = após { $hours } h sem avançar
setting-language = Idioma · { $value }
setting-language-system = Idioma · { $value }, como o sistema
languages-title = Idioma
language-system = Como o sistema · { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· tradução por IA
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· em uso
    }
language-one = { $name }{ $ai ->
        [0] {""}
       *[other] { " " }· tradução por IA
    }{ $chosen ->
        [0] {""}
       *[other] { " " }· em uso
    }
setting-music = Música · { $percent ->
        [0] não
       *[other] { $percent }%
    }
setting-effects = Efeitos · { $percent ->
        [0] não
       *[other] { $percent }%
    }
setting-text-size = Tamanho do texto · { $percent }%
setting-motion = Movimento · { $value }
motion-full = completo
motion-calm = calmo
setting-talk = Conversa · { $value }
talk-on = quando quiserem
talk-off = nunca
setting-news = Avisos · { $value }
news-on = em voz alta
news-off = em silêncio
news-depth = Profundidade { $depth }.
news-nightmare = Um Pesadelo: { $name }.
news-nightmare-beaten = O Pesadelo foi vencido.
news-fell = Os quatro caíram.
news-memory = Uma lembrança voltou: { $title }.
news-keepsake = Uma relíquia foi encontrada.
news-awoke = O sonhador despertou: Lucidez +{ $amount }.
news-hero = { $name }: { $health }.
health-well = bem
health-hurt = com ferimentos
health-badly = com ferimentos graves
health-fallen = fora de combate
setting-screen = Tela · { $value }
screen-window = janela
screen-full = cheia
save-copy = Copiar jogo
save-paste = Colar jogo
copy-title = Para levar
copy-done = O jogo salvo está na área de transferência, como uma única linha longa de texto. Guarde-o numa nota ou mande-o para si mesmo. Para continuar em outro navegador ou em outro computador, copie o texto lá e escolha Colar jogo nos ajustes.
copy-failed = Não foi possível usar a área de transferência, então nada foi copiado.
paste-title = Continuar com o outro sonho?
paste-pasted = O colado: profundidade { $depth }, lembranças { $memories }, despertares { $awakenings }.
paste-ours = Este: profundidade { $depth }, lembranças { $memories }, despertares { $awakenings }.
paste-hint = O sonho colado toma o lugar deste. Este fica guardado ao lado do jogo salvo, com outro nome.
paste-replace = Seguir com ele
paste-refused = Este sonho fica
paste-nothing = Não há nenhum jogo salvo na área de transferência, ou o jogo não pôde olhar. Copie um antes e aceite se o navegador perguntar.
paste-damaged = O texto está danificado ou é só uma parte de um jogo salvo. Copie de novo, inteiro.
paste-newer = O jogo salvo vem de uma versão mais nova do jogo. Atualize esta antes.
version = Versão { $number }

intro-title = Você está dormindo
intro-text = Você não se lembra de ter se deitado. Quatro figuras esperam no escuro, e todas têm o seu rosto. “Para baixo”, diz a mais corajosa. “O que perdemos está mais embaixo.”
intro-hint = Elas lutam, afundam e estreitam seus laços com Devaneio por conta própria, mesmo quando você não está. Estreite um você mesmo quando quiser, e aperte Ímpeto quando estiver cheio.

notice-title = Sobre o seu jogo salvo
notice-not-saving = O jogo não consegue salvar agora, então seu progresso pode se perder ao fechá-lo.
notice-set-aside = Não foi possível ler o seu jogo salvo. Ele continua na pasta de jogos salvos com outro nome, e um novo jogo começou.
notice-set-aside-browser = Não foi possível ler o seu jogo salvo. Este navegador ainda o guarda com outro nome, e um novo jogo começou.
notice-already-open = O jogo já está aberto em outra janela. Nada do que você fizer nesta será salvo.

journal-title = Enquanto você esteve fora
journal-time = O sonho continuou por { $hours ->
        [0] {""}
        [one] { $hours } hora e{" "}
       *[other] { $hours } horas e{" "}
    }{ $minutes ->
        [one] { $minutes } minuto.
       *[other] { $minutes } minutos.
    }
journal-awakenings = { $count ->
        [one] O sonhador despertou uma vez e voltou a dormir. Lucidez +{ $lucidity }
       *[other] O sonhador despertou { $count } vezes e voltou a dormir. Lucidez +{ $lucidity }
    }
journal-depth = Da profundidade { $from } à profundidade { $to }.
journal-victories = { $count ->
        [one] { $count } bando de sombras descansa em paz.
       *[other] { $count } bandos de sombras descansam em paz.
    }
journal-falls = { $count ->
        [0] O grupo nunca caiu.
        [one] O grupo caiu uma vez e se levantou de novo.
       *[other] O grupo caiu { $count } vezes e se levantou de novo.
    }
journal-gains = Devaneio +{ $reverie } · Níveis +{ $levels }
journal-bonds = { $count ->
        [one] Um laço ficou mais estreito.
       *[other] Os laços se estreitaram { $count } vezes.
    }
journal-keepsakes = { $count ->
        [one] Uma relíquia foi encontrada.
       *[other] { $count } relíquias foram encontradas.
    }

keepsakes-title = Relíquias · { $hero }
keepsakes-hint = Cada um pode usar uma. Os Pesadelos sempre deixam uma para trás. Ao despertar, só fica a que está em uso.
keepsakes-worn = Em uso
keepsakes-bag = Na bolsa · { $count }/{ $most }
keepsake-none = +
keepsake-let-go = Largar · { $amount }
keepsake-0 = Relógio { $rarity } · age { $percent }% mais rápido
keepsake-1 = Caixa de música { $rarity } · artes +{ $percent }%
keepsake-2 = Carta { $rarity } · cura { $percent }% por turno
keepsake-3 = Lanterna { $rarity } · Ímpeto +{ $percent }%
keepsake-4 = Moeda { $rarity } · Devaneio +{ $percent }%
rarity-0 = desbotada
rarity-1 = nítida
rarity-2 = vívida

book = Livro
book-foes = Inimigos
book-rested = em paz { $count }
book-nightmare = em paz { $count } · artes quebradas { $broken }
burdens-title = Fardos
burdens-hint = A partir da profundidade 110 cada Pesadelo carrega um, e a partir da 160, dois.
burden-0-does = { $name } · sofre um terço a menos, exceto de um Ímpeto
burden-1-does = { $name } · reúne forças para sua arte com mais frequência
burden-2-does = { $name } · se cura com o que golpeia
burden-3-does = { $name } · quem ele atinge perde tempo
burden-4-does = { $name } · golpeia mais forte quanto menos vida tem
book-finds = Relíquias
book-found = { $rarity } · { $count }
find-0 = Relógio
find-1 = Caixa de música
find-2 = Carta
find-3 = Lanterna
find-4 = Moeda
book-goals = Metas
goal-progress = { $done } / { $goal }
goal-reached = cumprida
awoke = O sonhador despertou e dorme de novo · Lucidez +{ $lucidity }
goal-told = Meta cumprida · { $goal }
goals-told = { $count } metas cumpridas · estão no livro
goal-0 = Vencer a profundidade { $goal }
goal-1 = Vencer a profundidade { $goal }
goal-2 = Vencer a profundidade { $goal }
goal-3 = Despertar { $goal } vezes
goal-4 = Despertar { $goal } vezes
goal-5 = Encontrar todas as { $goal } lembranças
goal-6 = Acordar de vez
goal-7 = Quebrar com um Ímpeto a arte de cada Pesadelo
goal-8 = Dar descanso a cem inimigos de cada tipo
goal-9 = Dar descanso a { $goal } Pesadelos
goal-10 = Encontrar todas as relíquias: desbotadas, nítidas e vívidas
goal-11 = Aprender todas as lições até o fim
goal-12 = Vencer a profundidade { $goal }
goal-13 = Vencer a profundidade { $goal }
goal-14 = Vencer a profundidade { $goal }
goal-15 = Despertar { $goal } vezes
goal-16 = Dar descanso a { $goal } Pesadelos
goal-17 = Dar descanso a um Pesadelo com cada um dos { $goal } fardos

meeting-waits = { $name } espera · { $secs } s
meeting-answer = { $answer } · { $gift }
meeting-told = { $name } · { $gift }
meeting-went-by = { $name } passou · { $gift }
gift-reverie = Devaneio +{ $amount }
gift-surge = o Ímpeto está cheio
gift-health = todos se recuperam
gift-keepsake = uma relíquia
gift-dare = uma luta mais dura por Devaneio +{ $amount }
book-meetings = Encontros
book-met = { $first } { $firsts } · { $second } { $seconds } · passou { $none }
meeting-0 = A criança sem sombra
meeting-0-text = Uma criança procura sua sombra. Ela correu na frente, diz a criança, e não quis esperar.
meeting-0-0 = Procurar junto
meeting-0-1 = Emprestar a sua
meeting-1 = O trem noturno
meeting-1-text = Um trem está parado aqui, sem trilhos. As portas estão abertas, e há uma luz acesa lá dentro.
meeting-1-0 = Descansar num banco
meeting-1-1 = Levar o que ficou para trás
meeting-2 = A bilheteria
meeting-2-text = Uma bilheteria está debaixo d’água. O bilheteiro acena para você se aproximar.
meeting-2-0 = Só ida, por favor
meeting-2-1 = Pedir achados e perdidos
meeting-3 = O pescador
meeting-3-text = Alguém pesca lá de baixo. A linha sobe até a superfície.
meeting-3-0 = Puxar junto
meeting-3-1 = Comprar o peixe
meeting-4 = O livro atrasado
meeting-4-text = Um livro está aberto numa página sobre você. A devolução está muito atrasada.
meeting-4-0 = Continuar lendo
meeting-4-1 = Devolvê-lo
meeting-5 = A luminária de leitura
meeting-5-text = Uma luminária ainda está acesa. Alguém devia ter a intenção de voltar.
meeting-5-0 = Sentar sob a sua luz
meeting-5-1 = Levar a luz junto
meeting-6 = O relógio parado
meeting-6-text = Ele pede que lhe deem corda. Não diz para quê.
meeting-6-0 = Dar corda
meeting-6-1 = Deixá-lo em paz
meeting-7 = O jardineiro
meeting-7-text = O jardineiro colhe peras de latão. Uma delas faz tique-taque.
meeting-7-0 = Provar aquela
meeting-7-1 = Levar o cesto
meeting-8 = O barco dobrado
meeting-8-text = Um barco de papel com lugar para quatro. A tinta nele ainda não secou.
meeting-8-0 = Subir a bordo
meeting-8-1 = Desdobrá-lo
meeting-9 = O escrevente
meeting-9-text = Alguém escreve as cartas que ninguém envia.
meeting-9-0 = Ditar uma
meeting-9-1 = Rasgar uma
meeting-10 = O adormecido
meeting-10-text = Dorme aqui alguém que se parece com você.
meeting-10-0 = Velar
meeting-10-1 = Sussurrar um nome
meeting-11 = A cadeira vazia
meeting-11-text = Uma cadeira está ao lado de uma cama vazia. Ainda está morna.
meeting-11-0 = Sentar
meeting-11-1 = Olhar embaixo

lessons-title = Lições
lessons-hint = O que se aprende fica através de todos os despertares. A Lucidez gasta aqui continua deixando o grupo mais forte.
lessons-left = Lucidez para gastar · { $left } de { $all }
lesson-0 = { $hero } { $rank }/{ $ranks } · sofre { $effect }% menos dano · { $price ->
        [0] aprendida
       *[other] { $price } de Lucidez
    }
lesson-1 = { $hero } { $rank }/{ $ranks } · arte +{ $effect }% para cada inimigo que atinge · { $price ->
        [0] aprendida
       *[other] { $price } de Lucidez
    }
lesson-2 = { $hero } { $rank }/{ $ranks } · a arte reergue os caídos com { $effect }% de vida · { $price ->
        [0] aprendida
       *[other] { $price } de Lucidez
    }
lesson-3 = { $hero } { $rank }/{ $ranks } · +{ $effect }% de chance de acertar em cheio · { $price ->
        [0] aprendida
       *[other] { $price } de Lucidez
    }
lesson-4 = Todos { $rank }/{ $ranks } · um novo sono começa { $effect } profundidades mais abaixo · { $price ->
        [0] aprendida
       *[other] { $price } de Lucidez
    }

arts-hint = Cada um pode aprender uma segunda arte, para outro tipo de luta. Aperte de novo para voltar à primeira.
art-0 = { $hero } · Firmeza: um golpe mais leve, e a vida volta · { $state }
art-1 = { $hero } · Lança: tudo no inimigo mais forte · { $state }
art-2 = { $hero } · Brasa: queima todos os inimigos e cura o mais ferido · { $state }
art-3 = { $hero } · Travessura: um arranhão em cada inimigo, e a multidão perde tempo · { $state }
art-price = { $price } de Lucidez
art-used = em uso
art-rests = em repouso

awaken-title = Abrir os olhos?
awaken-text = Por um instante você verá o quarto. Depois o sono o leva de volta à superfície: profundidade, níveis, laços, Devaneio e a bolsa se perdem. Suas lembranças e o que vocês usam ficam, e você ganha { $amount } de Lucidez.
awaken-hint = Cada ponto de Lucidez deixa o grupo 10% mais forte, e tudo o que ganham também.
awaken-lesson = Será o bastante para aprender algo: aperte Lucidez, no alto, quando estiver dormindo de novo.

vows-held = Votos ·{ $silence ->
        [0] {""}
       *[other] {" "}Silêncio
    }{ $solitude ->
        [0] {""}
       *[other] {" "}Solidão
    }{ $dread ->
        [0] {""}
       *[other] {" "}Pavor
    }{ $haste ->
        [0] {""}
       *[other] {" "}Pressa
    }
vows-hint = Votos para o próximo sono. Cada um que você cumprir traz essa Lucidez a mais no fim. Com cada um, os inimigos também perdem a paciência mais cedo.
vow-0 = Silêncio +{ $gain }% · o Ímpeto não enche · { $taken ->
        [0] não feito
       *[other] feito
    }{ $depth ->
        [0] {""}
       *[other] {" "}· cumprido até a profundidade { $depth }
    }
vow-1 = Solidão +{ $gain }% · o que vocês usam não faz nada · { $taken ->
        [0] não feito
       *[other] feito
    }{ $depth ->
        [0] {""}
       *[other] {" "}· cumprido até a profundidade { $depth }
    }
vow-2 = Pavor +{ $gain }% · os inimigos golpeiam 60% mais forte · { $taken ->
        [0] não feito
       *[other] feito
    }{ $depth ->
        [0] {""}
       *[other] {" "}· cumprido até a profundidade { $depth }
    }
vow-3 = Pressa +{ $gain }% · os inimigos agem 40% mais rápido · { $taken ->
        [0] não feito
       *[other] feito
    }{ $depth ->
        [0] {""}
       *[other] {" "}· cumprido até a profundidade { $depth }
    }
surge-silent = Silêncio

wake = Acordar
wake-again = O final
wake-title = Acordar de vez?
wake-text = A porta nunca esteve trancada. Atrás dela há um quarto, e alguém que espera ali há muito tempo.
wake-hint = Nada do sonho se perde. Ele continua onde você o deixar, e o final pode ser lido de novo.
ending-0-title = O Quarto
ending-0-text = A lua é uma lâmpada, e a lâmpada é só uma lâmpada. Há uma rachadura no teto, com a forma de um rio. Você nunca viu nada tão bonito. Sua mão pesa como uma casa. Você move um dedo.
ending-1-title = A Última Página
ending-1-text = Ela está de pé ao lado de uma cadeira caída, com uma carta na mão, no meio da história do terrível gato do vizinho. “Você terminou”, diz ela. “Você nunca termina.” Você quer dizer que sente muito. O que sai é a canção.
ending-2-title = A Piada
ending-2-text = Mais tarde há tempo para tudo: a chuva, a estrada, o banco vazio. Nunca houve nada a perdoar, diz ela, e então perdoa você mesmo assim. Ela ainda se lembra da piada. Não era boa. Vocês dois riem até uma enfermeira vir ver o que houve.
ending-3-title = A Luz
ending-3-text = À noite você dorme como todo mundo. De vez em quando quatro figuras esperam ali, e todas têm o seu rosto. Elas deixaram a luz acesa. “Mais para baixo?”, pergunta a mais corajosa. Desta vez você sabe o caminho de volta.
sleep-title = Este Sono
sleep-time = Você dormiu por { $hours ->
        [0] {""}
        [one] { $hours } hora e{" "}
       *[other] { $hours } horas e{" "}
    }{ $minutes ->
        [one] { $minutes } minuto.
       *[other] { $minutes } minutos.
    }
sleep-depth = Você afundou até a profundidade { $depth }.
sleep-awakenings = { $count ->
        [0] Você nunca abriu os olhos pelo caminho.
        [one] Você abriu os olhos uma vez pelo caminho.
       *[other] Você abriu os olhos { $count } vezes pelo caminho.
    }
credits-title = Sono Eterno
credits-text = Feito em Rust com o motor Bevy. As letras são LXGW WenKai TC e GB e Klee One, sob a SIL Open Font License. As imagens, os sinos e a canção são feitos pelo próprio jogo.
credits-libraries = As bibliotecas incluídas e suas licenças estão listadas em THIRD-PARTY.html, que acompanha o jogo.
credits-thanks = Obrigado por ficar até o último compasso.

memory-found = Uma lembrança volta
memory-0-title = A Cadeira
memory-0-text = Uma cadeira ao lado de uma cama. Alguém se sentou nela por tanto tempo que a almofada tomou a sua forma. Você conhece aquele casaco no encosto.
memory-1-title = Chuva
memory-1-text = Chuva num para-brisa. Vocês riam de alguma coisa. Você queria lembrar o que era, mais do que qualquer outra coisa.
memory-2-title = A Canção
memory-2-text = Uma voz cantarola os mesmos quatro compassos, sempre parando antes do fim. Você lutou nesse ritmo esse tempo todo.
memory-3-title = Luz Branca
memory-3-text = Não era uma lua. Uma lâmpada no teto, com gente debruçada sobre ela. “Fique com a gente”, disseram, e você desceu em vez disso.
memory-4-title = Quatro Rostos
memory-4-text = Valor, que segurava o volante. Razão, que contava os segundos. Piedade, que estendeu a mão para o outro banco. Capricho, que contou a piada. Todos eram você.
memory-5-title = O Outro Banco
memory-5-text = Estava vazio quando abriram a porta. Ela já tinha saído. Foi ela quem pediu socorro. Ela está bem. Ela está bem.
memory-6-title = Calendário
memory-6-text = Alguém risca os dias em voz alta, para que você saiba. Você ouve o número, e o escuro fica muito quieto.
memory-7-title = Cartas
memory-7-text = Ela lê para você: o tempo, as fofocas, o terrível gato do vizinho. Toda noite ela termina com as mesmas palavras. “Sem pressa. Mas eu estou aqui.”
memory-8-title = A Porta
memory-8-text = No fundo do sono não há monstro, só uma porta, e é você quem se apoia nela. Você tinha medo de que ela não o perdoasse.
memory-9-title = O Último Compasso
memory-9-text = A canção de novo. Desta vez ela não para. Você cantarola o final, e em algum lugar acima de você uma cadeira cai. Você pode acordar agora, quando quiser. O sonho vai deixar a luz acesa.

# O que os quatro dizem uns aos outros, e às vezes o que outro responde.
talk-0 = Alguém ficou sentado naquela cadeira por muito tempo.
talk-0-answer = O bastante para afundar a almofada. Estou tentando não contar.
talk-1 = Estávamos rindo. Espero que tenha sido algo que eu disse.
talk-1-answer = Geralmente é.
talk-2 = Então é por isso que eu sempre ataco no quarto compasso.
talk-2-answer = E por isso que você nunca termina nada.
talk-3 = Nunca foi uma lua. Ela não se move. Eu devia ter notado.
talk-3-answer = Você notou. Só não nos contou.
talk-4 = Eu segurava o volante.
talk-4-answer = Todos nós.
talk-5 = Ela está bem. Deixa eu dizer mais uma vez. Ela está bem.
talk-5-answer = Diga quantas vezes quiser.
talk-6 = Ouvi o número. Contei de novo. Está certo.
talk-6-answer = Então não vamos somar mais dias do que o necessário.
talk-7 = Quero conhecer esse gato.
talk-7-answer = Pelo que dizem, ele é terrível.
talk-8 = Fiquei apoiado naquela porta esse tempo todo. Achei que a estava guardando.
talk-8-answer = Você estava cansado. Já pode se afastar.
talk-9 = Então é assim que termina. Gostei.
talk-9-answer = Quando você estiver pronto.
talk-10 = A água só chega aos joelhos. Continuem.
talk-11 = Se isto é a parte rasa, onde está o resto da piscina?
talk-11-answer = Embaixo de nós. Toda ela.
talk-12 = Está tão calmo aqui. Dá até vontade de dormir.
talk-12-answer = Boa essa.
talk-13 = Todos os livros daqui estão abertos na mesma página.
talk-13-answer = É uma página boa?
talk-14 = A tinta escorreu. Alguém chorou aqui, ou é só o mar.
talk-15 = Silêncio, por favor. Isto é uma biblioteca.
talk-15-answer = Foram eles que começaram.
talk-16 = As maçãs fazem tique-taque. Parei de perguntar por quê.
talk-17 = Comi uma das maçãs. Agora estou sempre quatro minutos adiantado.
talk-18 = Quem dá corda em tudo isto?
talk-18-answer = Eu esperava que você não perguntasse.
talk-19 = Tantas páginas, e ninguém nunca enviou nenhuma.
talk-20 = Um corte de papel. Não ria.
talk-20-answer = Não estou rindo. Estou dobrando um barco.
talk-21 = Se a gente dobra, flutua. Se a gente lê, afunda.
talk-22 = Continuem falando, ou este lugar vai esquecer que estamos aqui.
talk-23 = …
talk-23-answer = Você nunca ficou calado por tanto tempo.
talk-24 = Consigo ouvir meu próprio coração. Ele marca o compasso.
talk-25 = De pé. Aquilo foi só um ensaio.
talk-26 = Estão todos aqui ainda? Então não foi tão ruim.
talk-27 = Agora sabemos algo que não sabíamos antes.
talk-28 = Foi de propósito.
talk-28-answer = Nós quatro?
talk-29 = Estamos de volta ao topo, e mesmo assim um pouco mais lúcidos.
talk-30 = Espera, essa parte eu conheço. A gente desce, né?
talk-30-answer = Desce.
talk-31 = Você quase acordou. Tudo bem. Vamos esperar com você.
talk-32 = Este de novo. Não aprendeu nada. Nós aprendemos.
talk-33 = Ele se lembra de nós. Olha como se posiciona.
talk-34 = Ah, olá. Sentiu nossa falta?
talk-35 = Fiquem atrás de mim.
talk-35-answer = Ninguém nunca ficou atrás de você.
talk-36 = Contei os degraus. Há mais deles do que da última vez.
talk-37 = Se você estiver cansado, podemos carregá-lo por um tempo.
talk-38 = Você acha que o sonho continua quando ninguém está olhando?
talk-38-answer = Continua. Eu contei.
talk-39 = Quando acordarmos, serei o primeiro a pedir desculpas.
talk-39-answer = Vamos pedir juntos.
