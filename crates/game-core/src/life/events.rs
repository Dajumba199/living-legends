use super::{check_choice, choice, o, GameEvent, SkillCheck};

/// Data-driven event table: 42 events across Childhood, Youth, Adulthood,
/// Careers, Adventure, Intrigue, Species/Fame milestones, and Elder years.
pub(super) static EVENTS: &[GameEvent] = &[
    // ==================== CHILDHOOD (1-12) ====================
    GameEvent {
        id: "first_steps",
        title: "First Steps",
        text: "As a toddler you take your first wobbly steps across the hearthstone.",
        min_age: 1,
        max_age: 4,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            choice(
                "Practice until you walk",
                o(0, 2, &[("mobility", 2)], &[], &[], Some("You walked early."))
                    .with_mood(5),
            ),
            choice(
                "Crawl everywhere",
                o(0, 0, &[("mobility", 1)], &["Cautious"], &[], Some("You took your time.")),
            ),
            choice(
                "Cry until carried",
                o(0, 0, &[], &["Pampered"], &[], Some("You were carried everywhere."))
                    .with_mood(4),
            ),
        ],
    },
    GameEvent {
        id: "stray_wolf_pup",
        title: "A Stray Wolf Pup",
        text: "At the edge of the woods you discover a shivering wolf pup with a thorn in its paw.",
        min_age: 4,
        max_age: 11,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            choice(
                "Pull the thorn and share your bread",
                o(0, 2, &[("survival", 2)], &["Kind"], &[], Some("You tended the pup and earned a loyal friend."))
                    .with_mood(8)
                    .with_fame(2),
            ),
            choice(
                "Drive it away with a stick",
                o(0, -2, &[("combat", 1)], &["Ruthless"], &[], Some("You drove the beast back into the trees.")),
            ),
            choice(
                "Watch from a safe distance",
                o(0, 0, &[("stealth", 1)], &[], &[], Some("You observed quietly until it limped away.")),
            ),
        ],
    },
    GameEvent {
        id: "school_days",
        title: "School Days",
        text: "You are old enough for lessons with the village tutor.",
        min_age: 6,
        max_age: 12,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Study hard",
                o(0, 0, &[("knowledge", 2)], &[], &[], Some("You studied diligently."))
                    .with_attrs(&[("intellect", 1)]),
            ),
            choice(
                "Make friends",
                o(0, 0, &[("charm", 2)], &["Gregarious"], &[], Some("You made many friends."))
                    .with_mood(6),
            ),
            choice(
                "Skip lessons",
                o(0, -2, &[("stealth", 2)], &["Sneaky"], &[], Some("You skipped lessons to explore."))
                    .with_mood(4),
            ),
        ],
    },
    GameEvent {
        id: "childhood_fever",
        title: "A Fever",
        text: "A fever grips you during the cold season.",
        min_age: 2,
        max_age: 12,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Rest and recover",
                o(0, 8, &[], &[], &[], Some("You rested and recovered.")).with_mood(-2),
            ),
            choice(
                "Tough it out",
                o(0, -6, &[], &["Tough"], &[], Some("You gritted through the fever."))
                    .with_attrs(&[("endurance", 1)]),
            ),
            choice(
                "Take a bitter remedy",
                o(-10, 12, &[], &[], &[], Some("The healer's remedy cost coin but worked."))
                    .with_mood(4),
            ),
        ],
    },
    GameEvent {
        id: "village_fair",
        title: "The Autumn Fair",
        text: "Banners flutter in the square as jugglers, merchants, and prize contests fill the village.",
        min_age: 5,
        max_age: 12,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            check_choice(
                "Enter the wooden-sword tournament",
                SkillCheck { stat: "strength", difficulty: 6 },
                o(15, 0, &[("combat", 2)], &[], &[], Some("You won the youth bracket and a small purse."))
                    .with_fame(4)
                    .with_mood(8),
                o(0, -4, &[("combat", 1)], &[], &[], Some("You took a bruised shin in the first round."))
                    .with_mood(-3),
            ),
            choice(
                "Solve the riddlemaster's puzzle",
                o(10, 0, &[("knowledge", 1)], &[], &[], Some("You solved the riddle and claimed a silver coin."))
                    .with_fame(2)
                    .with_mood(5),
            ),
            choice(
                "Watch the puppeteers",
                o(0, 2, &[], &[], &[], Some("You enjoyed the festival in peace.")).with_mood(8),
            ),
        ],
    },
    GameEvent {
        id: "market_bully",
        title: "The Market Bully",
        text: "An older youth corners you behind the bakery and demands your lunch.",
        min_age: 7,
        max_age: 13,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            check_choice(
                "Stand your ground and fight",
                SkillCheck { stat: "combat", difficulty: 6 },
                o(0, -2, &[("combat", 2)], &["Brave"], &[], Some("You sent the bully packing."))
                    .with_fame(3)
                    .with_mood(6),
                o(0, -8, &[], &[], &[], Some("You took a beating, though you refused to bow."))
                    .with_mood(-6),
            ),
            choice(
                "Talk your way out",
                o(0, 0, &[("charm", 2)], &[], &[], Some("You talked the bully into walking away.")),
            ),
            choice(
                "Slip away into the alley",
                o(0, 0, &[("stealth", 2)], &[], &[], Some("You vanished before a fist could fly.")),
            ),
        ],
    },
    GameEvent {
        id: "hidden_ruin",
        title: "The Overgrown Shrine",
        text: "While chasing a hare you stumble upon moss-covered stones carved with forgotten runes.",
        min_age: 8,
        max_age: 14,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            choice(
                "Trace the runes carefully",
                o(0, 0, &[("arcana", 2), ("knowledge", 1)], &[], &[], Some("The runes hummed faintly beneath your fingertips."))
                    .with_attrs(&[("intellect", 1)]),
            ),
            choice(
                "Search the altar for coins",
                o(25, 0, &[("stealth", 1)], &[], &[], Some("You pried a handful of tarnished silver from the stones.")),
            ),
            choice(
                "Leave the ancient place undisturbed",
                o(0, 2, &[], &["Pious"], &[], Some("You bowed your head and stepped back into the sunlight.")),
            ),
        ],
    },
    GameEvent {
        id: "elders_tale",
        title: "Stories by the Fire",
        text: "A scarred veteran visits the tavern and offers to tell tales of distant kingdoms.",
        min_age: 6,
        max_age: 13,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Ask about swordplay and tactics",
                o(0, 0, &[("combat", 2)], &[], &[], Some("You memorized every parry the veteran described.")),
            ),
            choice(
                "Ask about distant trade cities",
                o(0, 0, &[("trading", 1), ("charm", 1)], &[], &[], Some("You learned which ports pay best for silk and spice.")),
            ),
            choice(
                "Listen quietly until sleep",
                o(0, 2, &[], &[], &[], Some("The firelight and stories warmed your spirit.")).with_mood(6),
            ),
        ],
    },

    // ==================== YOUTH (13-20) ====================
    GameEvent {
        id: "apprenticeship",
        title: "An Apprenticeship",
        text: "A master artisan offers to take you on as an apprentice.",
        min_age: 13,
        max_age: 20,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            choice(
                "Accept the apprenticeship",
                o(15, 0, &[("craft", 3)], &[], &[], Some("You became an apprentice."))
                    .with_profession("Apprentice")
                    .with_fame(2),
            ),
            choice(
                "Refuse and learn alone",
                o(0, 0, &[("craft", 1)], &["Independent"], &[], Some("You taught yourself.")),
            ),
            choice(
                "Demand a higher wage",
                o(35, 0, &[("craft", 1)], &["Greedy"], &[], Some("You negotiated a generous wage."))
                    .with_profession("Apprentice"),
            ),
        ],
    },
    GameEvent {
        id: "arcane_awakening",
        title: "Spark of the Arcane",
        text: "During a thunderstorm, blue sparks dance across your knuckles of their own accord.",
        min_age: 13,
        max_age: 24,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            check_choice(
                "Channel the current cleanly",
                SkillCheck { stat: "intellect", difficulty: 7 },
                o(0, 0, &[("arcana", 4)], &["Arcane"], &[], Some("You shaped the raw spark into a steady flame."))
                    .with_attrs(&[("intellect", 1)])
                    .with_fame(5),
                o(0, -10, &[("arcana", 2)], &["Arcane"], &[], Some("The surge singed your hands before fading."))
                    .with_mood(-4),
            ),
            choice(
                "Suppress it and tell no one",
                o(0, 0, &[], &["Cautious"], &[], Some("You buried the strange gift deep inside.")),
            ),
        ],
    },
    GameEvent {
        id: "coming_of_age_trial",
        title: "Rite of Passage",
        text: "Local custom asks young folk to survive three days alone in the border hills.",
        min_age: 15,
        max_age: 20,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            check_choice(
                "Endure the wilds head-on",
                SkillCheck { stat: "endurance", difficulty: 7 },
                o(0, 0, &[("survival", 3)], &["Resilient"], &[], Some("You returned lean, weathered, and respected."))
                    .with_attrs(&[("endurance", 1)])
                    .with_fame(6),
                o(0, -12, &[("survival", 1)], &[], &[], Some("Cold rain and hunger cut your trial short."))
                    .with_mood(-5),
            ),
            choice(
                "Forage smartly along the river",
                o(10, 0, &[("survival", 2), ("farming", 1)], &[], &[], Some("You fished and gathered herbs with ease.")),
            ),
        ],
    },
    GameEvent {
        id: "smugglers_offer",
        title: "Lanterns at the Pier",
        text: "A hooded smuggler offers twenty gold if you guard a crate until dawn without asking questions.",
        min_age: 14,
        max_age: 25,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            check_choice(
                "Take the job and watch the shadows",
                SkillCheck { stat: "stealth", difficulty: 6 },
                o(35, 0, &[("stealth", 2)], &[], &[], Some("Dawn arrived without incident, and coin changed hands."))
                    .with_mood(3),
                o(0, -6, &[], &["Wanted"], &[], Some("The town watch spotted you and chased you through the docks."))
                    .with_fame(-3)
                    .with_mood(-8),
            ),
            choice(
                "Report the smuggler to the watch",
                o(15, 0, &[], &["Honest"], &[], Some("The captain rewarded your tip with silver."))
                    .with_fame(5),
            ),
            choice(
                "Refuse and walk home",
                o(0, 0, &[], &[], &[], Some("You left the pier to its secrets.")),
            ),
        ],
    },
    GameEvent {
        id: "wandering_bard",
        title: "The Wandering Bard",
        text: "A silver-tongued minstrel stays at the inn and invites you to join a night of song and wit.",
        min_age: 14,
        max_age: 26,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Learn the art of persuasion",
                o(0, 0, &[("charm", 3)], &[], &[], Some("You picked up cadence, timing, and charm."))
                    .with_attrs(&[("charisma", 1)])
                    .with_mood(6),
            ),
            choice(
                "Perform for tips",
                o(20, 0, &[("charm", 1)], &[], &[], Some("The tavern tossed copper and silver at your feet."))
                    .with_fame(3)
                    .with_mood(5),
            ),
            choice(
                "Buy the bard an ale (-5 gold)",
                o(-5, 0, &[("knowledge", 1)], &[], &[], Some("Over ale, the bard shared news from the capital."))
                    .with_fame(2)
                    .with_mood(6),
            ),
        ],
    },

    // ==================== ADULTHOOD & CAREERS (16-59) ====================
    GameEvent {
        id: "first_profession",
        title: "Choosing a Trade",
        text: "The time has come to choose how you will make your name and earn your keep.",
        min_age: 16,
        max_age: 59,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            choice(
                "Become a merchant",
                o(50, 0, &[("trading", 3)], &[], &[], Some("You opened your ledger as a merchant."))
                    .with_profession("Merchant")
                    .with_fame(3),
            ),
            choice(
                "Become a laborer",
                o(40, -2, &[("labor", 3)], &[], &[], Some("You took honest work as a laborer."))
                    .with_profession("Laborer")
                    .with_attrs(&[("strength", 1)]),
            ),
            choice(
                "Enlist as a soldier",
                o(35, -4, &[("combat", 3)], &["Brave"], &[], Some("You swore the soldier's oath."))
                    .with_profession("Soldier")
                    .with_fame(4),
            ),
            choice(
                "Study as a scholar",
                o(25, 0, &[("knowledge", 3)], &["Studious"], &[], Some("You entered the archive as a scholar."))
                    .with_profession("Scholar")
                    .with_attrs(&[("intellect", 1)]),
            ),
        ],
    },
    GameEvent {
        id: "guild_exam",
        title: "Guild Mastery Trial",
        text: "The Merchant Guild opens seats for senior factors. Only sharp traders pass the audit.",
        min_age: 22,
        max_age: 55,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 5,
        repeatable: false,
        choices: &[
            check_choice(
                "Sit the Guildmaster examination (-25 gold)",
                SkillCheck { stat: "trading", difficulty: 8 },
                o(75, 0, &[("trading", 4)], &["Guilded"], &[], Some("The guild seal is pressed into your wax: you are named Guildmaster."))
                    .with_profession("Guildmaster")
                    .with_fame(14)
                    .with_mood(10),
                o(-25, 0, &[("trading", 1)], &[], &[], Some("Your ledger fell short of the examiners' mark."))
                    .with_mood(-6),
            ),
            choice(
                "Remain independent",
                o(15, 0, &[("trading", 1)], &[], &[], Some("You kept your own counsel outside the guild walls.")),
            ),
        ],
    },
    GameEvent {
        id: "arcane_academy",
        title: "Conclave of the Silver Tower",
        text: "Word of your arcane gift reaches the Silver Tower. Envoys invite you to undergo testing.",
        min_age: 18,
        max_age: 55,
        require_trait: Some("Arcane"),
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            check_choice(
                "Attempt the Archmage thesis",
                SkillCheck { stat: "arcana", difficulty: 9 },
                o(80, 0, &[("arcana", 5), ("knowledge", 2)], &["Archmage"], &[], Some("The Conclave robed you as an Archmage of the Tower."))
                    .with_profession("Archmage")
                    .with_fame(20)
                    .with_mood(12),
                o(0, -10, &[("arcana", 2)], &[], &[], Some("Your wards collapsed mid-ritual, though the masters praised your nerve."))
                    .with_fame(4),
            ),
            choice(
                "Serve as a hedge-mage instead",
                o(30, 0, &[("arcana", 2)], &[], &[], Some("You kept your freedom and sold charms to travelers.")),
            ),
        ],
    },
    GameEvent {
        id: "romance",
        title: "A Suitor",
        text: "Someone has taken a genuine liking to you and asks for your hand.",
        min_age: 18,
        max_age: 59,
        require_trait: None,
        exclude_trait: Some("Married"),
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Marry them (-30 gold)",
                o(-30, 0, &[("charm", 2)], &["Married"], &[], Some("You wed beneath lanternlight."))
                    .with_mood(14)
                    .with_fame(3),
            ),
            choice(
                "Decline politely",
                o(0, 0, &[("charm", 1)], &[], &[], Some("You stayed single and focused on your own path.")),
            ),
            choice(
                "Court them slowly (-10 gold)",
                o(-10, 0, &[("charm", 2)], &[], &[], Some("You courted at leisure."))
                    .with_mood(6),
            ),
        ],
    },
    GameEvent {
        id: "family_blessing",
        title: "A Child's Cry",
        text: "Your household welcomes a new child, filling your home with noise and purpose.",
        min_age: 20,
        max_age: 48,
        require_trait: Some("Married"),
        exclude_trait: Some("Parent"),
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            choice(
                "Host a joyful naming feast (-20 gold)",
                o(-20, 0, &[("charm", 1)], &["Parent"], &[], Some("Friends and kin toasted the new heir."))
                    .with_mood(14)
                    .with_fame(4),
            ),
            choice(
                "Celebrate quietly at home",
                o(0, 0, &[], &["Parent"], &[], Some("You cradled the child beside the warm hearth."))
                    .with_mood(10),
            ),
        ],
    },
    GameEvent {
        id: "wanderlust",
        title: "Wanderlust",
        text: "The road calls, and distant lands beckon beyond the border stones.",
        min_age: 18,
        max_age: 59,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Set out on a long journey (-20 gold)",
                o(-20, -3, &[("survival", 2)], &["Traveler"], &[], Some("You traveled far across unfamiliar passes."))
                    .with_fame(4)
                    .with_mood(6),
            ),
            choice(
                "Stay close to home",
                o(10, 2, &[("farming", 1)], &[], &[], Some("You tended your own fields and stayed close to home.")),
            ),
            choice(
                "Take a short trip (-5 gold)",
                o(-5, 0, &[("survival", 1)], &[], &[], Some("You took a short trip to the coast."))
                    .with_mood(4),
            ),
        ],
    },
    GameEvent {
        id: "war_call",
        title: "The Call to War",
        text: "War breaks out along the frontier and conscription notices go up in every square.",
        min_age: 18,
        max_age: 45,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            check_choice(
                "Fight on the front line",
                SkillCheck { stat: "combat", difficulty: 8 },
                o(110, -14, &[("combat", 5)], &["Veteran", "Brave"], &[], Some("You held the breach and returned with spoils and glory."))
                    .with_fame(18)
                    .with_mood(6),
                o(30, -28, &[("combat", 2)], &["Veteran"], &[], Some("The campaign was brutal; you survived with deep scars."))
                    .with_fame(6)
                    .with_mood(-10),
            ),
            choice(
                "Flee to another land (-20 gold)",
                o(-20, 0, &[("stealth", 2)], &["Coward"], &[], Some("You slipped across the border in the night."))
                    .with_fame(-6)
                    .with_mood(-4),
            ),
            choice(
                "Pay to avoid service (-80 gold)",
                o(-80, 0, &[], &[], &[], Some("You bought your way out of the levy.")),
            ),
        ],
    },
    GameEvent {
        id: "border_skirmish",
        title: "Raiders on the Ridge",
        text: "Outriders spot a band of hill raiders closing on a merchant wagon.",
        min_age: 17,
        max_age: 55,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            check_choice(
                "Lead the defense",
                SkillCheck { stat: "combat", difficulty: 7 },
                o(45, -6, &[("combat", 3)], &["Brave"], &[], Some("You routed the raiders and saved the wagon."))
                    .with_fame(10)
                    .with_mood(6),
                o(0, -18, &[("combat", 1)], &[], &[], Some("The raiders broke your guard before fleeing into the fog."))
                    .with_mood(-6),
            ),
            choice(
                "Escort the wounded to safety",
                o(10, 0, &[("survival", 2)], &["Kind"], &[], Some("You guided the drivers down a hidden path."))
                    .with_fame(4),
            ),
        ],
    },
    GameEvent {
        id: "business_venture",
        title: "A Business Venture",
        text: "An opportunity to back a spice caravan across the Red Wastes appears.",
        min_age: 22,
        max_age: 59,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            check_choice(
                "Invest heavily (-50 gold)",
                SkillCheck { stat: "trading", difficulty: 7 },
                o(130, 0, &[("trading", 3)], &[], &[], Some("The caravan returned laden with saffron and silk!"))
                    .with_fame(6)
                    .with_mood(10),
                o(-50, 0, &[("trading", 1)], &[], &[], Some("Sandstorms delayed the caravan and ate your investment."))
                    .with_mood(-8),
            ),
            choice(
                "Pass on the risk",
                o(0, 0, &[], &["Prudent"], &[], Some("You kept your coin safely locked away.")),
            ),
            choice(
                "Split the stake with a partner (-25 gold)",
                o(15, 0, &[("trading", 2), ("charm", 1)], &[], &[], Some("You shared the risk and turned a modest profit.")),
            ),
        ],
    },
    GameEvent {
        id: "windfall",
        title: "A Windfall",
        text: "Fortune smiles: an unclaimed strongbox washes ashore with your seal.",
        min_age: 20,
        max_age: 59,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Keep every coin",
                o(100, 0, &[], &[], &[], Some("You kept the windfall.")).with_mood(6),
            ),
            choice(
                "Share half with the needy",
                o(50, 0, &[], &["Generous"], &[], Some("You shared your fortune with the poor."))
                    .with_fame(8)
                    .with_mood(10),
            ),
            choice(
                "Reinvest into trade (-20 gold)",
                o(-20, 0, &[("trading", 3)], &[], &[], Some("You rolled the coin straight into trade contracts.")),
            ),
        ],
    },
    GameEvent {
        id: "knight_path",
        title: "The Knight's Path",
        text: "Your courage is spoken of in the garrison. A knight offers to sponsor your vigil.",
        min_age: 18,
        max_age: 42,
        require_trait: Some("Brave"),
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            choice(
                "Train rigorously for knighthood",
                o(0, -5, &[("combat", 4)], &["Knight"], &[], Some("You knelt at dawn and rose a Knight."))
                    .with_profession("Knight")
                    .with_fame(15)
                    .with_mood(8),
            ),
            check_choice(
                "Enter the grand tournament",
                SkillCheck { stat: "combat", difficulty: 9 },
                o(120, -8, &[("combat", 3)], &["Champion"], &[], Some("You unhorsed three champions before the cheering stands!"))
                    .with_fame(20)
                    .with_mood(12),
                o(20, -14, &[("combat", 1)], &[], &[], Some("A splintered lance sent you into the dirt, though the crowd applauded."))
                    .with_fame(4),
            ),
            choice(
                "Decline the vigil",
                o(0, 0, &[], &[], &[], Some("You declined the knight's offer.")),
            ),
        ],
    },
    GameEvent {
        id: "plague_outbreak",
        title: "The Crimson Cough",
        text: "A dark sickness sweeps through the lower wards, shuttering shops and temples alike.",
        min_age: 16,
        max_age: 70,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            check_choice(
                "Tend the sick alongside the healers",
                SkillCheck { stat: "endurance", difficulty: 8 },
                o(20, -4, &[("knowledge", 2)], &["Compassionate"], &[], Some("You helped stem the outbreak without falling ill."))
                    .with_fame(12)
                    .with_mood(6),
                o(0, -22, &[], &[], &[], Some("The fever caught you too; weeks passed before you could stand."))
                    .with_fame(6)
                    .with_mood(-10),
            ),
            choice(
                "Seal your doors and wait it out (-15 gold)",
                o(-15, 2, &[], &[], &[], Some("You bought stores and stayed indoors until the bells fell silent.")),
            ),
            choice(
                "Flee to the high country",
                o(0, 0, &[("survival", 1)], &[], &[], Some("You camped in the pine ridges until spring.")),
            ),
        ],
    },
    GameEvent {
        id: "bandit_ambush",
        title: "Ambush in the Hollow",
        text: "Felled pines block the road ahead. Masked highwaymen step out with drawn bows.",
        min_age: 18,
        max_age: 62,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            check_choice(
                "Draw steel and break their line",
                SkillCheck { stat: "combat", difficulty: 8 },
                o(55, -8, &[("combat", 3)], &[], &[], Some("You cut down their leader and scattered the rest."))
                    .with_fame(8),
                o(-20, -22, &[], &[], &[], Some("You were wounded and forced to abandon a saddlebag."))
                    .with_mood(-8),
            ),
            check_choice(
                "Bluff that an armed escort rides behind you",
                SkillCheck { stat: "charisma", difficulty: 7 },
                o(0, 0, &[("charm", 2)], &[], &[], Some("The bandits hesitated and melted back into the brush."))
                    .with_fame(4),
                o(-25, 0, &[], &[], &[], Some("They called your bluff and relieved you of a pouch of silver."))
                    .with_mood(-5),
            ),
            choice(
                "Pay the toll (-30 gold)",
                o(-30, 0, &[], &[], &[], Some("You tossed them coin and rode on unharmed.")),
            ),
        ],
    },
    GameEvent {
        id: "noble_banquet",
        title: "The Baron's Banquet",
        text: "A gilded invitation arrives: the Baron is hosting nobles, captains, and guild leaders.",
        min_age: 20,
        max_age: 65,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 10,
        repeatable: true,
        choices: &[
            check_choice(
                "Charm the high table",
                SkillCheck { stat: "charisma", difficulty: 8 },
                o(60, 0, &[("charm", 3)], &[], &[], Some("The Baron toasted your wit and granted a patronage."))
                    .with_fame(14)
                    .with_mood(10),
                o(0, 0, &[("charm", 1)], &[], &[], Some("A spilled goblet drew snickers, though you recovered gracefully."))
                    .with_mood(-4),
            ),
            choice(
                "Strike quiet trade deals in the gallery (-15 gold)",
                o(-15, 0, &[("trading", 3)], &[], &[], Some("You secured two profitable supply contracts.")),
            ),
            choice(
                "Feast and enjoy the music",
                o(0, 4, &[], &[], &[], Some("You dined on venison and spiced pears.")).with_mood(8),
            ),
        ],
    },
    GameEvent {
        id: "ancient_dungeon",
        title: "The Sunken Vault",
        text: "Shepherds uncover a stone stair descending into a pre-empire vault.",
        min_age: 20,
        max_age: 58,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            check_choice(
                "Descend with torch and blade",
                SkillCheck { stat: "combat", difficulty: 9 },
                o(90, -10, &[("combat", 2), ("survival", 2)], &[], &[], Some("You slew the vault's guardian and claimed an ancient sunstone."))
                    .with_fame(16)
                    .with_item("sunstone_relic", "Ancient Sunstone", 1),
                o(20, -24, &[("survival", 2)], &[], &[], Some("A collapsing arch forced you to crawl back to the surface."))
                    .with_mood(-6),
            ),
            check_choice(
                "Disarm the rune-locks from the threshold",
                SkillCheck { stat: "intellect", difficulty: 8 },
                o(70, 0, &[("arcana", 3), ("knowledge", 2)], &[], &[], Some("You bypassed the wards and recovered a pristine relic."))
                    .with_fame(14)
                    .with_item("sunstone_relic", "Ancient Sunstone", 1),
                o(0, -10, &[("knowledge", 1)], &[], &[], Some("A frost ward snapped shut, sealing the inner chamber.")),
            ),
            choice(
                "Map the entrance and sell the location",
                o(30, 0, &[("knowledge", 1)], &[], &[], Some("A collector paid well for your survey map.")),
            ),
        ],
    },
    GameEvent {
        id: "dragon_sighting",
        title: "Shadow of Wyrmfire",
        text: "A young wyvern-drake nests on the basalt crags, burning flocks at dusk.",
        min_age: 22,
        max_age: 58,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 15,
        repeatable: false,
        choices: &[
            check_choice(
                "Hunt the beast in its lair",
                SkillCheck { stat: "combat", difficulty: 11 },
                o(200, -18, &[("combat", 5)], &["Dragonslayer"], &[], Some("You drove steel through its scales and took a drake-scale trophy!"))
                    .with_fame(40)
                    .with_mood(15)
                    .with_item("drake_scale", "Wyrmfire Scale", 1),
                o(0, -35, &[("combat", 2)], &["Scarred"], &[], Some("Dragonfire seared your cloak; only luck carried you down the crag."))
                    .with_fame(8)
                    .with_mood(-12),
            ),
            choice(
                "Organize watchtowers and evacuate the herds",
                o(25, 0, &[("survival", 2)], &[], &[], Some("Your warning bells saved dozens of lives."))
                    .with_fame(12),
            ),
        ],
    },
    GameEvent {
        id: "rival_duel",
        title: "A Challenge at Dawn",
        text: "An ambitious rival insults your honor in the square and names steel at sunrise.",
        min_age: 18,
        max_age: 55,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 5,
        repeatable: true,
        choices: &[
            check_choice(
                "Meet them at first light",
                SkillCheck { stat: "combat", difficulty: 8 },
                o(30, -5, &[("combat", 3)], &[], &[], Some("You disarmed your rival with three clean strokes."))
                    .with_fame(12)
                    .with_mood(8),
                o(0, -20, &[("combat", 1)], &[], &[], Some("Your rival's blade nicked your shoulder before seconds intervened."))
                    .with_fame(-4)
                    .with_mood(-8),
            ),
            choice(
                "Turn the crowd with a sharp jest",
                o(0, 0, &[("charm", 2)], &[], &[], Some("Laughter stripped your rival's anger of all teeth."))
                    .with_fame(6),
            ),
        ],
    },
    GameEvent {
        id: "bad_harvest",
        title: "The Lean Winter",
        text: "Early frost ruins the autumn grain, and bread prices triple across the province.",
        min_age: 18,
        max_age: 75,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Buy extra provisions (-25 gold)",
                o(-25, 4, &[], &[], &[], Some("Your pantry stayed stocked through the white months.")),
            ),
            choice(
                "Share grain with your neighbors (-40 gold)",
                o(-40, 0, &[], &["Generous"], &[], Some("The whole street remembered your kindness when spring came."))
                    .with_fame(12)
                    .with_mood(8),
            ),
            choice(
                "Ration tightly and endure",
                o(0, -8, &[("survival", 1)], &[], &[], Some("You tightened your belt and weathered the frost."))
                    .with_mood(-6),
            ),
        ],
    },
    GameEvent {
        id: "court_intrigue",
        title: "Whispers in the Gallery",
        text: "A courtier slips you a sealed cipher implicating the Treasurer in grain hoarding.",
        min_age: 24,
        max_age: 65,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 15,
        repeatable: true,
        choices: &[
            check_choice(
                "Decode the cipher and expose the plot",
                SkillCheck { stat: "intellect", difficulty: 9 },
                o(70, 0, &[("knowledge", 3)], &[], &[], Some("The Crown thanked you publicly and seized the hidden stores."))
                    .with_fame(18)
                    .with_mood(8),
                o(0, 0, &[("knowledge", 1)], &[], &[], Some("The cipher proved incomplete; the Treasurer dismissed the rumor."))
                    .with_mood(-5),
            ),
            choice(
                "Burn the letter and stay clear of politics",
                o(0, 0, &[], &["Prudent"], &[], Some("You let the court fight its own shadows.")),
            ),
        ],
    },
    GameEvent {
        id: "mysterious_merchant",
        title: "The Midnight Peddler",
        text: "A lantern-lit cart rolls into town after curfew, stocked with rare tonics and blades.",
        min_age: 18,
        max_age: 85,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Purchase a Healing Draught (-30 gold)",
                o(-30, 0, &[], &[], &[], Some("You stowed a glowing crimson draught in your pack."))
                    .with_item("healing_draught", "Healing Draught", 1),
            ),
            choice(
                "Haggle for strange curios (-15 gold)",
                o(-15, 0, &[("trading", 2), ("arcana", 1)], &[], &[], Some("You bargained down the peddler and learned rare lore.")),
            ),
            choice(
                "Pass by in the dark",
                o(0, 0, &[], &[], &[], Some("You kept your coin and walked on.")),
            ),
        ],
    },
    GameEvent {
        id: "sea_voyage",
        title: "Voyage to the Sapphire Isles",
        text: "A merchant brig needs capable hands and passengers for a summer crossing.",
        min_age: 18,
        max_age: 58,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            check_choice(
                "Navigate through the gale",
                SkillCheck { stat: "survival", difficulty: 7 },
                o(85, -3, &[("survival", 3), ("trading", 1)], &["Traveler"], &[], Some("You brought the brig safely into harbor with exotic cargo."))
                    .with_fame(10)
                    .with_mood(8),
                o(15, -14, &[("survival", 1)], &[], &[], Some("The gale snapped the mainmast, though the crew limped ashore."))
                    .with_mood(-6),
            ),
            choice(
                "Stay ashore and invest in cargo (-25 gold)",
                o(35, 0, &[("trading", 2)], &[], &[], Some("Your share of the spice cargo sold cleanly at the docks.")),
            ),
        ],
    },
    GameEvent {
        id: "cursed_shrine",
        title: "The Weeping Obelisk",
        text: "Deep in the marsh stands a black obelisk offering power to whoever touches its stone.",
        min_age: 20,
        max_age: 70,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            check_choice(
                "Wrest wisdom from the obelisk",
                SkillCheck { stat: "arcana", difficulty: 8 },
                o(0, -6, &[("arcana", 4)], &[], &[], Some("Dark runes bent to your will and sharpened your mind."))
                    .with_attrs(&[("intellect", 2)])
                    .with_fame(10),
                o(0, -18, &[], &["Cursed"], &[], Some("A chill seeped into your bones as the stone went silent."))
                    .with_mood(-12),
            ),
            choice(
                "Smash the altar with iron",
                o(0, -4, &[("combat", 2)], &["Brave"], &[], Some("You shattered the dark stone and cleansed the marsh."))
                    .with_fame(10)
                    .with_mood(6),
            ),
            choice(
                "Leave the marsh behind",
                o(0, 0, &[], &[], &[], Some("You turned away from the whispering stone.")),
            ),
        ],
    },

    // ==================== SPECIES & FAME MILESTONES ====================
    GameEvent {
        id: "elven_starlight_vigil",
        title: "Vigil of the Silver Boughs",
        text: "Under a rare alignment of stars, elders of the Elven groves gather to sing the old songs.",
        min_age: 35,
        max_age: 160,
        require_trait: None,
        exclude_trait: None,
        require_species: Some("Elf"),
        min_fame: 0,
        repeatable: false,
        choices: &[
            choice(
                "Keep the three-night vigil",
                o(0, 8, &[("arcana", 3), ("knowledge", 2)], &["Star-Blessed"], &[], Some("Starlight lingered in your eyes long after dawn."))
                    .with_attrs(&[("intellect", 1), ("charisma", 1)])
                    .with_fame(14)
                    .with_mood(12),
            ),
            choice(
                "Listen from the outer glade",
                o(0, 4, &[("charm", 2)], &[], &[], Some("The ancient harmonies steadied your heart."))
                    .with_mood(8),
            ),
        ],
    },
    GameEvent {
        id: "dwarven_masterwork",
        title: "The Deep Forge",
        text: "A master smith of the mountain halls invites you to temper a blade in dragon-coal embers.",
        min_age: 28,
        max_age: 120,
        require_trait: None,
        exclude_trait: None,
        require_species: Some("Dwarf"),
        min_fame: 0,
        repeatable: false,
        choices: &[
            choice(
                "Forge a runed steel blade (-30 gold)",
                o(-30, 0, &[("craft", 4), ("combat", 2)], &["Runesmith"], &[], Some("You hammered a masterwork blade from glowing ore."))
                    .with_attrs(&[("strength", 1)])
                    .with_fame(14)
                    .with_item("steel_blade", "Steel Blade", 1),
            ),
            choice(
                "Stoke the bellows for a share of coin",
                o(45, -2, &[("craft", 2)], &[], &[], Some("Your endurance kept the forge roaring all night."))
                    .with_attrs(&[("endurance", 1)]),
            ),
        ],
    },
    GameEvent {
        id: "royal_summons",
        title: "Summons of the Crown",
        text: "Your deeds echo across the realm. Royal heralds arrive bearing the King's seal.",
        min_age: 25,
        max_age: 150,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 50,
        repeatable: false,
        choices: &[
            choice(
                "Accept a Seat on the High Council",
                o(150, 0, &[("charm", 2), ("knowledge", 2)], &["Noble"], &[], Some("You took your seat beside the throne as a living legend."))
                    .with_fame(30)
                    .with_mood(15),
            ),
            choice(
                "Request a royal charter for the people",
                o(50, 0, &[], &["Beloved"], &[], Some("Bards sang your name in every tavern across the kingdom."))
                    .with_fame(35)
                    .with_mood(15),
            ),
        ],
    },

    // ==================== ELDER YEARS (60+) ====================
    GameEvent {
        id: "retirement",
        title: "Retirement",
        text: "The time has come to lay down your daily toil and choose how your later years will unfold.",
        min_age: 60,
        max_age: 90,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            choice(
                "Rest at last",
                o(0, 6, &[], &[], &[], Some("You laid down your burdens and rested."))
                    .with_profession("Retired")
                    .with_mood(8),
            ),
            choice(
                "Mentor the young",
                o(0, 0, &[("knowledge", 2)], &["Wise"], &[], Some("You mentored the next generation."))
                    .with_profession("Retired")
                    .with_fame(8)
                    .with_mood(8),
            ),
            choice(
                "Tend a quiet garden (-5 gold)",
                o(-5, 5, &[("farming", 2)], &[], &[], Some("You tended herbs and roses in the sun."))
                    .with_profession("Retired")
                    .with_mood(10),
            ),
        ],
    },
    GameEvent {
        id: "passing_wisdom",
        title: "Passing Wisdom",
        text: "Young travelers gather at your porch to hear how the world was won and weathered.",
        min_age: 60,
        max_age: 179,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Write a memoir",
                o(20, 0, &[("knowledge", 2)], &["Author"], &[], Some("Copies of your memoir circulated far and wide."))
                    .with_fame(8)
                    .with_mood(6),
            ),
            choice(
                "Teach the village children",
                o(0, 0, &[("charm", 2)], &["Wise"], &[], Some("You taught the children by the oak tree."))
                    .with_fame(5)
                    .with_mood(8),
            ),
            choice(
                "Keep your counsel",
                o(0, 2, &[], &[], &[], Some("You watched the evening sky in peaceful silence.")),
            ),
        ],
    },
    GameEvent {
        id: "aging_ailment",
        title: "An Ailment",
        text: "Winter brings stiff joints and a stubborn cough that lingers.",
        min_age: 60,
        max_age: 179,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Rest and recover",
                o(0, 8, &[], &[], &[], Some("You rested through the illness.")),
            ),
            choice(
                "Stubbornly push on",
                o(0, -8, &[], &["Tough"], &[], Some("You pushed through the illness.")),
            ),
            choice(
                "Pay a master healer (-30 gold)",
                o(-30, 14, &[], &[], &[], Some("The healer's tonic restored your strength."))
                    .with_mood(6),
            ),
        ],
    },
    GameEvent {
        id: "legacy",
        title: "Your Legacy",
        text: "You weigh what monument or memory your name will leave behind.",
        min_age: 68,
        max_age: 179,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: false,
        choices: &[
            choice(
                "Endow a temple shrine (-50 gold)",
                o(-50, 0, &[], &["Generous"], &[], Some("Your endowment carved your name into the temple pillars."))
                    .with_fame(18)
                    .with_mood(10),
            ),
            choice(
                "Hoard your wealth",
                o(0, 0, &[], &["Miser"], &[], Some("You counted your chests behind bolted doors."))
                    .with_fame(-4),
            ),
            choice(
                "Provide for kin (-30 gold)",
                o(-30, 0, &[], &["Family"], &[], Some("You secured land and coin for those who follow."))
                    .with_fame(10)
                    .with_mood(10),
            ),
        ],
    },
    GameEvent {
        id: "reflection",
        title: "Reflection",
        text: "On a still autumn evening, you look back across the long road of your life.",
        min_age: 65,
        max_age: 179,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Feel proud of the road walked",
                o(0, 3, &[], &["Content"], &[], Some("You looked back with quiet pride."))
                    .with_mood(10),
            ),
            choice(
                "Dwell on old regrets",
                o(0, -3, &[], &["Regretful"], &[], Some("Old ghosts lingered in the twilight."))
                    .with_mood(-8),
            ),
            choice(
                "Make peace with everything",
                o(0, 5, &[], &["At Peace"], &[], Some("You made peace with the turning of the world."))
                    .with_mood(12),
            ),
        ],
    },
    GameEvent {
        id: "elder_harvest_festival",
        title: "Toast of the Elders",
        text: "The town raises a lantern parade in honor of its eldest citizens.",
        min_age: 72,
        max_age: 179,
        require_trait: None,
        exclude_trait: None,
        require_species: None,
        min_fame: 0,
        repeatable: true,
        choices: &[
            choice(
                "Speak at the town square",
                o(0, 2, &[("charm", 1)], &[], &[], Some("Your blessing drew warm cheers beneath the lanterns."))
                    .with_fame(8)
                    .with_mood(10),
            ),
            choice(
                "Gift silver to the young apprentices (-15 gold)",
                o(-15, 2, &[], &["Generous"], &[], Some("You pressed silver into eager hands."))
                    .with_fame(10)
                    .with_mood(10),
            ),
        ],
    },
];
