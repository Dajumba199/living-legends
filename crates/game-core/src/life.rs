//! Gameplay rules: a data-driven event table and the year tick.
//!
//! Pure functions over `&mut GameState` — no I/O, no async, no printing, and no
//! randomness except through `state.rng`. Same seed + same choices = same life,
//! byte for byte.

use serde::Serialize;

use crate::state::{GameState, LifeEvent};

/// A deterministic outcome applied when a choice is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Outcome {
    pub gold_delta: i64,
    pub health_delta: i64,
    pub skill_deltas: &'static [(&'static str, i64)],
    pub add_traits: &'static [&'static str],
    pub remove_traits: &'static [&'static str],
    pub set_profession: Option<&'static str>,
    /// Optional line appended to the event log when this choice is taken.
    pub log: Option<&'static str>,
}

impl Outcome {
    const fn with_profession(mut self, profession: &'static str) -> Self {
        self.set_profession = Some(profession);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub label: &'static str,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GameEvent {
    pub id: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    /// Inclusive age range (years) in which the event can fire.
    pub min_age: u32,
    pub max_age: u32,
    /// Optional trait the character must have for the event to fire.
    pub require_trait: Option<&'static str>,
    /// Optional trait that prevents the event from firing.
    pub exclude_trait: Option<&'static str>,
    /// Whether this event may fire more than once in a character's life.
    pub repeatable: bool,
    pub choices: &'static [Choice],
}

/// An event waiting for the player's choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PendingEvent {
    pub event: &'static GameEvent,
}

const fn o(
    gold_delta: i64,
    health_delta: i64,
    skill_deltas: &'static [(&'static str, i64)],
    add_traits: &'static [&'static str],
    remove_traits: &'static [&'static str],
    log: Option<&'static str>,
) -> Outcome {
    Outcome {
        gold_delta,
        health_delta,
        skill_deltas,
        add_traits,
        remove_traits,
        set_profession: None,
        log,
    }
}

const fn choice(label: &'static str, outcome: Outcome) -> Choice {
    Choice { label, outcome }
}

/// Minimum years between two occurrences of the same event id (0 = no limit).
///
/// Kept as a table instead of a `GameEvent` field so the existing event
/// literals stay untouched.
const EVENT_COOLDOWN_YEARS: &[(&str, u32)] = &[
    ("childhood_fever", 4),
    ("school_days", 2),
    ("market_errand", 3),
    ("village_bully", 4),
    ("chores_at_home", 3),
    ("winter_cough", 5),
    ("romance", 3),
    ("wanderlust", 4),
    ("war_call", 6),
    ("business_venture", 5),
    ("windfall", 6),
    ("passing_wisdom", 5),
    ("aging_ailment", 4),
    ("reflection", 5),
];

/// Names drawn when a life gains a spouse or a child. The index comes from
/// `state.rng`, so the same seed still produces the same family.
const SPOUSE_NAMES: &[&str] = &[
    "Aster", "Bram", "Cael", "Dara", "Edda", "Fen", "Gale", "Hale", "Ines", "Jori",
];
const CHILD_NAMES: &[&str] = &[
    "Rowan", "Wren", "Aldo", "Mira", "Tam", "Lin", "Osric", "Sera", "Fael", "Nim",
];

/// The event table, spread across childhood, adulthood and old age.
static EVENTS: &[GameEvent] = &[
    // ---- Childhood ----
    GameEvent {
        id: "first_steps",
        title: "First Steps",
        text: "As a toddler you take your first wobbly steps.",
        min_age: 1,
        max_age: 4,
        require_trait: None,
        exclude_trait: None,
        repeatable: false,
        choices: &[
            choice(
                "Practice until you walk",
                o(
                    0,
                    2,
                    &[("mobility", 2)],
                    &[],
                    &[],
                    Some("You walked early."),
                ),
            ),
            choice(
                "Crawl everywhere",
                o(
                    0,
                    0,
                    &[("mobility", 1)],
                    &["Cautious"],
                    &[],
                    Some("You took your time."),
                ),
            ),
            choice(
                "Cry until carried",
                o(
                    0,
                    0,
                    &[],
                    &["Pampered"],
                    &[],
                    Some("You were carried everywhere."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "sibling_arrives",
        title: "A New Arrival",
        text: "A baby brother or sister is born into the household.",
        min_age: 2,
        max_age: 5,
        require_trait: None,
        exclude_trait: None,
        repeatable: false,
        choices: &[
            choice(
                "Help with the baby",
                o(
                    0,
                    0,
                    &[("charm", 1)],
                    &["Nurturing"],
                    &[],
                    Some("You learned to care for someone smaller than you."),
                ),
            ),
            choice(
                "Demand your old place",
                o(
                    0,
                    0,
                    &[],
                    &["Jealous"],
                    &[],
                    Some("You sulked until the household gave in."),
                ),
            ),
            choice(
                "Ignore the crying",
                o(
                    0,
                    0,
                    &[("stealth", 1)],
                    &["Detached"],
                    &[],
                    Some("You learned to slip away from noise."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "stray_dog",
        title: "The Stray Dog",
        text: "A thin dog follows you home from the fields.",
        min_age: 3,
        max_age: 6,
        require_trait: None,
        exclude_trait: None,
        repeatable: false,
        choices: &[
            choice(
                "Feed it your scraps",
                o(
                    0,
                    0,
                    &[("charm", 1)],
                    &["Kind"],
                    &[],
                    Some("The dog guarded your door for years."),
                ),
            ),
            choice(
                "Keep it as your own",
                o(
                    0,
                    1,
                    &[("mobility", 1)],
                    &["Companion"],
                    &[],
                    Some("You and the dog went everywhere together."),
                ),
            ),
            choice(
                "Chase it off",
                o(
                    0,
                    0,
                    &[("combat", 1)],
                    &[],
                    &[],
                    Some("You learned that kindness is a choice you can refuse."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "winter_cough",
        title: "Winter Cough",
        text: "The cold settles in your chest and will not leave.",
        min_age: 4,
        max_age: 11,
        require_trait: None,
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Stay in bed for the season",
                o(
                    0,
                    6,
                    &[],
                    &[],
                    &[],
                    Some("You lost a season but healed well."),
                ),
            ),
            choice(
                "Play outside anyway",
                o(
                    0,
                    -7,
                    &[("mobility", 1)],
                    &[],
                    &[],
                    Some("You coughed through the year but never stayed indoors."),
                ),
            ),
            choice(
                "Buy the herbalist's tonic",
                o(
                    -5,
                    12,
                    &[],
                    &[],
                    &[],
                    Some("The tonic tasted foul and worked."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "market_errand",
        title: "Market Errand",
        text: "You are sent to the market alone for the first time with a few coins.",
        min_age: 5,
        max_age: 8,
        require_trait: None,
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Count every coin twice",
                o(
                    0,
                    0,
                    &[("knowledge", 2)],
                    &["Prudent"],
                    &[],
                    Some("You came home with the exact change and a lesson in numbers."),
                ),
            ),
            choice(
                "Pocket a coin for yourself",
                o(
                    3,
                    0,
                    &[("stealth", 1)],
                    &["Sneaky"],
                    &[],
                    Some("Nobody counted the coins that day."),
                ),
            ),
            choice(
                "Ask the merchant a hundred questions",
                o(
                    0,
                    0,
                    &[("charm", 1), ("knowledge", 1)],
                    &["Curious"],
                    &[],
                    Some("The merchant enjoyed the company and answered every question."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "village_bully",
        title: "The Village Bully",
        text: "The smith's son decides you are easy sport.",
        min_age: 6,
        max_age: 9,
        require_trait: None,
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Stand your ground",
                o(
                    0,
                    -4,
                    &[("combat", 2)],
                    &["Brave"],
                    &[],
                    Some("You took the beating and kept your feet."),
                ),
            ),
            choice(
                "Tell the elders",
                o(
                    0,
                    0,
                    &[("knowledge", 1)],
                    &["Prudent"],
                    &[],
                    Some("The elders spoke to his father. The beatings stopped."),
                ),
            ),
            choice(
                "Make him laugh instead",
                o(
                    0,
                    0,
                    &[("charm", 2)],
                    &["Gregarious"],
                    &[],
                    Some("He became your friend, to everyone's surprise."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "secret_in_the_woods",
        title: "A Secret in the Woods",
        text: "Tracks lead into the treeline behind the village; nobody knows what made them.",
        min_age: 7,
        max_age: 10,
        require_trait: None,
        exclude_trait: None,
        repeatable: false,
        choices: &[
            choice(
                "Follow the tracks",
                o(
                    0,
                    -2,
                    &[("mobility", 2)],
                    &["Curious"],
                    &[],
                    Some("You found an old shrine the village had forgotten."),
                ),
            ),
            choice(
                "Mark the spot and go home",
                o(
                    0,
                    0,
                    &[("knowledge", 1)],
                    &["Cautious"],
                    &[],
                    Some("You told the hunters exactly where to look."),
                ),
            ),
            choice(
                "Run back without looking",
                o(
                    0,
                    0,
                    &[],
                    &["Timid"],
                    &[],
                    Some("You never went into those trees again."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "chores_at_home",
        title: "Chores at Home",
        text: "The household work now falls partly on you.",
        min_age: 8,
        max_age: 11,
        require_trait: None,
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Do them without a word",
                o(
                    2,
                    0,
                    &[],
                    &["Disciplined"],
                    &[],
                    Some("Your steadiness was noticed."),
                ),
            ),
            choice(
                "Bargain for a wage",
                o(
                    4,
                    0,
                    &[("charm", 1)],
                    &["Shrewd"],
                    &[],
                    Some("You got paid for work that used to be free."),
                ),
            ),
            choice(
                "Slip away to play",
                o(
                    0,
                    1,
                    &[("mobility", 1)],
                    &["Carefree"],
                    &[],
                    Some("The chores waited; the afternoon did not."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "wandering_bard",
        title: "The Wandering Bard",
        text: "A bard with a lute and worn boots stops at the village inn.",
        min_age: 9,
        max_age: 12,
        require_trait: None,
        exclude_trait: None,
        repeatable: false,
        choices: &[
            choice(
                "Listen to every tale",
                o(
                    0,
                    0,
                    &[("knowledge", 2), ("charm", 1)],
                    &[],
                    &[],
                    Some("You memorised the songs of a hundred places."),
                ),
            ),
            choice(
                "Ask him to teach you the lute",
                o(
                    0,
                    0,
                    &[("charm", 2)],
                    &["Musical"],
                    &[],
                    Some("He left you a lute and three chords to practise."),
                ),
            ),
            choice(
                "Lift his purse while he plays",
                o(
                    6,
                    -1,
                    &[("stealth", 2)],
                    &["Sneaky"],
                    &[],
                    Some("The purse was light, but the lesson was not."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "first_coin",
        title: "First Coin Earned",
        text: "The harvest is heavy and the farmer needs extra hands.",
        min_age: 10,
        max_age: 12,
        require_trait: None,
        exclude_trait: None,
        repeatable: false,
        choices: &[
            choice(
                "Work the whole harvest",
                o(
                    5,
                    -2,
                    &[("combat", 1)],
                    &["Diligent"],
                    &[],
                    Some("You earned your first wage in sweat."),
                ),
            ),
            choice(
                "Sell wild berries at the roadside",
                o(
                    3,
                    0,
                    &[("knowledge", 1), ("charm", 1)],
                    &["Shrewd"],
                    &[],
                    Some("You learned what a customer wants before you pick it."),
                ),
            ),
            choice(
                "Spend the day playing",
                o(
                    0,
                    1,
                    &[("mobility", 1)],
                    &["Carefree"],
                    &[],
                    Some("You stayed a child one year longer."),
                ),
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
        repeatable: true,
        choices: &[
            choice(
                "Study hard",
                o(
                    0,
                    0,
                    &[("knowledge", 2)],
                    &[],
                    &[],
                    Some("You studied diligently."),
                ),
            ),
            choice(
                "Make friends",
                o(
                    0,
                    0,
                    &[("charm", 1)],
                    &["Gregarious"],
                    &[],
                    Some("You made many friends."),
                ),
            ),
            choice(
                "Skip lessons",
                o(
                    0,
                    -2,
                    &[("stealth", 1)],
                    &["Sneaky"],
                    &[],
                    Some("You skipped lessons to explore."),
                ),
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
        repeatable: true,
        choices: &[
            choice(
                "Rest and recover",
                o(0, 8, &[], &[], &[], Some("You rested and recovered.")),
            ),
            choice(
                "Tough it out",
                o(
                    0,
                    -6,
                    &[],
                    &["Tough"],
                    &[],
                    Some("You gritted through the fever."),
                ),
            ),
            choice(
                "Take a bitter remedy",
                o(
                    -10,
                    12,
                    &[],
                    &[],
                    &[],
                    Some("The healer's remedy cost coin but worked."),
                ),
            ),
        ],
    },
    // ---- Adulthood ----
    GameEvent {
        id: "apprenticeship",
        title: "An Apprenticeship",
        text: "A master offers to take you on as an apprentice.",
        min_age: 13,
        max_age: 20,
        require_trait: None,
        exclude_trait: None,
        repeatable: false,
        choices: &[
            choice(
                "Accept",
                o(
                    10,
                    0,
                    &[("craft", 3)],
                    &[],
                    &[],
                    Some("You became an apprentice."),
                )
                .with_profession("Apprentice"),
            ),
            choice(
                "Refuse and learn alone",
                o(
                    0,
                    0,
                    &[("craft", 1)],
                    &["Independent"],
                    &[],
                    Some("You taught yourself."),
                ),
            ),
            choice(
                "Demand a wage",
                o(
                    30,
                    0,
                    &[("craft", 1)],
                    &["Greedy"],
                    &[],
                    Some("You negotiated a wage."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "first_profession",
        title: "Choosing a Trade",
        text: "The time has come to choose how you will earn a living.",
        min_age: 16,
        max_age: 59,
        require_trait: None,
        exclude_trait: None,
        repeatable: false,
        choices: &[
            choice(
                "Become a merchant",
                o(
                    50,
                    0,
                    &[("trading", 2)],
                    &[],
                    &[],
                    Some("You became a merchant."),
                )
                .with_profession("Merchant"),
            ),
            choice(
                "Become a laborer",
                o(
                    40,
                    -2,
                    &[("labor", 2)],
                    &[],
                    &[],
                    Some("You toiled as a laborer."),
                )
                .with_profession("Laborer"),
            ),
            choice(
                "Enlist as a soldier",
                o(
                    30,
                    -5,
                    &[("combat", 2)],
                    &["Brave"],
                    &[],
                    Some("You enlisted as a soldier."),
                )
                .with_profession("Soldier"),
            ),
        ],
    },
    GameEvent {
        id: "romance",
        title: "A Suitor",
        text: "Someone has taken a liking to you.",
        min_age: 18,
        max_age: 59,
        require_trait: None,
        exclude_trait: Some("Married"),
        repeatable: true,
        choices: &[
            choice(
                "Marry them",
                o(
                    -30,
                    0,
                    &[("charm", 1)],
                    &["Married"],
                    &[],
                    Some("You married."),
                ),
            ),
            choice(
                "Decline politely",
                o(0, 0, &[("charm", 1)], &[], &[], Some("You stayed single.")),
            ),
            choice(
                "Court them slowly",
                o(
                    -10,
                    0,
                    &[("charm", 2)],
                    &[],
                    &[],
                    Some("You courted at leisure."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "wanderlust",
        title: "Wanderlust",
        text: "The road calls, and distant lands beckon.",
        min_age: 18,
        max_age: 59,
        require_trait: None,
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Set out on a long journey",
                o(
                    -20,
                    -3,
                    &[("survival", 2)],
                    &["Traveler"],
                    &[],
                    Some("You traveled far."),
                ),
            ),
            choice(
                "Stay close to home",
                o(
                    10,
                    2,
                    &[("farming", 1)],
                    &[],
                    &[],
                    Some("You stayed close to home."),
                ),
            ),
            choice(
                "Take a short trip",
                o(
                    -5,
                    0,
                    &[("survival", 1)],
                    &[],
                    &[],
                    Some("You took a short trip."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "war_call",
        title: "The Call to War",
        text: "War breaks out and conscription notices go up.",
        min_age: 18,
        max_age: 40,
        require_trait: None,
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Fight for your home",
                o(
                    100,
                    -14,
                    &[("combat", 5)],
                    &["Veteran", "Brave"],
                    &[],
                    Some("You fought in the war."),
                ),
            ),
            choice(
                "Flee to another land",
                o(
                    -20,
                    0,
                    &[("stealth", 2)],
                    &["Coward"],
                    &[],
                    Some("You fled the war."),
                ),
            ),
            choice(
                "Pay to avoid service",
                o(-80, 0, &[], &[], &[], Some("You bought your way out.")),
            ),
        ],
    },
    GameEvent {
        id: "business_venture",
        title: "A Business Venture",
        text: "An opportunity to invest in a trading caravan appears.",
        min_age: 25,
        max_age: 59,
        require_trait: None,
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Invest your savings",
                o(
                    -50,
                    0,
                    &[("trading", 3)],
                    &[],
                    &[],
                    Some("You invested in a caravan."),
                ),
            ),
            choice(
                "Pass on it",
                o(
                    0,
                    0,
                    &[],
                    &["Prudent"],
                    &[],
                    Some("You kept your savings safe."),
                ),
            ),
            choice(
                "Find a partner",
                o(
                    -25,
                    0,
                    &[("trading", 2), ("charm", 1)],
                    &[],
                    &[],
                    Some("You found a business partner."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "windfall",
        title: "A Windfall",
        text: "Fortune smiles: you come into unexpected coin.",
        min_age: 20,
        max_age: 59,
        require_trait: None,
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Keep it all",
                o(100, 0, &[], &[], &[], Some("You kept the windfall.")),
            ),
            choice(
                "Share it with the needy",
                o(
                    50,
                    0,
                    &[],
                    &["Generous"],
                    &[],
                    Some("You shared your fortune."),
                ),
            ),
            choice(
                "Invest it",
                o(
                    -20,
                    0,
                    &[("trading", 2)],
                    &[],
                    &[],
                    Some("You invested the windfall."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "knight_path",
        title: "The Knight's Path",
        text: "Your courage is known. A knight offers to train you.",
        min_age: 18,
        max_age: 40,
        require_trait: Some("Brave"),
        exclude_trait: None,
        repeatable: false,
        choices: &[
            choice(
                "Train rigorously",
                o(
                    0,
                    -5,
                    &[("combat", 4)],
                    &["Knight"],
                    &[],
                    Some("You trained as a knight."),
                )
                .with_profession("Knight"),
            ),
            choice(
                "Enter the tournament",
                o(
                    80,
                    -8,
                    &[("combat", 2)],
                    &[],
                    &[],
                    Some("You rode in a tournament."),
                ),
            ),
            choice(
                "Decline the offer",
                o(
                    0,
                    0,
                    &[],
                    &[],
                    &[],
                    Some("You declined the knight's offer."),
                ),
            ),
        ],
    },
    // ---- Adulthood: reachable only with something bought ----
    GameEvent {
        id: "first_child",
        title: "A Child Is Born",
        text: "The household grows by one small, loud person.",
        min_age: 20,
        max_age: 45,
        require_trait: Some("Married"),
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Raise the child yourself",
                o(
                    -10,
                    -2,
                    &[("charm", 1)],
                    &["Nurturing"],
                    &[],
                    Some("You raised the child at your own table."),
                ),
            ),
            choice(
                "Let the household help",
                o(
                    -5,
                    0,
                    &[],
                    &[],
                    &[],
                    Some("The household carried the child alongside you."),
                ),
            ),
            choice(
                "Keep working, see them at night",
                o(
                    0,
                    -1,
                    &[("craft", 1)],
                    &[],
                    &[],
                    Some("You worked, and the child grew anyway."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "mounted_courier",
        title: "The Northern Road",
        text: "A rider is wanted to carry letters north. Only someone with a horse can take it.",
        min_age: 16,
        max_age: 55,
        require_trait: Some("Mounted"),
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Ride the long route",
                o(
                    25,
                    -3,
                    &[("mobility", 2)],
                    &[],
                    &[],
                    Some("You carried letters for a season and came back with coin."),
                ),
            ),
            choice(
                "Race the other riders",
                o(
                    10,
                    -6,
                    &[("combat", 1)],
                    &["Bold"],
                    &[],
                    Some("You lost the race and won a reputation."),
                ),
            ),
            choice(
                "Rest at the inn instead",
                o(
                    -5,
                    6,
                    &[],
                    &[],
                    &[],
                    Some("You paid for a warm bed and slept."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "bandit_road",
        title: "Bandits on the Road",
        text: "Three men step out of the hedgerow and ask for your purse.",
        min_age: 18,
        max_age: 60,
        require_trait: Some("Armed"),
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Draw your blade",
                o(
                    20,
                    -8,
                    &[("combat", 2)],
                    &["Veteran"],
                    &[],
                    Some("You drove them off and kept their takings."),
                ),
            ),
            choice(
                "Pay the toll",
                o(-15, 0, &[], &[], &[], Some("You paid and kept your skin.")),
            ),
            choice(
                "Run for it",
                o(
                    0,
                    -4,
                    &[("mobility", 1)],
                    &[],
                    &[],
                    Some("You outran them, barely."),
                ),
            ),
        ],
    },
    // ---- Old age ----
    GameEvent {
        id: "retirement",
        title: "Retirement",
        text: "The time has come to lay down your work.",
        min_age: 60,
        max_age: 75,
        require_trait: None,
        exclude_trait: None,
        repeatable: false,
        choices: &[
            choice(
                "Rest at last",
                o(0, 6, &[], &[], &[], Some("You rested at last.")).with_profession("Retired"),
            ),
            choice(
                "Mentor the young",
                o(
                    0,
                    0,
                    &[("knowledge", 1)],
                    &["Wise"],
                    &[],
                    Some("You mentored the young."),
                )
                .with_profession("Retired"),
            ),
            choice(
                "Tend a garden",
                o(
                    -5,
                    4,
                    &[("farming", 1)],
                    &[],
                    &[],
                    Some("You tended a garden."),
                )
                .with_profession("Retired"),
            ),
        ],
    },
    GameEvent {
        id: "passing_wisdom",
        title: "Passing Wisdom",
        text: "The young seek your stories and counsel.",
        min_age: 60,
        max_age: 119,
        require_trait: None,
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Write a memoir",
                o(
                    0,
                    0,
                    &[("knowledge", 2)],
                    &["Author"],
                    &[],
                    Some("You wrote your memoir."),
                ),
            ),
            choice(
                "Teach the children",
                o(
                    0,
                    0,
                    &[("charm", 1)],
                    &["Wise"],
                    &[],
                    Some("You taught the children."),
                ),
            ),
            choice(
                "Keep to yourself",
                o(0, 0, &[], &[], &[], Some("You kept your counsel.")),
            ),
        ],
    },
    GameEvent {
        id: "aging_ailment",
        title: "An Ailment",
        text: "Age brings aches and a stubborn illness.",
        min_age: 60,
        max_age: 119,
        require_trait: None,
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Rest and recover",
                o(0, 8, &[], &[], &[], Some("You rested through the illness.")),
            ),
            choice(
                "Stubbornly push on",
                o(
                    0,
                    -8,
                    &[],
                    &["Tough"],
                    &[],
                    Some("You pushed through the illness."),
                ),
            ),
            choice(
                "Pay a healer",
                o(
                    -30,
                    12,
                    &[],
                    &[],
                    &[],
                    Some("The healer eased your ailment."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "legacy",
        title: "Your Legacy",
        text: "You think about what you will leave behind.",
        min_age: 70,
        max_age: 119,
        require_trait: None,
        exclude_trait: None,
        repeatable: false,
        choices: &[
            choice(
                "Donate to the temple",
                o(
                    -50,
                    0,
                    &[],
                    &["Generous"],
                    &[],
                    Some("You gave to the temple."),
                ),
            ),
            choice(
                "Hoard your wealth",
                o(0, 0, &[], &["Miser"], &[], Some("You hoarded your wealth.")),
            ),
            choice(
                "Provide for kin",
                o(
                    -30,
                    0,
                    &[],
                    &["Family"],
                    &[],
                    Some("You provided for your kin."),
                ),
            ),
        ],
    },
    GameEvent {
        id: "reflection",
        title: "Reflection",
        text: "You look back on the long road of your life.",
        min_age: 65,
        max_age: 119,
        require_trait: None,
        exclude_trait: None,
        repeatable: true,
        choices: &[
            choice(
                "Feel proud",
                o(
                    0,
                    3,
                    &[],
                    &["Content"],
                    &[],
                    Some("You looked back with pride."),
                ),
            ),
            choice(
                "Dwell on regrets",
                o(
                    0,
                    -3,
                    &[],
                    &["Regretful"],
                    &[],
                    Some("You dwelled on regrets."),
                ),
            ),
            choice(
                "Make peace",
                o(
                    0,
                    5,
                    &[],
                    &["At Peace"],
                    &[],
                    Some("You made peace with it all."),
                ),
            ),
        ],
    },
];

/// Looks up an event by id in the static event table.
pub fn event_by_id(id: &str) -> Option<PendingEvent> {
    EVENTS
        .iter()
        .find(|e| e.id == id)
        .map(|event| PendingEvent { event })
}

/// Returns whether the character can afford the given choice.
pub fn can_choose(state: &GameState, choice: &Choice) -> bool {
    choice.outcome.gold_delta >= 0
        || state
            .character
            .gold
            .saturating_add(choice.outcome.gold_delta)
            >= 0
}

/// Advances the calendar one year (360 days), ages the character, applies
/// natural health drift and death checks via `state.rng`, and returns at most
/// one eligible event. Returns `None` when the character is dead, no event
/// fires, or death occurred this year.
///
/// If `state.pending_event_id` is already set and resolves to a valid event,
/// that pending event is returned without advancing the year so an unresolved
/// event cannot be bypassed across save/resume.
pub fn age_one_year(state: &mut GameState) -> Option<PendingEvent> {
    if !state.character.is_alive {
        state.pending_event_id = None;
        return None;
    }

    if let Some(id) = state.pending_event_id.as_deref() {
        if let Some(ev) = event_by_id(id) {
            return Some(ev);
        }
        state.pending_event_id = None;
    }

    state.calendar.advance_years(1);
    state.character.age_years = state.character.age_years.saturating_add(1);
    let age = state.character.age_years;

    // Natural health drift: slow decline, faster in old age, offset by the
    // body's own recovery while the character is still young enough to heal.
    let drift = if age < 20 {
        0
    } else if age < 50 {
        -1
    } else if age < 70 {
        -2
    } else {
        -3
    };
    let recovery = recovery_for(age);
    let jitter = state.rng.range_i64(-2, 2);
    state.character.health = state
        .character
        .health
        .saturating_add(drift)
        .saturating_add(recovery)
        .saturating_add(jitter)
        .clamp(0, 100);

    apply_annual_economy(state);
    crate::dynasty::age_heirs(state);

    if state.character.health <= 0 {
        die(state, "illness");
        return None;
    }

    // Nobody lives past 120 — this hard cap guarantees a life always ends.
    if age >= 120 {
        die(state, "old age");
        return None;
    }

    // Age-based death: the chance rises from 60 and reaches certainty at 120.
    if age >= 60 {
        let p = ((age - 59) as f64 / 61.0).min(1.0);
        if state.rng.chance(p) {
            die(state, "old age");
            return None;
        }
    }

    let pending = pick_event(state);
    state.pending_event_id = pending.map(|ev| ev.event.id.to_string());
    pending
}

/// Applies the chosen outcome and appends a `LifeEvent` with the next
/// `sequence`. `choice` must be in bounds of `event.event.choices`.
pub fn apply_choice(state: &mut GameState, event: &PendingEvent, choice: usize) {
    if !state.character.is_alive {
        state.pending_event_id = None;
        return;
    }
    state.pending_event_id = None;
    let ch = &event.event.choices[choice];
    apply_outcome(state, &ch.outcome);

    // A marriage gives the spouse a name; a birth gives the family a child.
    if state.character.spouse.is_none() && state.character.traits.contains("Married") {
        let index = state.rng.range_i32(0, SPOUSE_NAMES.len() as i32 - 1) as usize;
        crate::dynasty::marry(state, SPOUSE_NAMES[index]);
    }
    if event.event.id == "first_child" {
        let index = state.rng.range_i32(0, CHILD_NAMES.len() as i32 - 1) as usize;
        crate::dynasty::add_heir(state, CHILD_NAMES[index], 0);
    }

    let description = ch.outcome.log.unwrap_or(ch.label);
    record_event(state, event.event.id, event.event.title, description);
    if state.character.health <= 0 {
        die(state, "fatal injuries");
    }
}

fn apply_outcome(state: &mut GameState, o: &Outcome) {
    let c = &mut state.character;
    c.gold = c.gold.saturating_add(o.gold_delta).max(0);
    c.health = c.health.saturating_add(o.health_delta).clamp(0, 100);
    for &(skill, delta) in o.skill_deltas {
        let entry = c.skills.entry(skill.to_string()).or_insert(0);
        *entry = entry.saturating_add(delta);
    }
    for &t in o.add_traits {
        c.traits.insert(t.to_string());
    }
    for &t in o.remove_traits {
        c.traits.remove(t);
    }
    if let Some(prof) = o.set_profession {
        c.profession = Some(prof.to_string());
    }
}

fn pick_event(state: &mut GameState) -> Option<PendingEvent> {
    let eligible: Vec<&'static GameEvent> =
        EVENTS.iter().filter(|e| is_eligible(e, state)).collect();
    if eligible.is_empty() {
        return None;
    }
    let idx = state.rng.range_i32(0, eligible.len() as i32 - 1) as usize;
    Some(PendingEvent {
        event: eligible[idx],
    })
}

fn is_eligible(e: &GameEvent, state: &GameState) -> bool {
    if !state.character.is_alive {
        return false;
    }
    let age = state.character.age_years;
    if age < e.min_age || age > e.max_age {
        return false;
    }
    if !e.repeatable && state.event_log.iter().any(|ev| ev.event_type == e.id) {
        return false;
    }
    // Cooldown: an event that fired recently cannot fire again yet.
    let cooldown = cooldown_years(e.id);
    if cooldown > 0 {
        if let Some(last_year) = state
            .event_log
            .iter()
            .rev()
            .find(|ev| ev.event_type == e.id)
            .map(|ev| ev.year)
        {
            if state.calendar.year.saturating_sub(last_year) < cooldown {
                return false;
            }
        }
    }
    if let Some(t) = e.exclude_trait {
        if state.character.traits.contains(t) {
            return false;
        }
    }
    match e.require_trait {
        Some(t) => state.character.traits.contains(t),
        None => true,
    }
}

fn cooldown_years(event_id: &str) -> u32 {
    EVENT_COOLDOWN_YEARS
        .iter()
        .find(|(id, _)| *id == event_id)
        .map(|(_, years)| *years)
        .unwrap_or(0)
}

/// How much vitality the body knits back each year. Young wounds close; old
/// ones only accumulate, which is what makes a hard life a short one.
fn recovery_for(age: u32) -> i64 {
    if age < 30 {
        4
    } else if age < 50 {
        2
    } else if age < 60 {
        1
    } else {
        0
    }
}

/// Yearly wage by profession. Anything unlisted earns odd-job money.
const WAGES: &[(&str, i64)] = &[
    ("Apprentice", 3),
    ("Laborer", 6),
    ("Merchant", 10),
    ("Soldier", 8),
    ("Knight", 14),
];

const ODD_JOB_WAGE: i64 = 2;
const PENSION: i64 = 2;
const LIVING_COST: i64 = 4;
const ELDER_LIVING_COST: i64 = 5;
const HARDSHIP_HEALTH: i64 = -4;
const HARDSHIP_LOG_GAP_YEARS: u32 = 5;

fn wage_for(profession: Option<&str>, age: u32) -> i64 {
    if age < 13 {
        return 0; // children are fed by the household
    }
    if age >= 60 {
        return PENSION;
    }
    match profession {
        Some(p) => WAGES
            .iter()
            .find(|(name, _)| *name == p)
            .map(|(_, wage)| *wage)
            .unwrap_or(ODD_JOB_WAGE),
        None => ODD_JOB_WAGE,
    }
}

fn living_cost_for(age: u32) -> i64 {
    if age < 13 {
        0
    } else if age >= 60 {
        ELDER_LIVING_COST
    } else {
        LIVING_COST
    }
}

/// Wages in, living costs out, once a year. A purse that cannot pay costs
/// vitality instead of gold, and the lean year is written into the chronicle
/// (at most once every few years, so it cannot flood the log).
pub fn apply_annual_economy(state: &mut GameState) {
    let age = state.character.age_years;
    let wage = wage_for(state.character.profession.as_deref(), age);
    let cost = living_cost_for(age);

    state.character.gold = state.character.gold.saturating_add(wage);
    if cost == 0 {
        return;
    }

    if state.character.gold >= cost {
        state.character.gold -= cost;
        return;
    }

    let short = cost - state.character.gold;
    state.character.gold = 0;
    state.character.health = state
        .character
        .health
        .saturating_add(HARDSHIP_HEALTH)
        .clamp(0, 100);

    let last_logged = state
        .event_log
        .iter()
        .rev()
        .find(|ev| ev.event_type == "hardship")
        .map(|ev| ev.year);
    let log_it = match last_logged {
        Some(year) => state.calendar.year.saturating_sub(year) >= HARDSHIP_LOG_GAP_YEARS,
        None => true,
    };
    if log_it {
        let description =
            format!("Short {short} gold on bread and rent this year. It went hungry and thin.");
        record_event(state, "hardship", "Hard Times", &description);
    }
}

fn die(state: &mut GameState, cause: &str) {
    state.character.is_alive = false;
    state.character.health = 0;
    state.pending_event_id = None;
    let description = format!("Died of {cause} at age {}.", state.character.age_years);
    record_event(state, "death", "Death", &description);
}

pub fn record_event(state: &mut GameState, event_type: &str, title: &str, description: &str) {
    let sequence = state.event_log.last().map(|e| e.sequence + 1).unwrap_or(1);
    state.event_log.push(LifeEvent {
        sequence,
        event_type: event_type.to_string(),
        title: title.to_string(),
        description: description.to_string(),
        year: state.calendar.year,
        month: state.calendar.month,
        day: state.calendar.day,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameState;

    fn play(state: &mut GameState, choices: &[usize]) {
        for &c in choices {
            if let Some(ev) = age_one_year(state) {
                apply_choice(state, &ev, c);
            }
        }
    }

    #[test]
    fn same_seed_same_choices_same_life() {
        let mut a = GameState::new("A", "Human", 42);
        let mut b = GameState::new("A", "Human", 42);
        // The character UUID is identity (assigned at creation), not simulation
        // state; align it so the determinism assertion covers the sim
        // byte-for-byte.
        b.character.id = a.character.id;
        let choices = [
            0usize, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1,
        ];
        play(&mut a, &choices);
        play(&mut b, &choices);
        assert_eq!(a, b);
    }

    #[test]
    fn sequence_is_strictly_increasing() {
        let mut state = GameState::new("X", "Human", 7);
        for _ in 0..50 {
            if let Some(ev) = age_one_year(&mut state) {
                apply_choice(&mut state, &ev, 0);
            }
        }
        assert!(!state.event_log.is_empty());
        let seqs: Vec<u64> = state.event_log.iter().map(|e| e.sequence).collect();
        for w in seqs.windows(2) {
            assert!(w[0] < w[1], "sequence not increasing: {:?}", seqs);
        }
    }

    #[test]
    fn a_dead_character_stays_dead() {
        let mut state = GameState::new("Y", "Human", 1);
        state.character.health = 1;
        state.character.age_years = 119;
        let mut guard = 0;
        while state.character.is_alive && guard < 500 {
            if let Some(ev) = age_one_year(&mut state) {
                apply_choice(&mut state, &ev, 0);
            }
            guard += 1;
        }
        assert!(!state.character.is_alive);
        let age_before = state.character.age_years;
        assert!(age_one_year(&mut state).is_none());
        assert_eq!(state.character.age_years, age_before, "dead must not age");
    }

    #[test]
    fn every_event_has_two_choices_and_nonempty_age_range() {
        assert!(
            EVENTS.len() >= 15,
            "need at least 15 events, have {}",
            EVENTS.len()
        );
        for e in EVENTS {
            assert!(
                e.choices.len() >= 2,
                "event {} needs at least 2 choices",
                e.id
            );
            assert!(
                e.min_age <= e.max_age,
                "event {} has an empty age range",
                e.id
            );
            assert!(
                e.choices.iter().any(|c| c.outcome.gold_delta >= 0),
                "event {} must have at least one zero/positive-cost choice",
                e.id
            );
        }
    }

    #[test]
    fn fatal_choice_kills_character_immediately() {
        let mut state = GameState::new("Fighter", "Human", 7);
        state.character.age_years = 20;
        state.character.health = 5;
        let war = event_by_id("war_call").expect("war_call event exists");
        state.pending_event_id = Some("war_call".to_string());

        // Choice 0 ("Fight for your home") deals -14 HP.
        apply_choice(&mut state, &war, 0);
        assert!(!state.character.is_alive);
        assert_eq!(state.character.health, 0);
        assert!(state.pending_event_id.is_none());
        assert_eq!(
            state.event_log.last().map(|e| e.event_type.as_str()),
            Some("death")
        );
        // Subsequent year tick cannot resurrect them.
        assert!(age_one_year(&mut state).is_none());
        assert!(!state.character.is_alive);
    }

    #[test]
    fn non_repeatable_events_do_not_repeat_and_marriage_excludes_suitor() {
        let mut state = GameState::new("Scholar", "Human", 3);
        state.character.age_years = 2;
        let steps = event_by_id("first_steps").unwrap();
        assert!(is_eligible(steps.event, &state));
        apply_choice(&mut state, &steps, 0);
        assert!(!is_eligible(steps.event, &state));

        state.character.age_years = 25;
        let romance = event_by_id("romance").unwrap();
        assert!(is_eligible(romance.event, &state));
        apply_choice(&mut state, &romance, 0); // "Marry them" adds "Married"
        assert!(state.character.traits.contains("Married"));
        assert!(!is_eligible(romance.event, &state));
    }

    #[test]
    fn gold_never_goes_negative_and_can_choose_checks_affordability() {
        let mut state = GameState::new("Pauper", "Human", 11);
        let fever = event_by_id("childhood_fever").unwrap();
        // Choice 2 ("Take a bitter remedy") costs 10 gold.
        assert!(!can_choose(&state, &fever.event.choices[2]));
        assert!(can_choose(&state, &fever.event.choices[0]));

        // Even if called directly, gold clamps at 0.
        apply_choice(&mut state, &fever, 2);
        assert_eq!(state.character.gold, 0);
    }

    #[test]
    fn age_one_year_does_not_skip_pending_event() {
        let mut state = GameState::new("Waiter", "Human", 5);
        let ev = loop {
            if let Some(ev) = age_one_year(&mut state) {
                break ev;
            }
        };
        let age_when_triggered = state.character.age_years;
        let saved_id = state.pending_event_id.clone();
        assert_eq!(saved_id.as_deref(), Some(ev.event.id));

        // Calling age_one_year again before resolving returns the same event
        // without advancing age.
        let again = age_one_year(&mut state).expect("pending event returned");
        assert_eq!(again.event.id, ev.event.id);
        assert_eq!(state.character.age_years, age_when_triggered);

        apply_choice(&mut state, &again, 0);
        assert!(state.pending_event_id.is_none());
    }

    #[test]
    fn first_profession_sets_character_profession() {
        let mut state = GameState::new("Worker", "Human", 19);
        state.character.age_years = 18;
        let prof_ev = event_by_id("first_profession").unwrap();
        apply_choice(&mut state, &prof_ev, 0);
        assert_eq!(state.character.profession.as_deref(), Some("Merchant"));
    }

    #[test]
    fn yearly_wages_and_living_costs_move_gold() {
        let mut worker = GameState::new("Worker", "Human", 1);
        worker.character.age_years = 24;
        worker.character.profession = Some("Merchant".to_string());
        worker.character.gold = 10;
        apply_annual_economy(&mut worker);
        assert_eq!(worker.character.gold, 16, "merchant earns 10, lives on 4");

        let mut child = GameState::new("Kid", "Human", 2);
        child.character.age_years = 8;
        child.character.gold = 3;
        apply_annual_economy(&mut child);
        assert_eq!(child.character.gold, 3, "children neither earn nor pay");

        let mut elder = GameState::new("Old", "Human", 3);
        elder.character.age_years = 70;
        elder.character.gold = 20;
        apply_annual_economy(&mut elder);
        assert_eq!(
            elder.character.gold, 17,
            "a pension of 2 against costs of 5"
        );
    }

    #[test]
    fn hardship_costs_health_not_gold_and_logs_at_most_once() {
        let mut poor = GameState::new("Poor", "Human", 4);
        poor.character.age_years = 20;
        poor.character.gold = 1;
        poor.character.health = 80;
        apply_annual_economy(&mut poor);
        assert_eq!(poor.character.gold, 0);
        assert_eq!(poor.character.health, 76);
        assert_eq!(poor.event_log.len(), 1);

        apply_annual_economy(&mut poor);
        assert_eq!(poor.event_log.len(), 1);
        assert_eq!(poor.character.gold, 0);
        assert_eq!(poor.character.health, 72);
    }

    #[test]
    fn young_wounds_close_over_a_few_years() {
        let mut state = GameState::new("Fighter", "Human", 9);
        state.character.age_years = 22;
        state.character.health = 40;
        state.character.gold = 100; // fed and housed, so only the wound matters
        for _ in 0..3 {
            state.pending_event_id = None;
            age_one_year(&mut state);
        }
        assert!(
            state.character.health > 40,
            "a young fighter should recover, ended at {}",
            state.character.health
        );
    }

    #[test]
    fn old_bodies_do_not_recover() {
        let mut state = GameState::new("Elder", "Human", 10);
        state.character.age_years = 64;
        state.character.health = 60;
        for _ in 0..2 {
            state.pending_event_id = None;
            age_one_year(&mut state);
        }
        assert!(
            state.character.health < 60,
            "after sixty the years only take, ended at {}",
            state.character.health
        );
    }

    #[test]
    fn mounted_events_require_the_trait() {
        let mut state = GameState::new("Rider", "Human", 5);
        state.character.age_years = 20;
        let courier = event_by_id("mounted_courier").unwrap();
        assert!(!is_eligible(courier.event, &state));
        state.character.traits.insert("Mounted".to_string());
        assert!(is_eligible(courier.event, &state));

        let bandits = event_by_id("bandit_road").unwrap();
        assert!(!is_eligible(bandits.event, &state));
        state.character.traits.insert("Armed".to_string());
        assert!(is_eligible(bandits.event, &state));
    }

    #[test]
    fn hundred_twenty_year_life_terminates_in_death() {
        for seed in [1u64, 2, 3, 5, 8, 13, 21, 34, 55, 89] {
            let mut state = GameState::new("Z", "Human", seed);
            let mut guard = 0;
            while state.character.is_alive && guard < 1000 {
                if let Some(ev) = age_one_year(&mut state) {
                    let c = (seed as usize) % ev.event.choices.len();
                    apply_choice(&mut state, &ev, c);
                }
                guard += 1;
            }
            assert!(
                !state.character.is_alive,
                "seed {seed} survived {guard} years"
            );
        }
    }

    #[test]
    fn every_childhood_age_has_a_choice_to_make() {
        // A child must never hit a year with nothing to decide. Age 1 has a
        // single first event by design; every later childhood year offers at
        // least two so the same event cannot dominate.
        for age in 1..=12u32 {
            let mut state = GameState::new("Child", "Human", 7);
            state.character.age_years = age;
            let eligible = EVENTS.iter().filter(|e| is_eligible(e, &state)).count();
            let minimum = if age == 1 { 1 } else { 2 };
            assert!(
                eligible >= minimum,
                "age {age} offers only {eligible} events (minimum {minimum}): {:?}",
                EVENTS
                    .iter()
                    .filter(|e| is_eligible(e, &state))
                    .map(|e| e.id)
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn cooldown_blocks_a_recent_repeat_then_expires() {
        let mut state = GameState::new("Cooldown", "Human", 13);
        state.character.age_years = 6;
        let fever = event_by_id("childhood_fever").unwrap();
        assert!(is_eligible(fever.event, &state));

        apply_choice(&mut state, &fever, 0);
        assert!(
            !is_eligible(fever.event, &state),
            "fever must not fire again in the same year"
        );

        state.calendar.advance_years(3);
        assert!(
            !is_eligible(fever.event, &state),
            "cooldown is 4 years, 3 is too soon"
        );

        state.calendar.advance_years(1);
        assert!(
            is_eligible(fever.event, &state),
            "fever is eligible again once the cooldown has passed"
        );
    }
}
