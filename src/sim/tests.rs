use super::*;

#[test]
fn journals_in_a_row_add_up_in_every_field() {
    let first = Journal {
        secs: 1.0,
        from_depth: 2,
        to_depth: 3,
        victories: 4,
        falls: 5,
        levels: 6,
        bonds: 7,
        reverie: 8.0,
        memories: 9,
        keepsakes: 10,
        awakenings: 11,
        lucidity: 12,
    };
    let later = Journal {
        secs: 100.0,
        from_depth: 3,
        to_depth: 300,
        victories: 400,
        falls: 500,
        levels: 600,
        bonds: 700,
        reverie: 800.0,
        memories: 900,
        keepsakes: 1000,
        awakenings: 1100,
        lucidity: 1200,
    };
    let mut told = first;
    told.extend(&later);
    let whole = Journal {
        secs: 101.0,
        from_depth: 2,
        to_depth: 300,
        victories: 404,
        falls: 505,
        levels: 606,
        bonds: 707,
        reverie: 808.0,
        memories: 909,
        keepsakes: 1010,
        awakenings: 1111,
        lucidity: 1212,
    };
    assert_eq!(told, whole);
}

/// Spends reverie the way a simple player would: always the cheapest bond.
fn spend(game: &mut Game) {
    loop {
        let hero = (0..HEROES).min_by(|&a, &b| game.bond_cost(a).total_cmp(&game.bond_cost(b))).unwrap();
        if !game.deepen_bond(hero) {
            break;
        }
    }
    // And wears the strongest keepsakes, whatever they do.
    for hero in 0..HEROES {
        let Some(&best) = game.bag.first() else { return };
        if game.worn[hero].is_none_or(|k| k.strength() < best.strength()) {
            game.wear(hero, best);
        }
    }
}

fn play(game: &mut Game, minutes: u32) {
    for _ in 0..minutes {
        game.fast_forward(60.0);
        spend(game);
    }
}

#[test]
fn time_away_equals_time_watched() {
    let mut away = Game::new(7);
    let mut watched = away.clone();
    away.fast_forward(3600.0);
    let mut events = Vec::new();
    // 1/64 s is exact in binary, so no rounding hides a difference.
    for _ in 0..3600 * 64 {
        watched.advance(1.0 / 64.0, &mut events);
    }
    assert_eq!(away.depth, watched.depth);
    assert!(away.found > 0);
    assert_eq!((&away.bag, away.found), (&watched.bag, watched.found));
    assert!(away.victories.abs_diff(watched.victories) <= 1);
    assert!(away.victories > 50);
}

#[test]
fn journal_matches_what_changed() {
    let mut game = Game::new(3);
    game.tends_bonds = false;
    let journal = game.fast_forward(1800.0);
    assert_eq!(journal.from_depth, 1);
    assert_eq!(journal.to_depth, game.depth);
    assert_eq!((journal.reverie, journal.bonds), (game.reverie, 0));
    assert_eq!(journal.victories, game.victories);
    assert_eq!(journal.keepsakes, game.found);
    assert_eq!(journal.levels, game.total_levels() - HEROES as u32);
}

#[test]
fn the_journal_counts_reverie_that_was_spent() {
    let mut game = Game::new(3);
    let journal = game.fast_forward(1800.0);
    assert_eq!(journal.bonds, game.heroes.iter().map(|h| h.bond).sum::<u32>());
    assert!(journal.bonds > 8);
    let spent: f64 = game.heroes.iter().flat_map(|h| 0..h.bond).map(bond_price).sum();
    assert_eq!(journal.reverie, game.reverie + spent);
    // Nothing is left that the cheapest bond could take.
    assert!((0..HEROES).all(|h| game.reverie < game.bond_cost(h)));
}

#[test]
fn a_day_away_gets_as_far_as_a_day_of_spending() {
    for seed in [1, 99, 12345] {
        let mut start = Game::new(seed);
        play(&mut start, 120);
        let day = |tends: bool, by_hand: bool| {
            let mut game = start.clone();
            game.tends_bonds = tends;
            if by_hand {
                play(&mut game, 24 * 60)
            } else {
                game.fast_forward(24.0 * 3600.0);
            }
            game.cleared
        };
        let (own, hand, none) = (day(true, false), day(false, true), day(false, false));
        assert!(own > none && own + DEPTHS_PER_STRATUM >= hand, "seed {seed}: {own}, {hand}, {none}");
    }
}

#[test]
fn time_away_is_capped_and_never_negative() {
    let mut game = Game::new(3);
    assert_eq!(game.clone().fast_forward(1e12).secs, MAX_AWAY_SECS);
    let before = game.clone();
    assert_eq!(game.fast_forward(-50.0).secs, 0.0);
    assert_eq!(game, before);
}

#[test]
fn pacing_holds() {
    for seed in [1, 99, 12345] {
        let mut game = Game::new(seed);
        play(&mut game, 15);
        assert!(game.cleared >= 10, "seed {seed}: first boss stands after 15 min at {}", game.cleared);
        play(&mut game, 105);
        assert!(game.cleared >= AWAKEN_DEPTH, "seed {seed}: no awakening after 2 h at {}", game.cleared);
        play(&mut game, 22 * 60);
        assert!(game.cleared < 100, "seed {seed}: the story is over in a day");
    }
}

#[test]
fn awakening_makes_the_next_sleep_faster() {
    let mut game = Game::new(5);
    play(&mut game, 180);
    let first = game.cleared;
    let memories = game.memories;
    let gain = game.awaken_gain();
    assert!(gain > 0);
    assert!(game.awaken());
    assert_eq!((game.depth, game.lucidity, game.memories), (1, gain, memories));
    assert_eq!(game.reverie, 0.0);
    play(&mut game, 180);
    assert!(game.cleared > first, "{} <= {first}", game.cleared);
}

fn keepsake(kind: u32, depth: u32) -> Keepsake {
    Keepsake { kind, rarity: 1, depth }
}

/// A game in a fight that lasts, so that what one action does can be compared.
fn long_fight() -> Game {
    let mut game = Game::new(4);
    while game.phase != Phase::Fighting {
        game.advance(TICK, &mut Vec::new());
    }
    for foe in &mut game.foes {
        // The kind without a habit, so that only what is tested makes a difference.
        foe.kind = FOES.iter().position(|f| f.habit == Habit::Flits).unwrap() as u32;
        (foe.hp, foe.max_hp, foe.atk) = (1e9, 1e9, 0.0);
    }
    game
}

/// A fight with one lasting foe of a kind, after a few actions by everyone.
fn fight_with(kind: u32, others: u32) -> (Game, Vec<Event>) {
    let mut game = long_fight();
    let foe = Foe { kind, hp: 5e8, atk: 0.01, speed: 0.5, gauge: 0.0, actions: 0, ..game.foes[0].clone() };
    game.foes = vec![foe; 1 + others as usize];
    let mut events = Vec::new();
    game.advance(30.0, &mut events);
    (game, events)
}

#[test]
fn each_kind_of_foe_fights_in_its_own_way() {
    let kind = |habit: Habit| FOES.iter().position(|f| f.habit == habit).unwrap() as u32;
    let shell = |power: f64| {
        let mut game = long_fight();
        game.foes.truncate(1);
        game.foes[0].kind = kind(Habit::Shell);
        let mut events = Vec::new();
        game.hurt_foe(0, power, false, &mut events);
        (
            (game.foes[0].max_hp - game.foes[0].hp) / power,
            events.contains(&Event::Glanced { unit: Unit::Foe(0) }),
        )
    };
    // The dice add or take a tenth at most.
    let ((small, glanced), (heavy, through)) = (shell(1e7), shell(3e8));
    assert!(small < 0.78 && glanced, "{small}");
    assert!(heavy > 1.07 && !through, "{heavy}");

    let (plain, _) = fight_with(kind(Habit::Slows), 0);
    let (winding, _) = fight_with(kind(Habit::Winds), 0);
    assert!(winding.foes[0].actions > plain.foes[0].actions);
    let fresh = Foe { actions: 0, ..winding.foes[0].clone() };
    assert!(fresh.pace() < fresh.speed && winding.foes[0].pace() > fresh.speed);

    let mended = |kind: u32| {
        let healed = |e: &&Event| matches!(e, Event::Healed { unit: Unit::Foe(_), .. });
        fight_with(kind, 1).1.iter().filter(healed).count()
    };
    assert!(mended(kind(Habit::Mends)) > 0 && mended(kind(Habit::Flits)) == 0);

    let gauge = |kind: u32| {
        let mut game = long_fight();
        game.foes.truncate(1);
        game.foes[0].kind = kind;
        for hero in &mut game.heroes {
            hero.gauge = 0.9;
        }
        game.foe_acts(0, &mut Vec::new());
        game.heroes.iter().map(|h| h.gauge).sum::<f64>()
    };
    assert!((gauge(kind(Habit::Slows)) - 3.35).abs() < 1e-9);
    assert!((gauge(kind(Habit::Winds)) - 3.6).abs() < 1e-9);

    let hardest = FOES.iter().map(|f| f.speed).fold(0.0, f64::max);
    assert_eq!(FOES[kind(Habit::Flits) as usize].speed, hardest);
    assert!(FOES.iter().all(|f| f.hp >= FOES[kind(Habit::Flits) as usize].hp));
}

/// A fight with the Nightmare of a stratum, whose next action is its art.
fn before_the_art(stratum: u32) -> Game {
    let mut game = long_fight();
    game.depth = (stratum + 1) * DEPTHS_PER_STRATUM;
    game.best_depth = game.depth;
    let foe = game.foes[0].clone();
    game.foes = vec![Foe { kind: FOE_KINDS, boss: true, hp: 5e8, atk: 10.0, actions: 2, ..foe }];
    for hero in &mut game.heroes {
        hero.gauge = 0.5;
    }
    game.surge = 1.0;
    game
}

#[test]
fn each_nightmare_has_its_own_art() {
    let struck = |events: &[Event]| {
        events.iter().filter(|e| matches!(e, Event::Hurt { unit: Unit::Hero(_), .. })).count()
    };
    for stratum in 0..STRATA {
        let mut game = before_the_art(stratum);
        assert_eq!(game.stratum(), stratum);
        assert!(game.gathers(&game.foes[0]));
        let before = game.clone();
        let mut events = Vec::new();
        game.foe_acts(0, &mut events);
        let target = (stratum == 2).then_some(Unit::Hero(VALOR));
        assert!(events.contains(&Event::Act { unit: Unit::Foe(0), deed: Deed::Art, target }));
        assert!(!game.gathers(&game.foes[0]), "it has to gather again");
        assert_eq!(struck(&events), if stratum == 2 { 1 } else { HEROES }, "stratum {stratum}");
        assert_eq!(game.heroes.iter().all(|h| h.gauge == 0.0), stratum == 1, "stratum {stratum}");
        assert_eq!(game.foes[0].hp > before.foes[0].hp, stratum == 3, "stratum {stratum}");
        assert_eq!(game.surge < 1.0, stratum == 4, "stratum {stratum}");
        if stratum == 2 {
            // Valor has the most health.
            assert!(game.heroes[VALOR].hp < before.heroes[VALOR].hp - 2.0 * 10.0);
        }
    }
}

/// A game in which this one waits.
fn meeting(kind: usize) -> Game {
    let mut game = long_fight();
    game.depth = 10 * ENCOUNTERED[kind].stratum.unwrap_or(0) + 5;
    game.best_depth = game.depth;
    game.meeting = Some(Meeting { kind: kind as u32, left: MEETING_SECS });
    game
}

#[test]
fn somebody_waits_now_and_then_and_goes_by() {
    let mut game = Game::new(3);
    let mut events = Vec::new();
    game.tends_bonds = false;
    let (mut met, mut last, mut gap, mut paid) = (0, None, f64::INFINITY, 0.0);
    for tick in 0..(8 * 3600 * 10) {
        let before = game.meeting;
        let (victories, reverie) = (game.victories, game.reverie);
        // They go by before anybody acts, and so before the depth can change.
        let worth = game.worth_of_fights(WENT_BY);
        events.clear();
        game.tick(&mut events);
        let now = f64::from(tick) * TICK;
        match (before, game.meeting) {
            (None, Some(new)) => {
                let place = ENCOUNTERED[new.kind as usize].stratum;
                assert!(place.is_none_or(|stratum| stratum == game.stratum()));
                assert!(matches!(game.phase, Phase::Sinking(_)) || game.phase == Phase::Fighting);
                gap = last.map_or(gap, |last: f64| gap.min(now - last));
                last = Some(now);
                met += 1;
            }
            (Some(old), None) => {
                assert!(old.left <= TICK + 1e-9, "it had {} s left", old.left);
                // Nothing else pays on such a tick, if nothing was won on it.
                if game.victories == victories {
                    assert!((game.reverie - reverie - worth).abs() < 1e-6 && worth > 0.0);
                    paid += worth;
                }
                assert!(events.contains(&Event::Met { kind: old.kind, gift: None, reverie: worth }));
            }
            _ => {}
        }
        assert!(game.is_sound());
    }
    assert!(paid > 10.0, "they left a little, {paid} in all");
    // One in about ten minutes.
    assert!((35..=50).contains(&met) && gap >= MEETING_EVERY, "{met} in eight hours, {gap} s apart");
    assert_eq!(game.tally.meetings.iter().map(|m| m[0] + m[1]).sum::<u64>(), 0);
    let went_by: u64 = game.tally.meetings.iter().map(|m| m[2]).sum();
    assert_eq!(went_by + u64::from(game.meeting.is_some()), met);
}

#[test]
fn each_answer_brings_what_it_says() {
    for kind in 0..MEETINGS {
        let gifts = Game::gifts(kind as u32);
        assert_ne!(gifts[0], gifts[1], "{kind} has nothing to decide");
        for (answer, gift) in gifts.into_iter().enumerate() {
            let mut game = meeting(kind);
            for hero in &mut game.heroes {
                hero.hp = 1.0;
            }
            let before = game.clone();
            let worth = game.gift_worth(gift);
            let mut events = Vec::new();
            assert!(game.answer(answer, &mut events) && !game.answer(answer, &mut events));
            assert!(events.contains(&Event::Met { kind: kind as u32, gift: Some(gift), reverie: worth }));
            assert_eq!(game.tally.meetings[kind][answer], 1);
            assert!(game.until_meeting >= MEETING_EVERY && game.is_sound());
            let got = [
                game.reverie == before.reverie + worth && worth > 0.0,
                game.surge == 1.0,
                (0..HEROES).all(|h| game.heroes[h].hp >= game.max_hp(h) * 0.5),
                game.found == before.found + 1 && game.bag.len() == before.bag.len() + 1,
                game.dare == Dare::Ahead,
            ];
            let wanted = [Gift::Reverie, Gift::Surge, Gift::Health, Gift::Keepsake, Gift::Dare];
            assert_eq!(got, wanted.map(|w| w == gift), "{kind}: {gift:?}");
        }
    }
    assert!(!Game::new(1).answer(0, &mut Vec::new()), "nobody waits");
}

#[test]
fn a_dare_is_one_harder_fight_that_pays() {
    let start = |dare, depth| {
        let mut game = Game::new(6);
        (game.depth, game.best_depth, game.dare) = (depth, depth, dare);
        game.tends_bonds = false;
        game.encounter(&mut Vec::new());
        game
    };
    let (plain, mut dared) = (start(Dare::None, 15), start(Dare::Ahead, 15));
    assert!((dared.foes[0].max_hp / plain.foes[0].max_hp - DARE.0).abs() < 1e-9);
    assert!((dared.foes[0].atk / plain.foes[0].atk - DARE.1).abs() < 1e-9);
    let win = |mut game: Game| {
        game.foes.iter_mut().for_each(|foe| foe.hp = 0.0);
        game.settle(&mut Vec::new());
        game
    };
    let (won, worth) = (win(dared.clone()), dared.gift_worth(Gift::Dare));
    assert_eq!((won.reverie - win(plain).reverie, won.dare), (worth, Dare::None));

    // Nobody is dared to fight a Nightmare, and a fall ends it.
    assert_eq!(start(Dare::Ahead, 20).dare, Dare::Ahead);
    dared.heroes.iter_mut().for_each(|hero| hero.hp = 0.0);
    assert!(dared.settle(&mut Vec::new()) && dared.dare == Dare::None && dared.reverie == 0.0);
}

#[test]
fn nobody_promises_a_surge_under_the_vow_of_silence() {
    for seed in 1..200 {
        let mut game = Game::new(seed);
        game.depth = 35;
        game.vows[SILENCE] = true;
        (game.until_meeting, game.depth) = (0.0, 1 + 10 * (seed as u32 % 5));
        game.meet(&mut Vec::new());
        let kind = game.meeting.expect("somebody else comes").kind;
        assert!(!Game::gifts(kind).contains(&Gift::Surge));
    }
    // One that waited since before the vow.
    let mut game = meeting(3);
    game.vows[SILENCE] = true;
    assert!(game.answer(0, &mut Vec::new()) && game.surge == 0.0);
    // Whoever promises a Surge does not wait into such a sleep, but others do.
    for (kind, waits) in [(3, false), (0, true)] {
        let mut game = meeting(kind);
        (game.cleared, game.next_vows[SILENCE]) = (AWAKEN_DEPTH, true);
        game.awaken();
        assert!(game.vows[SILENCE] && game.meeting.is_some() == waits, "{kind}");
    }
}

#[test]
fn nightmares_of_the_deep_carry_burdens() {
    let at = |depth| burdens(depth).collect::<Vec<_>>();
    assert!((0..BURDENED).chain([111, 119, 165]).all(|depth| at(depth).is_empty()));
    for depth in (BURDENED..=DEEPEST).step_by(DEPTHS_PER_STRATUM as usize) {
        let carried = at(depth);
        assert_eq!(carried.len(), if depth < BURDENED_TWICE { 1 } else { 2 }, "{depth}");
        assert!(carried.iter().all(|&b| b < BURDENS) && carried.first() != carried.get(1), "{depth}");
        // The same Nightmare comes back with something else.
        assert!(depth < BURDENED_TWICE || carried != at(depth - 50), "{depth}");
    }
    let mut early: Vec<usize> = (0..STRATA).flat_map(|n| at(BURDENED + n * DEPTHS_PER_STRATUM)).collect();
    early.sort_unstable();
    assert_eq!(early, [0, 1, 2, 3, 4], "the first five show them all");
}

/// A Nightmare that has just one burden, and the same with none, in a fight that lasts.
fn with_and_without(burden: usize) -> [Game; 2] {
    let depth = (BURDENED..BURDENED_TWICE).find(|&d| burdens(d).any(|b| b == burden)).unwrap();
    [depth, depth - 50].map(|depth| {
        let mut game = before_the_art(0);
        (game.depth, game.best_depth) = (depth, depth);
        (game.foes[0].actions, game.foes[0].max_hp) = (0, 1e9);
        for hero in &mut game.heroes {
            hero.level = 60;
        }
        for h in 0..HEROES {
            game.heroes[h].hp = game.max_hp(h);
        }
        assert_eq!(burdens(depth).next(), (depth >= BURDENED).then_some(burden));
        game
    })
}

#[test]
fn each_burden_does_its_own_thing() {
    let mut quiet = Vec::new();
    let [a, b] = with_and_without(ARMOURED).map(|mut game| {
        let start = game.foes[0].hp;
        game.hurt_foe(0, 1000.0, false, &mut quiet);
        let blow = start - game.foes[0].hp;
        game.surge = 1.0;
        let start = game.foes[0].hp;
        assert!(game.unleash_surge(&mut quiet));
        (blow, start - game.foes[0].hp)
    });
    assert!((a.0 / b.0 - ARMOUR).abs() < 1e-6 && (a.1 / b.1 - 1.0).abs() < 1e-6, "{a:?} {b:?}");

    let [a, b] = with_and_without(RESTLESS).map(|mut game| {
        let gathers = |game: &Game| game.gathers(&game.foes[0]);
        (0..6)
            .filter(|_| {
                let art = gathers(&game);
                game.foe_acts(0, &mut quiet);
                art
            })
            .count()
    });
    assert_eq!((a, b), (3, 2));

    let [a, b] = with_and_without(HUNGRY).map(|mut game| {
        game.foe_acts(0, &mut quiet);
        game.foes[0].hp - 5e8
    });
    assert!(a > 0.0 && b == 0.0);

    let [a, b] = with_and_without(HEAVY).map(|mut game| {
        game.foe_acts(0, &mut quiet);
        game.heroes.iter().map(|h| h.gauge).sum::<f64>()
    });
    assert!((b - a - WEIGHT).abs() < 1e-9, "one hero was struck: {a} {b}");

    let [a, b] = with_and_without(VENGEFUL).map(|mut game| {
        let whole = |game: &Game| game.heroes.iter().map(|h| h.hp).sum::<f64>();
        let start = whole(&game);
        game.foe_acts(0, &mut quiet);
        start - whole(&game)
    });
    // Half of its health is gone, so half of its anger is there.
    assert!((a / b - (1.0 + VENGEANCE / 2.0)).abs() < 1e-6, "{a} {b}");
}

#[test]
fn burdens_laid_to_rest_are_counted() {
    let [mut game, _] = with_and_without(HUNGRY);
    game.foes[0].hp = 0.0;
    assert!(game.settle(&mut Vec::new()));
    assert_eq!(game.tally.burdens, [0, 0, 1, 0, 0]);
    assert_eq!(game.goal(17), (1, 5));
}

#[test]
fn the_surge_breaks_what_a_nightmare_gathers() {
    let mut game = before_the_art(1);
    assert!(game.unleash_surge(&mut Vec::new()));
    assert!(!game.gathers(&game.foes[0]));
    assert_eq!(game.tally.broken, [0, 1, 0, 0, 0]);
    let mut events = Vec::new();
    game.foe_acts(0, &mut events);
    assert!(matches!(events[0], Event::Act { deed: Deed::Blow, target: Some(Unit::Hero(_)), .. }));
    // At any other time it changes nothing about the Nightmare's turn.
    let mut game = before_the_art(1);
    game.foes[0].actions = 1;
    assert!(game.unleash_surge(&mut Vec::new()));
    assert_eq!((game.foes[0].actions, game.tally.broken), (1, [0; STRATA as usize]));
}

#[test]
fn an_action_names_whom_it_then_meets() {
    for second in [false, true] {
        an_action_names_whom_it_meets(second);
    }
}

fn an_action_names_whom_it_meets(second: bool) {
    let mut game = long_fight();
    (game.second_learned, game.second_used) = ([second; HEROES], [second; HEROES]);
    let art = if second { Deed::SecondArt } else { Deed::Art };
    game.heroes[REASON].hp = 1.0;
    for foe in &mut game.foes {
        foe.atk = 0.01;
    }
    let mut deeds = Vec::new();
    for _ in 0..400 {
        let next = [0, 1, 2, 3].map(|h| game.next_deed(Unit::Hero(h)) == art);
        let mut events = Vec::new();
        game.tick(&mut events);
        for (at, event) in events.iter().enumerate() {
            let Event::Act { unit, deed, target } = *event else { continue };
            // What follows up to the next action comes of this one.
            let met: Vec<Unit> = events[at + 1..]
                .iter()
                .take_while(|e| !matches!(e, Event::Act { .. }))
                .filter_map(|e| match *e {
                    Event::Hurt { unit, .. } if deed != Deed::Heal => Some(unit),
                    Event::Healed { unit, .. } if deed == Deed::Heal => Some(unit),
                    _ => None,
                })
                .collect();
            if let Some(target) = target {
                assert_eq!(met, [target], "{event:?}");
            }
            if let Unit::Hero(h) = unit {
                assert_eq!(next[h], deed == art, "{event:?}");
                if !deeds.contains(&(h, deed)) {
                    deeds.push((h, deed));
                }
            }
        }
    }
    assert_eq!(deeds.len(), 2 * HEROES + 1, "{deeds:?}");
}

#[test]
fn a_turn_tells_when_someone_acts() {
    let mut game = long_fight();
    for _ in 0..60 {
        let (left, whole) = game.turn(Unit::Hero(WHIMSY)).unwrap();
        assert!(left > 0.0 && left <= whole);
        let mut events = Vec::new();
        game.tick(&mut events);
        let acts = |e: &Event| matches!(e, Event::Act { unit: Unit::Hero(WHIMSY), .. });
        if left > TICK + 1e-9 || left < TICK - 1e-9 {
            assert_eq!(events.iter().any(acts), left < TICK, "{left}");
        }
    }
    game.heroes[WHIMSY].hp = 0.0;
    assert_eq!(game.turn(Unit::Hero(WHIMSY)), None);
    assert_eq!(game.turn(Unit::Foe(99)), None);
    game.phase = Phase::Sinking(1.0);
    assert_eq!(game.turn(Unit::Hero(VALOR)), None);
}

#[test]
fn each_lesson_does_its_own_thing() {
    let fight = |lesson: Option<usize>| {
        let mut game = long_fight();
        if let Some(lesson) = lesson {
            game.lessons[lesson] = LESSON_RANKS;
        }
        for foe in &mut game.foes {
            foe.atk = 0.01;
        }
        game.heroes[REASON].hp = 0.0;
        let mut events = Vec::new();
        game.advance(30.0, &mut events);
        (game, events)
    };
    let count = |events: &[Event], what: fn(&Event) -> bool| events.iter().filter(|&e| what(e)).count();
    let (_, plain) = fight(None);

    // The same foes strike the same heroes, since no die falls differently.
    let taken = |events: &[Event]| -> f64 {
        let hurt = events.iter().filter_map(|e| match e {
            Event::Hurt { unit: Unit::Hero(VALOR), amount, .. } => Some(*amount),
            _ => None,
        });
        hurt.sum()
    };
    let (_, valor) = fight(Some(VALOR));
    assert!(taken(&plain) > 0.0 && (taken(&valor) / taken(&plain) - 0.6).abs() < 1e-9);

    let risen = |e: &Event| matches!(e, Event::Healed { unit: Unit::Hero(REASON), .. });
    let (game, mercy) = fight(Some(MERCY));
    assert!(count(&plain, risen) == 0 && count(&mercy, risen) > 0 && game.heroes[REASON].hp > 0.0);

    let truly = |e: &Event| matches!(e, Event::Hurt { crit: true, .. });
    assert!(count(&fight(Some(WHIMSY)).1, truly) > count(&plain, truly));

    // Reason's art, with one foe and with four.
    let art = |ranks: u32, foes: usize| {
        let mut game = long_fight();
        game.foes = vec![game.foes[0].clone(); foes];
        game.lessons[REASON] = ranks;
        game.heroes[REASON].actions = BASES[REASON].art_every - 1;
        game.hero_acts(REASON, &mut Vec::new());
        game.foes[0].max_hp - game.foes[0].hp
    };
    assert!((art(5, 1) / art(0, 1) - 1.25).abs() < 1e-6);
    assert!((art(5, 4) / art(0, 4) - 2.0).abs() < 1e-6);
}

#[test]
fn lessons_are_paid_for_and_kept() {
    let mut game = Game::new(5);
    assert!(!game.learn(VALOR), "there is no Lucidity yet");
    play(&mut game, 180);
    assert!(game.awaken());
    let (lucidity, strength) = (game.lucidity, game.attack(VALOR));
    assert!(game.learn(PARTY));
    assert_eq!((game.lucidity, game.lucidity_left()), (lucidity, lucidity - 3));
    assert_eq!(game.attack(VALOR), strength, "spending keeps the bonus");
    while (0..LESSONS).any(|l| game.learn(l)) {}
    assert!(!game.could_learn_with(game.lucidity_left()) && game.is_sound());

    let lessons = game.lessons;
    play(&mut game, 240);
    assert!(game.awaken());
    assert_eq!(game.lessons, lessons);
    assert_eq!(game.depth, 1 + 3 * lessons[PARTY]);
    assert!(game.depth > 1 && game.is_sound());

    game.lucidity = game.lucidity_spent() - 1;
    assert!(!game.is_sound(), "it could not have paid for them");
    game.lucidity = 1000;
    assert!(game.is_sound());
    while (0..LESSONS).any(|l| game.learn(l)) {}
    assert_eq!((game.lessons, game.lucidity_left()), ([LESSON_RANKS; LESSONS], 1000 - 225));
    assert_eq!(game.lesson_price(VALOR), None);
    game.lessons[VALOR] += 1;
    assert!(!game.is_sound(), "there is no such rank");
}

#[test]
fn second_arts_are_paid_for_kept_and_switched() {
    let mut game = Game::new(4);
    game.lucidity = SECOND_ART_PRICE * 2 + 3;
    assert!(game.learn(VALOR) && game.choose_art(REASON) && game.choose_art(WHIMSY));
    assert_eq!((game.lucidity_left(), game.second_used), (0, [false, true, false, true]));
    assert!(!game.choose_art(MERCY) && game.is_sound(), "there is nothing left to pay with");
    assert!(game.choose_art(REASON) && !game.second_used[REASON] && game.second_learned[REASON]);

    (game.cleared, game.best_depth) = (AWAKEN_DEPTH, AWAKEN_DEPTH + 1);
    let (learned, used) = (game.second_learned, game.second_used);
    assert!(game.awaken() && game.is_sound());
    assert_eq!((game.second_learned, game.second_used), (learned, used));

    game.second_used[MERCY] = true;
    assert!(!game.is_sound(), "nobody uses what they have not learned");
    (game.second_used[MERCY], game.lucidity) = (false, SECOND_ART_PRICE);
    assert!(!game.is_sound(), "it could not have paid for both");
    assert!(Game::new(1).could_learn_with(SECOND_ART_PRICE));
}

/// What the arts of one hero do in a fight against this many that lasts.
fn arts_of(hero: usize, foes: usize, second: bool) -> Game {
    let mut game = long_fight();
    game.foes = vec![game.foes[0].clone(); foes];
    (game.second_learned[hero], game.second_used[hero]) = (second, second);
    for other in (0..HEROES).filter(|&h| h != hero) {
        game.heroes[other].hp = 1.0;
    }
    game.heroes[hero].hp = game.max_hp(hero) * 0.5;
    for _ in 0..12 {
        let next = game.next_deed(Unit::Hero(hero));
        let mut events = Vec::new();
        game.hero_acts(hero, &mut events);
        let done = events.iter().find_map(|e| match e {
            Event::Act { deed, .. } => Some(*deed),
            _ => None,
        });
        let art = if second { Deed::SecondArt } else { Deed::Art };
        assert_eq!(next == art, done == Some(art), "what comes next was told before");
        assert!(second || done != Some(Deed::SecondArt));
    }
    game
}

#[test]
fn each_second_art_does_its_own_thing() {
    let lost = |game: &Game| game.foes.iter().map(|f| f.max_hp - f.hp).collect::<Vec<_>>();
    let sum = |game: &Game| lost(game).iter().sum::<f64>();
    let both = |hero, foes| [false, true].map(|second| arts_of(hero, foes, second));

    let [cleave, stand] = both(VALOR, 1);
    assert!(stand.heroes[VALOR].hp > cleave.heroes[VALOR].hp && sum(&stand) < sum(&cleave));

    // All of it on one: better against one, and worse against four.
    let [storm, lance] = both(REASON, 1);
    assert!(sum(&lance) > sum(&storm) * 1.3);
    let [storm, lance] = both(REASON, 4);
    assert!(sum(&lance) < sum(&storm));
    // Its lesson counts for the lance as for the storm.
    let [plain, learned] = [0, 2].map(|ranks| {
        let mut game = long_fight();
        game.lessons[REASON] = ranks;
        game.second_art(REASON, 1.0, &mut Vec::new());
        sum(&game)
    });
    assert!(learned > plain * 1.05, "{learned} against {plain}");

    let [blessing, ember] = both(MERCY, 4);
    assert!(sum(&ember) > sum(&blessing) && lost(&ember).iter().all(|&l| l > 0.0));
    let hp = |game: &Game| game.heroes.iter().map(|h| h.hp).sum::<f64>();
    assert!(hp(&ember) > 3.0 && hp(&ember) != hp(&blessing));
    // What it burns comes back as health.
    let mut warm = long_fight();
    warm.heroes[VALOR].hp = 1.0;
    warm.second_art(MERCY, 1.0, &mut Vec::new());
    assert!((warm.heroes[VALOR].hp - 1.0 - sum(&warm)).abs() < 1e-3 && sum(&warm) > 2.0);

    let mut prank = long_fight();
    prank.foes = vec![Foe { gauge: 0.9, ..prank.foes[0].clone() }; 4];
    prank.second_art(WHIMSY, 1.0, &mut Vec::new());
    assert!(prank.foes.iter().all(|f| (f.gauge - 0.42).abs() < 1e-9 && f.hp < f.max_hp));
    prank.foes.truncate(1);
    prank.second_art(WHIMSY, 1.0, &mut Vec::new());
    assert!((prank.foes[0].gauge - 0.30).abs() < 1e-9, "one alone loses less");
}

#[test]
fn ember_raises_one_of_the_fallen_with_the_lesson() {
    for ranks in [0, 2] {
        let mut game = long_fight();
        game.lessons[MERCY] = ranks;
        (game.heroes[VALOR].hp, game.heroes[WHIMSY].hp) = (0.0, 0.0);
        game.second_art(MERCY, 0.001, &mut Vec::new());
        let standing = [VALOR, WHIMSY].iter().filter(|&&h| game.heroes[h].hp > 0.0).count();
        assert_eq!(standing, usize::from(ranks > 0));
    }
}

/// A day of a player who awakens every few hours; the memories found.
fn day_of_awakenings(seed: u64, hours: u32, learns: bool) -> u32 {
    let mut game = Game::new(seed);
    for _ in 0..24 / hours {
        play(&mut game, hours * 60);
        game.awaken();
        while learns
            && let Some(next) = (0..LESSONS).filter(|&l| game.can_learn(l)).min_by_key(|&l| game.lessons[l])
        {
            game.learn(next);
        }
    }
    game.memories
}

/// Awakening every hour, all day long, is enough for the ten memories even without
/// lessons. They must not bring that much closer.
#[test]
fn lessons_do_not_end_the_story_in_a_day() {
    for seed in [1, 99, 12345] {
        for hours in [2, 4, 8] {
            let (with, without) =
                (day_of_awakenings(seed, hours, true), day_of_awakenings(seed, hours, false));
            let told = format!("seed {seed}, every {hours} h: {with} memories, {without} without lessons");
            assert!(with <= without + 1, "{told}");
            assert!(with < MEMORIES || hours < 4, "{told}");
        }
    }
}

#[test]
fn each_kind_of_keepsake_does_its_own_thing() {
    let after = |kind: Option<u32>| {
        let mut game = long_fight();
        for hero in &mut game.heroes {
            hero.hp *= 0.5;
        }
        game.worn[WHIMSY] = kind.map(|k| keepsake(k, 50));
        let mut events = Vec::new();
        game.advance(15.0, &mut events);
        let dealt: f64 = game.foes.iter().map(|f| f.max_hp - f.hp).sum();
        let healed = events.iter().filter(|e| matches!(e, Event::Healed { unit: Unit::Hero(WHIMSY), .. }));
        (game.heroes[WHIMSY].actions, dealt, healed.count(), game.surge)
    };
    let plain = after(None);
    assert!(after(Some(WATCH)).0 > plain.0);
    let music = after(Some(MUSIC_BOX));
    assert!(music.1 > plain.1 && music.0 == plain.0);
    assert!(after(Some(LETTER)).2 > plain.2);
    assert!(after(Some(LANTERN)).3 > plain.3);

    let earned = |worn: Option<Keepsake>| {
        let mut game = long_fight();
        game.worn[MERCY] = worn;
        for foe in &mut game.foes {
            foe.hp = 0.1;
        }
        game.advance(10.0, &mut Vec::new());
        game.reverie
    };
    assert!(earned(Some(keepsake(COIN, 200))) > earned(None));
}

#[test]
fn a_nightmare_always_leaves_a_keepsake() {
    for seed in 1..20 {
        let mut game = Game::new(seed);
        game.depth = 10;
        game.best_depth = 10;
        game.lucidity = 100;
        let mut events = Vec::new();
        while game.victories == 0 {
            game.advance(TICK, &mut events);
        }
        assert!(events.iter().any(|e| matches!(e, Event::KeepsakeFound(k) if k.depth == 10)));
        assert_eq!((game.found, game.bag.len()), (1, 1));
    }
}

#[test]
fn keepsakes_change_places_and_none_is_lost() {
    let mut game = Game::new(2);
    let (old, new) = (keepsake(WATCH, 10), keepsake(LETTER, 20));
    game.put_in_bag(old);
    game.put_in_bag(new);
    assert_eq!(game.bag, [new, old], "the strongest first");
    assert!(game.wear(VALOR, old));
    assert!(!game.wear(REASON, old), "it is not in the bag any more");
    assert!(game.wear(VALOR, new));
    assert_eq!((game.worn[VALOR], game.bag.as_slice()), (Some(new), [old].as_slice()));
    assert!(game.let_go(old));
    assert_eq!((game.reverie, game.bag.len()), (old.worth(), 0));
    assert!(game.take_off(VALOR));
    assert!(!game.take_off(VALOR));
    assert_eq!(game.bag, [new]);
}

#[test]
fn a_full_bag_lets_the_weakest_go() {
    let mut game = Game::new(2);
    for depth in 1..=BAG as u32 {
        game.put_in_bag(keepsake(COIN, depth + 1));
    }
    assert_eq!((game.bag.len(), game.reverie), (BAG, 0.0));
    game.put_in_bag(keepsake(COIN, 50));
    assert_eq!((game.bag.len(), game.bag[0].depth), (BAG, 50));
    assert_eq!(game.reverie, keepsake(COIN, 2).worth());
    game.worn[VALOR] = Some(keepsake(WATCH, 5));
    assert!(!game.take_off(VALOR), "there is no room");
    assert!(game.is_sound());
}

#[test]
fn awakening_keeps_what_is_worn_and_loses_the_bag() {
    let mut game = Game::new(5);
    play(&mut game, 180);
    let worn = game.worn;
    assert!(worn.iter().any(Option::is_some));
    game.put_in_bag(keepsake(WATCH, 1));
    assert!(game.awaken());
    assert_eq!((game.worn, game.bag.len()), (worn, 0));
}

#[test]
fn awakening_keeps_what_belongs_to_the_player() {
    let mut game = Game::new(5);
    play(&mut game, 180);
    (game.ended, game.memories) = (true, MEMORIES);
    (game.meeting, game.until_meeting) = (Some(Meeting { kind: 4, left: 33.0 }), 77.0);
    (game.dare, game.vow_depths[HASTE]) = (Dare::Ahead, 12);
    let old = game.clone();
    assert!(old.found > 0 && old.victories > 0 && old.falls > 0);
    assert!(game.awaken());
    assert_eq!((game.meeting, game.until_meeting, game.dare), (old.meeting, 77.0, Dare::Ahead));
    assert_eq!(game.vow_depths, old.vow_depths);
    assert_eq!((game.found, game.victories, game.falls), (old.found, old.victories, old.falls));

    // The fight itself does not go on, and neither does its dare.
    play(&mut game, 180);
    game.dare = Dare::Fought;
    assert!(game.awaken() && game.dare == Dare::None);
}

#[test]
fn every_fight_ends() {
    // These heal one another, and the party heals as well.
    for seed in 1..40 {
        let mut game = Game::new(seed * 2 + 1);
        let mut secs = 0.0;
        for tick in 0..(24 * 36_000) {
            if tick % (6 * 36_000) == 0 {
                game.awaken();
            }
            let before = game.victories + game.falls;
            game.tick(&mut Vec::new());
            let over = game.phase != Phase::Fighting || game.victories + game.falls > before;
            secs = if over { 0.0 } else { secs + TICK };
            assert!(secs < PATIENCE_SECS + 6.0 * DOUBLES_SECS, "seed {seed}: {:?}", game.foes);
        }
    }
    let mut game = long_fight();
    assert_eq!(game.impatience(), 1.0);
    game.fought = PATIENCE_SECS + 2.0 * DOUBLES_SECS;
    assert_eq!(game.impatience(), 4.0);
    game.encounter(&mut Vec::new());
    assert_eq!(game.impatience(), 1.0, "the next one begins anew");
    game.fought = f64::MAX;
    assert!(game.is_sound() && game.impatience().is_finite());
}

#[test]
fn waking_needs_every_memory_and_takes_nothing() {
    let mut game = Game::new(5);
    play(&mut game, 180);
    game.memories = MEMORIES - 1;
    assert!(!game.wake());
    assert!(!game.ended);
    game.memories = MEMORIES;
    let before = game.clone();
    assert!(game.wake());
    assert_eq!(game, Game { ended: true, ..before });
    assert!(game.is_sound());
    assert!(game.awaken());
    assert!(game.ended, "an awakening does not forget the ending");
    let slept = game.slept.expect("counted from the start");
    assert!((slept - 180.0 * 60.0).abs() < 1.0, "{slept}");
}

#[test]
fn awakening_needs_depth() {
    let mut game = Game::new(5);
    let before = game.clone();
    assert!(!game.awaken());
    assert_eq!(game, before);
}

#[test]
fn each_memory_is_found_once() {
    let mut game = Game::new(11);
    game.lucidity = 100;
    let mut found = Vec::new();
    let mut events = Vec::new();
    for _ in 0..2 {
        for _ in 0..4 * 3600 {
            game.advance(1.0, &mut events);
            for event in events.drain(..) {
                if let Event::MemoryFound { index } = event {
                    found.push(index);
                }
            }
            spend(&mut game);
        }
        assert!(game.awaken());
    }
    assert!(found.len() >= 2);
    assert_eq!(found, (0..found.len() as u32).collect::<Vec<_>>());
}

#[test]
fn a_fallen_party_retreats_and_recovers() {
    let mut game = Game::new(2);
    game.depth = 60;
    let mut events = Vec::new();
    while game.falls == 0 {
        game.advance(TICK, &mut events);
    }
    assert!(events.contains(&Event::PartyFell));
    game.advance(FALL_SECS + 2.0 * TICK, &mut events);
    assert_eq!(game.depth, 57);
    for h in 0..HEROES {
        assert_eq!(game.heroes[h].hp, game.max_hp(h));
    }
}

/// Puts others in the place of each value of a saved game, one at a time, whatever its name.
fn with_one_value_changed(saved: &serde_json::Value) -> Vec<(String, serde_json::Value)> {
    use serde_json::{Value, json};
    let places = |at: &Value| -> Vec<String> {
        match at {
            Value::Object(of) => of.keys().cloned().collect(),
            Value::Array(of) => (0..of.len()).map(|i| i.to_string()).collect(),
            _ => Vec::new(),
        }
    };
    let mut changed = Vec::new();
    let mut ahead = vec![String::new()];
    while let Some(path) = ahead.pop() {
        let at = saved.pointer(&path).unwrap();
        ahead.extend(places(at).into_iter().map(|place| format!("{path}/{place}")));
        let others = match at {
            Value::Bool(old) => vec![json!(!old)],
            Value::Number(old) if old.is_u64() => {
                let old = old.as_u64().unwrap();
                let more = [0, 1, old + 1, 50, u64::from(u32::MAX) - 1, u64::from(u32::MAX), u64::MAX];
                more.map(|v| json!(v)).to_vec()
            }
            Value::Number(old) => {
                let old = old.as_f64().unwrap();
                [0.0, -1.0, old + 1.0, old / 2.0, 1e-300, 1e18, 1e300, f64::MAX].map(|v| json!(v)).to_vec()
            }
            Value::Array(of) => {
                let many = of.first().map(|one| json!(vec![one.clone(); 50]));
                many.into_iter().chain([json!([])]).collect()
            }
            Value::String(_) => {
                vec![json!("Fighting"), json!({ "Sinking": 1.0 }), json!({ "Fallen": 1.0 })]
            }
            _ => Vec::new(),
        };
        for other in others.into_iter().chain([Value::Null]) {
            let mut copy = saved.clone();
            let told = format!("{path} = {other}").chars().take(120).collect();
            *copy.pointer_mut(&path).unwrap() = other;
            changed.push((told, copy));
        }
    }
    changed
}

#[test]
fn a_game_with_any_value_changed_is_refused_or_plays_on() {
    let mut young = Game::new(5);
    young.fast_forward(900.0);
    while young.phase != Phase::Fighting {
        young.tick(&mut Vec::new());
    }
    young.meeting = Some(Meeting { kind: 3, left: 60.0 });
    // After the ending, with everything that a game can have.
    let mut old = Game::new(7);
    play(&mut old, 300);
    (old.memories, old.ended, old.awakens) = (MEMORIES, true, true);
    (old.lucidity, old.lessons, old.awakenings) = (1000, [1; LESSONS], 3);
    (old.second_learned, old.second_used) = ([true; HEROES], [true, false, true, false]);
    (old.next_vows, old.dare) = ([false, true, true, true], Dare::Ahead);
    (old.depth, old.best_depth, old.cleared) = (30, 125, 29);
    while !old.foes.iter().any(|f| f.boss) {
        old.tick(&mut Vec::new());
    }
    assert!(!old.bag.is_empty() && old.worn.iter().any(Option::is_some));

    let (mut refused, mut played) = (0, 0);
    let mut broken = Vec::new();
    let mut sinking = Game::new(5);
    sinking.phase = Phase::Sinking(1.0);
    for game in [young, old, sinking] {
        assert!(game.is_sound());
        for (change, json) in with_one_value_changed(&serde_json::to_value(&game).unwrap()) {
            let Ok(mut game) = serde_json::from_value::<Game>(json) else {
                refused += 1;
                continue;
            };
            if !game.is_sound() {
                refused += 1;
                continue;
            }
            played += 1;
            let plays_on = std::panic::catch_unwind(move || {
                game.count_what_shows();
                let minutes = |game: &mut Game| {
                    let fights = game.victories + game.falls;
                    for _ in 0..30 {
                        game.fast_forward(60.0);
                        if let Some(meeting) = game.meeting {
                            game.answer((meeting.kind % 2) as usize, &mut Vec::new());
                        }
                        game.unleash_surge(&mut Vec::new());
                        spend(game);
                        game.new_goals();
                        assert!(game.is_sound());
                    }
                    assert!(game.victories + game.falls > fights, "it stands still");
                };
                minutes(&mut game);
                (game.cleared, game.best_depth) =
                    (game.cleared.max(AWAKEN_DEPTH), game.best_depth.max(AWAKEN_DEPTH + 1));
                assert!(game.awaken() && game.is_sound());
                minutes(&mut game);
            });
            if plays_on.is_err() {
                broken.push(change);
            }
        }
    }
    assert!(broken.is_empty(), "{} of {played}: {broken:#?}", broken.len());
    assert!(refused > 500 && played > 500, "{refused} refused, {played} played");
}

#[test]
fn states_out_of_reach_are_not_sound() {
    let mut fighting = Game::new(4);
    while fighting.phase != Phase::Fighting {
        fighting.advance(TICK, &mut Vec::new());
    }
    assert!(fighting.is_sound());
    let breaks: [(&str, fn(&mut Game)); 29] = [
        ("awakening by itself before the first time", |g| g.awakens = true),
        ("stuck for less than no time", |g| g.stuck = -1.0),
        ("a vow before the ending", |g| g.next_vows[0] = true),
        ("a vow kept deeper than ever reached", |g| g.vow_depths[0] = g.best_depth),
        ("endless sinking", |g| g.phase = Phase::Sinking(1e300)),
        ("endless fall", |g| g.phase = Phase::Fallen(1e300)),
        ("negative timer", |g| g.phase = Phase::Sinking(-1.0)),
        ("surge over full", |g| g.surge = 50.0),
        ("cleared deeper than ever reached", |g| g.cleared = u32::MAX),
        ("deeper than ever reached", |g| g.depth = g.best_depth + 1),
        ("foe that heals by hitting", |g| g.foes[0].atk = -5.0),
        ("foe that never acts", |g| g.foes[0].speed = 0.0),
        ("foe with endless turns", |g| g.foes[0].gauge = 1e300),
        ("hero with endless turns", |g| g.heroes[0].gauge = 1e300),
        ("bond past all numbers", |g| g.heroes[0].bond = u32::MAX),
        ("ending without its memories", |g| g.ended = true),
        ("sleep without end", |g| g.slept = Some(f64::INFINITY)),
        ("unknown keepsake", |g| g.worn[0] = Some(Keepsake { kind: KEEPSAKE_KINDS, rarity: 0, depth: 1 })),
        ("deeper than the numbers go", |g| (g.depth, g.best_depth) = (DEEPEST + 1, DEEPEST + 1)),
        ("keepsake from below the deepest", |g| {
            g.worn[0] = Some(Keepsake { kind: 0, rarity: 0, depth: DEEPEST + 1 })
        }),
        ("somebody unheard of", |g| g.meeting = Some(Meeting { kind: MEETINGS as u32, left: 9.0 })),
        ("somebody who waits for ever", |g| g.meeting = Some(Meeting { kind: 0, left: 1e300 })),
        ("nobody before the past", |g| g.until_meeting = -1.0),
        ("fight from before it began", |g| g.fought = -1.0),
        ("debt", |g| g.reverie = -1.0),
        ("more memories than there are", |g| g.memories = MEMORIES + 1),
        ("a crowd that has no room", |g| g.foes = vec![g.foes[0].clone(); MAX_FOES + 1]),
        ("a bag that holds too much", |g| g.bag = vec![Keepsake { kind: 0, rarity: 0, depth: 1 }; BAG + 1]),
        ("keepsake from nowhere", |g| g.bag.push(Keepsake { kind: 0, rarity: 0, depth: 0 })),
    ];
    for (name, break_it) in breaks {
        let mut game = fighting.clone();
        break_it(&mut game);
        assert!(!game.is_sound(), "{name}");
    }
}

#[test]
fn the_book_counts_the_same_watched_and_away() {
    let mut watched = Game::new(5);
    let mut away = watched.clone();
    for _ in 0..7200 {
        watched.advance(1.0, &mut Vec::new());
    }
    away.fast_forward(7200.0);
    assert_eq!(watched.tally, away.tally);
    let tally = &away.tally;
    assert!(tally.foes.iter().all(|&n| n > 0) && tally.nightmares[0] > 0, "{tally:?}");
    assert_eq!(tally.keepsakes.iter().flatten().sum::<u64>(), away.found);
    // Every fight at a Nightmare's depth has one, every other one to four foes.
    let nightmares: u64 = tally.nightmares.iter().sum();
    let foes: u64 = tally.foes.iter().sum();
    let fights = away.victories - nightmares;
    assert!((fights..=fights * MAX_FOES as u64).contains(&foes), "{foes} in {fights} fights");

    (away.cleared, away.best_depth) = (AWAKEN_DEPTH, AWAKEN_DEPTH + 1);
    (away.depth, away.goals_told) = (1, 5);
    let before = away.tally.clone();
    assert!(away.awaken());
    assert_eq!((&away.tally, away.goals_told), (&before, 5));
}

#[test]
fn every_goal_can_be_reached_and_is_told_once() {
    let mut game = Game::new(1);
    assert!(game.new_goals().is_empty());
    for goal in 0..GOALS {
        let (done, all) = game.goal(goal);
        assert!(done < all, "goal {goal} is there from the start");
    }
    game.best_depth = 221;
    (game.awakenings, game.memories, game.ended) = (1000, MEMORIES, true);
    game.lessons = [LESSON_RANKS; LESSONS];
    game.tally.foes = [100; FOE_KINDS as usize];
    game.tally.nightmares = [2000; STRATA as usize];
    game.tally.burdens = [1; BURDENS];
    game.tally.broken = [1; STRATA as usize];
    game.tally.keepsakes = [[1; RARITIES as usize]; KEEPSAKE_KINDS as usize];
    assert_eq!(game.new_goals(), (0..GOALS).collect::<Vec<_>>());
    game.tally.keepsakes[4][2] = 0;
    game.goals_told = 1;
    assert_eq!(game.new_goals().len(), GOALS - 2);
    // One that the party still carries is known as well.
    game.bag = vec![Keepsake { kind: 4, rarity: 2, depth: 3 }];
    assert_eq!(game.goal(10), (15, 15));
    // It has a bit for each.
    const { assert!(GOALS <= u32::BITS as usize) };
}

/// A party that no play could make, at the bottom of everything.
#[test]
fn the_numbers_hold_at_the_deepest() {
    let mut game = Game::new(1);
    (game.depth, game.best_depth) = (DEEPEST - 2, DEEPEST - 1);
    for hero in &mut game.heroes {
        hero.bond = 7000;
    }
    game.restore(1.0);
    game.put_in_bag(keepsake(COIN, DEEPEST));
    assert!(game.is_sound());
    let mut events = Vec::new();
    for _ in 0..3600 {
        game.advance(1.0, &mut events);
        assert!(game.is_sound(), "{game:?}");
    }
    assert_eq!((game.depth, game.best_depth, game.cleared), (DEEPEST, DEEPEST, DEEPEST - 1));
    assert!(game.let_go(game.bag[0]) && game.is_sound());
    assert!(game.awaken() && game.is_sound());

    let mut weak = Game::new(1);
    (weak.depth, weak.best_depth) = (DEEPEST, DEEPEST);
    weak.fast_forward(3600.0);
    assert!(weak.falls > 0 && weak.is_sound());
}

#[test]
fn every_state_on_the_way_is_sound() {
    for seed in [1, 99, 12345] {
        let mut game = Game::new(seed);
        let mut events = Vec::new();
        for tick in 0..6 * 36_000 {
            game.advance(TICK, &mut events);
            assert!(game.is_sound(), "seed {seed}, tick {tick}: {game:?}");
            if tick % 600 == 0 {
                spend(&mut game);
                game.unleash_surge(&mut events);
            }
            if tick == 4 * 36_000 {
                assert!(game.awaken());
            }
            assert!(game.is_sound(), "seed {seed}, tick {tick}: {game:?}");
            events.clear();
        }
        assert!(game.falls > 0 && game.awakenings == 1);
    }
}

#[test]
fn surge_needs_a_full_gauge_and_a_fight() {
    let mut game = Game::new(2);
    let mut events = Vec::new();
    game.surge = 1.0;
    assert!(!game.unleash_surge(&mut events), "no foes yet");
    while game.phase != Phase::Fighting {
        game.advance(TICK, &mut events);
    }
    assert!(game.unleash_surge(&mut events));
    assert_eq!(game.surge, 0.0);
    assert!(!game.unleash_surge(&mut events));
}

#[test]
fn bonds_wait_for_the_player_when_told_to() {
    let mut game = Game::new(5);
    game.tends_bonds = false;
    game.fast_forward(3.0 * 3600.0);
    assert!(game.heroes.iter().all(|h| h.bond == 0) && game.reverie > 1000.0);
    assert!(game.awaken());
    assert!(!game.tends_bonds, "an awakening leaves the choice alone");
}

#[test]
fn bonds_cost_reverie() {
    let mut game = Game::new(2);
    assert!(!game.deepen_bond(VALOR));
    game.reverie = 35.0;
    let before = game.attack(VALOR);
    assert!(game.deepen_bond(VALOR));
    assert_eq!(game.reverie, 5.0);
    assert!(game.attack(VALOR) > before);
}

#[test]
fn a_sleep_that_gets_nowhere_ends_by_itself() {
    let mut game = Game::stuck_at(59);
    let gain = game.awaken_gain();
    game.fast_forward(STUCK_SECS - 1.0);
    assert_eq!((game.awakenings, game.lucidity), (1, 0));
    let mut events = Vec::new();
    game.advance(2.0, &mut events);
    assert_eq!((game.awakenings, game.lucidity, game.cleared), (2, gain, 0));
    let awoke = events.iter().filter(|e| matches!(e, Event::Awoke { .. })).collect::<Vec<_>>();
    assert_eq!(awoke, [&Event::Awoke { lucidity: gain }]);
    assert!(game.awakens && game.is_sound(), "and the next one may as well");

    // Not when the player has not asked for it, and not before depth 20.
    let mut asked_not = Game::stuck_at(59);
    asked_not.awakens = false;
    asked_not.fast_forward(2.0 * STUCK_SECS);
    assert_eq!(asked_not.awakenings, 1);
    // Who asks for it now has two hours from here.
    assert!(asked_not.choose_awakening() && asked_not.awakens);
    asked_not.fast_forward(STUCK_SECS - 1.0);
    assert_eq!(asked_not.awakenings, 1);
    let mut shallow = Game::stuck_at(59);
    shallow.cleared = AWAKEN_DEPTH - 1;
    shallow.depth = 59;
    shallow.fast_forward(STUCK_SECS + 60.0);
    assert!(shallow.cleared >= AWAKEN_DEPTH || shallow.awakenings == 1);

    // A party that gets deeper is left alone.
    let mut sinking = Game::stuck_at(20);
    sinking.lucidity = 100;
    sinking.stuck = STUCK_SECS - 120.0;
    sinking.fast_forward(600.0);
    assert!(sinking.awakenings == 1 && sinking.cleared > 20 && sinking.stuck < 600.0);
}

#[test]
fn awakenings_by_itself_are_the_same_watched_and_away() {
    let mut watched = Game::new(8);
    play(&mut watched, 180);
    assert!(watched.awaken());
    watched.awakens = true;
    let mut away = watched.clone();
    let journal = away.fast_forward(MAX_AWAY_SECS);
    let (before, mut levels, mut lucidity) = (watched.clone(), 0, 0);
    let mut last = watched.total_levels();
    for _ in 0..24 * 60 {
        // In steps of a tick, so that no level is missed before an awakening.
        for _ in 0..600 {
            let mut events = Vec::new();
            watched.advance(TICK, &mut events);
            for event in events {
                if let Event::Awoke { lucidity: gain } = event {
                    lucidity += gain;
                    last = HEROES as u32;
                }
            }
            levels += watched.total_levels() - last;
            last = watched.total_levels();
        }
    }
    assert!(journal.awakenings > 3, "{journal:?}");
    assert_eq!(journal.awakenings, away.awakenings - before.awakenings);
    assert_eq!(journal.lucidity, away.lucidity - before.lucidity);
    assert_eq!((away.awakenings, away.cleared), (watched.awakenings, watched.cleared));
    assert_eq!(journal.lucidity, lucidity);
    assert!(journal.levels.abs_diff(levels) <= HEROES as u32, "{} and {levels}", journal.levels);
    assert!(journal.reverie > 0.0 && journal.bonds > 0);

    // Two gaps in a row are told as one.
    let mut whole = journal;
    whole.extend(&journal);
    assert_eq!((whole.awakenings, whole.lucidity), (2 * journal.awakenings, 2 * journal.lucidity));
}

/// A sleep after the ending, under these vows.
fn vowed(vows: &[usize], lucidity: u64) -> Game {
    let mut game = Game::new(1);
    (game.cleared, game.depth, game.best_depth) = (AWAKEN_DEPTH, 1, AWAKEN_DEPTH + 1);
    assert!(!game.choose_vow(0), "the story comes first");
    (game.memories, game.ended) = (MEMORIES, true);
    for &vow in vows {
        assert!(game.choose_vow(vow));
    }
    assert_eq!(game.vows, [false; VOWS], "only for the next sleep");
    assert!(game.awaken() && game.is_sound());
    game.lucidity = lucidity;
    game.restore(1.0);
    game
}

#[test]
fn each_vow_does_its_own_thing() {
    let fight = |vows: &[usize]| {
        let mut game = vowed(vows, 0);
        game.worn[VALOR] = Some(Keepsake { kind: WATCH, rarity: 0, depth: 1 });
        game.advance(2.0, &mut Vec::new());
        assert_eq!(game.phase, Phase::Fighting);
        game
    };
    let plain = fight(&[]);
    let about = |a: f64, b: f64| (a / b - 1.0).abs() < 1e-9;
    for vow in 0..VOWS {
        let game = fight(&[vow]);
        assert_eq!(game.gift(VALOR, WATCH) == 0.0, vow == SOLITUDE);
        let harder = if vow == DREAD { DREAD_STRIKES } else { 1.0 };
        assert!(about(game.foes[0].atk, plain.foes[0].atk * harder));
        let faster = if vow == HASTE { HASTE_ACTS } else { 1.0 };
        assert!(about(game.foes[0].speed, plain.foes[0].speed * faster));
        let mut later = game.clone();
        later.fast_forward(60.0);
        assert_eq!(later.surge == 0.0, vow == SILENCE);
        // Only what was vowed is remembered.
        later.fast_forward(600.0);
        let kept = |v: usize| if v == vow { later.cleared } else { 0 };
        assert!(later.cleared > 0 && later.vow_depths == std::array::from_fn(kept));
    }
}

#[test]
fn vows_pay_at_the_next_awakening_and_stay_chosen() {
    let gain = |vows: &[usize]| {
        let mut game = vowed(vows, 0);
        (game.cleared, game.best_depth) = (100, 101);
        game.awaken_gain()
    };
    assert_eq!(gain(&[]), 39);
    assert_eq!([gain(&[SILENCE]), gain(&[SOLITUDE]), gain(&[DREAD]), gain(&[HASTE])], [47, 47, 51, 51]);
    assert_eq!(gain(&[SILENCE, SOLITUDE, DREAD, HASTE]), 79);
    let mut game = vowed(&[DREAD], 0);
    (game.cleared, game.best_depth) = (100, 101);
    assert!(game.awaken());
    assert_eq!((game.vows, game.next_vows), ([false, false, true, false], [false, false, true, false]));
    assert!(game.choose_vow(DREAD) && game.vows[DREAD] && !game.next_vows[DREAD]);
}

#[test]
fn each_vow_makes_foes_lose_patience_sooner() {
    let at = |vows: &[usize]| {
        let mut game = vowed(vows, 0);
        game.fought = PATIENCE_SECS;
        game.impatience()
    };
    assert_eq!(at(&[]), 1.0);
    for (vow, secs) in VOW_HASTENS_SECS.iter().enumerate() {
        assert!(*secs > 0.0);
        assert_eq!(at(&[vow]), (secs / DOUBLES_SECS).exp2(), "vow {vow}");
    }
    let all: f64 = VOW_HASTENS_SECS.iter().sum();
    assert_eq!(at(&[SILENCE, SOLITUDE, DREAD, HASTE]), (all / DOUBLES_SECS).exp2());
}

#[test]
fn all_vows_leave_an_awakening_in_reach() {
    let mut game = vowed(&[SILENCE, SOLITUDE, DREAD, HASTE], 50);
    game.fast_forward(4.0 * 3600.0);
    assert!(game.awaken_gain() > 0, "cleared {}", game.cleared);
}

#[test]
#[ignore = "prints how deep a sleep gets under each vow"]
fn vow_table() {
    for lucidity in [40, 100, 300] {
        for vows in [&[][..], &[0], &[1], &[2], &[3], &[0, 1, 2, 3]] {
            let mut game = vowed(vows, lucidity);
            let mut line = format!("lucidity {lucidity:>3} vows {vows:?}:");
            for _ in 0..4 {
                for _ in 0..8 {
                    play(&mut game, 15);
                }
                line += &format!(" {} (+{})", game.cleared, game.awaken_gain());
            }
            println!("{line}");
        }
    }
}

#[test]
#[ignore = "prints the pacing table; run it when tuning numbers"]
fn pacing_table() {
    let mut game = Game::new(1);
    for hour in 0..24 {
        for part in 0..4 {
            play(&mut game, 15);
            if hour < 3 || part == 3 {
                println!(
                    "{:>2}h{:02} cleared {:>3} level {:>3} bond {:>2} falls {:>4} reverie {:.0}",
                    hour,
                    part * 15 + 15,
                    game.cleared,
                    game.heroes[0].level,
                    game.heroes[0].bond,
                    game.falls,
                    game.reverie
                );
            }
        }
        if game.awaken_gain() > 0 && hour % 4 == 3 {
            println!("awaken +{}", game.awaken_gain());
            game.awaken();
        }
    }
}
