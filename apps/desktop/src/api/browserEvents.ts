export interface PreviewOutcome {
  goldDelta: number;
  healthDelta: number;
  moodDelta?: number;
  fameDelta?: number;
  skillDeltas: Array<[string, number]>;
  attrDeltas?: Array<[string, number]>;
  addTraits: string[];
  setProfession?: string;
  addItem?: [string, string, number];
  log: string;
}

export interface PreviewSkillCheck {
  stat: string;
  difficulty: number;
}

export interface PreviewChoice {
  label: string;
  outcome: PreviewOutcome;
  check?: PreviewSkillCheck;
  failOutcome?: PreviewOutcome;
}

export interface PreviewEvent {
  id: string;
  title: string;
  text: string;
  minAge: number;
  maxAge: number;
  requireTrait?: string;
  excludeTrait?: string;
  requireSpecies?: string;
  minFame?: number;
  repeatable: boolean;
  choices: PreviewChoice[];
}

export const PREVIEW_EVENTS: PreviewEvent[] = [
  {
    id: "first_steps",
    title: "First Steps",
    text: "As a toddler you take your first wobbly steps across the hearthstone.",
    minAge: 1,
    maxAge: 4,
    repeatable: false,
    choices: [
      { label: "Practice until you walk", outcome: { goldDelta: 0, healthDelta: 2, moodDelta: 5, skillDeltas: [["mobility", 2]], addTraits: [], log: "You walked early." } },
      { label: "Crawl everywhere", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["mobility", 1]], addTraits: ["Cautious"], log: "You took your time." } },
      { label: "Cry until carried", outcome: { goldDelta: 0, healthDelta: 0, moodDelta: 4, skillDeltas: [], addTraits: ["Pampered"], log: "You were carried everywhere." } },
    ],
  },
  {
    id: "stray_wolf_pup",
    title: "A Stray Wolf Pup",
    text: "At the edge of the woods you discover a shivering wolf pup with a thorn in its paw.",
    minAge: 4,
    maxAge: 11,
    repeatable: false,
    choices: [
      { label: "Pull the thorn and share your bread", outcome: { goldDelta: 0, healthDelta: 2, moodDelta: 8, fameDelta: 2, skillDeltas: [["survival", 2]], addTraits: ["Kind"], log: "You tended the pup and earned a loyal friend." } },
      { label: "Drive it away with a stick", outcome: { goldDelta: 0, healthDelta: -2, skillDeltas: [["combat", 1]], addTraits: ["Ruthless"], log: "You drove the beast back into the trees." } },
      { label: "Watch from a safe distance", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["stealth", 1]], addTraits: [], log: "You observed quietly until it limped away." } },
    ],
  },
  {
    id: "school_days",
    title: "School Days",
    text: "You are old enough for lessons with the village tutor.",
    minAge: 6,
    maxAge: 12,
    repeatable: true,
    choices: [
      { label: "Study hard", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["knowledge", 2]], attrDeltas: [["intellect", 1]], addTraits: [], log: "You studied diligently." } },
      { label: "Make friends", outcome: { goldDelta: 0, healthDelta: 0, moodDelta: 6, skillDeltas: [["charm", 2]], addTraits: ["Gregarious"], log: "You made many friends." } },
      { label: "Skip lessons", outcome: { goldDelta: 0, healthDelta: -2, moodDelta: 4, skillDeltas: [["stealth", 2]], addTraits: ["Sneaky"], log: "You skipped lessons to explore." } },
    ],
  },
  {
    id: "childhood_fever",
    title: "A Fever",
    text: "A fever grips you during the cold season.",
    minAge: 2,
    maxAge: 12,
    repeatable: true,
    choices: [
      { label: "Rest and recover", outcome: { goldDelta: 0, healthDelta: 8, moodDelta: -2, skillDeltas: [], addTraits: [], log: "You rested and recovered." } },
      { label: "Tough it out", outcome: { goldDelta: 0, healthDelta: -6, skillDeltas: [], attrDeltas: [["endurance", 1]], addTraits: ["Tough"], log: "You gritted through the fever." } },
      { label: "Take a bitter remedy", outcome: { goldDelta: -10, healthDelta: 12, moodDelta: 4, skillDeltas: [], addTraits: [], log: "The healer's remedy cost coin but worked." } },
    ],
  },
  {
    id: "village_fair",
    title: "The Autumn Fair",
    text: "Banners flutter in the square as jugglers, merchants, and prize contests fill the village.",
    minAge: 5,
    maxAge: 12,
    repeatable: true,
    choices: [
      {
        label: "Enter the wooden-sword tournament",
        check: { stat: "strength", difficulty: 6 },
        outcome: { goldDelta: 15, healthDelta: 0, moodDelta: 8, fameDelta: 4, skillDeltas: [["combat", 2]], addTraits: [], log: "You won the youth bracket and a small purse." },
        failOutcome: { goldDelta: 0, healthDelta: -4, moodDelta: -3, skillDeltas: [["combat", 1]], addTraits: [], log: "You took a bruised shin in the first round." },
      },
      { label: "Solve the riddlemaster's puzzle", outcome: { goldDelta: 10, healthDelta: 0, moodDelta: 5, fameDelta: 2, skillDeltas: [["knowledge", 1]], addTraits: [], log: "You solved the riddle and claimed a silver coin." } },
      { label: "Watch the puppeteers", outcome: { goldDelta: 0, healthDelta: 2, moodDelta: 8, skillDeltas: [], addTraits: [], log: "You enjoyed the festival in peace." } },
    ],
  },
  {
    id: "market_bully",
    title: "The Market Bully",
    text: "An older youth corners you behind the bakery and demands your lunch.",
    minAge: 7,
    maxAge: 13,
    repeatable: true,
    choices: [
      {
        label: "Stand your ground and fight",
        check: { stat: "combat", difficulty: 6 },
        outcome: { goldDelta: 0, healthDelta: -2, moodDelta: 6, fameDelta: 3, skillDeltas: [["combat", 2]], addTraits: ["Brave"], log: "You sent the bully packing." },
        failOutcome: { goldDelta: 0, healthDelta: -8, moodDelta: -6, skillDeltas: [], addTraits: [], log: "You took a beating, though you refused to bow." },
      },
      { label: "Talk your way out", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["charm", 2]], addTraits: [], log: "You talked the bully into walking away." } },
      { label: "Slip away into the alley", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["stealth", 2]], addTraits: [], log: "You vanished before a fist could fly." } },
    ],
  },
  {
    id: "hidden_ruin",
    title: "The Overgrown Shrine",
    text: "While chasing a hare you stumble upon moss-covered stones carved with forgotten runes.",
    minAge: 8,
    maxAge: 14,
    repeatable: false,
    choices: [
      { label: "Trace the runes carefully", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["arcana", 2], ["knowledge", 1]], attrDeltas: [["intellect", 1]], addTraits: [], log: "The runes hummed faintly beneath your fingertips." } },
      { label: "Search the altar for coins", outcome: { goldDelta: 25, healthDelta: 0, skillDeltas: [["stealth", 1]], addTraits: [], log: "You pried a handful of tarnished silver from the stones." } },
      { label: "Leave the ancient place undisturbed", outcome: { goldDelta: 0, healthDelta: 2, skillDeltas: [], addTraits: ["Pious"], log: "You bowed your head and stepped back into the sunlight." } },
    ],
  },
  {
    id: "elders_tale",
    title: "Stories by the Fire",
    text: "A scarred veteran visits the tavern and offers to tell tales of distant kingdoms.",
    minAge: 6,
    maxAge: 13,
    repeatable: true,
    choices: [
      { label: "Ask about swordplay and tactics", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["combat", 2]], addTraits: [], log: "You memorized every parry the veteran described." } },
      { label: "Ask about distant trade cities", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["trading", 1], ["charm", 1]], addTraits: [], log: "You learned which ports pay best for silk and spice." } },
      { label: "Listen quietly until sleep", outcome: { goldDelta: 0, healthDelta: 2, moodDelta: 6, skillDeltas: [], addTraits: [], log: "The firelight and stories warmed your spirit." } },
    ],
  },
  {
    id: "apprenticeship",
    title: "An Apprenticeship",
    text: "A master artisan offers to take you on as an apprentice.",
    minAge: 13,
    maxAge: 20,
    repeatable: false,
    choices: [
      { label: "Accept the apprenticeship", outcome: { goldDelta: 15, healthDelta: 0, fameDelta: 2, skillDeltas: [["craft", 3]], addTraits: [], setProfession: "Apprentice", log: "You became an apprentice." } },
      { label: "Refuse and learn alone", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["craft", 1]], addTraits: ["Independent"], log: "You taught yourself." } },
      { label: "Demand a higher wage", outcome: { goldDelta: 35, healthDelta: 0, skillDeltas: [["craft", 1]], addTraits: ["Greedy"], setProfession: "Apprentice", log: "You negotiated a generous wage." } },
    ],
  },
  {
    id: "arcane_awakening",
    title: "Spark of the Arcane",
    text: "During a thunderstorm, blue sparks dance across your knuckles of their own accord.",
    minAge: 13,
    maxAge: 24,
    repeatable: false,
    choices: [
      {
        label: "Channel the current cleanly",
        check: { stat: "intellect", difficulty: 7 },
        outcome: { goldDelta: 0, healthDelta: 0, fameDelta: 5, skillDeltas: [["arcana", 4]], attrDeltas: [["intellect", 1]], addTraits: ["Arcane"], log: "You shaped the raw spark into a steady flame." },
        failOutcome: { goldDelta: 0, healthDelta: -10, moodDelta: -4, skillDeltas: [["arcana", 2]], addTraits: ["Arcane"], log: "The surge singed your hands before fading." },
      },
      { label: "Suppress it and tell no one", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [], addTraits: ["Cautious"], log: "You buried the strange gift deep inside." } },
    ],
  },
  {
    id: "coming_of_age_trial",
    title: "Rite of Passage",
    text: "Local custom asks young folk to survive three days alone in the border hills.",
    minAge: 15,
    maxAge: 20,
    repeatable: false,
    choices: [
      {
        label: "Endure the wilds head-on",
        check: { stat: "endurance", difficulty: 7 },
        outcome: { goldDelta: 0, healthDelta: 0, fameDelta: 6, skillDeltas: [["survival", 3]], attrDeltas: [["endurance", 1]], addTraits: ["Resilient"], log: "You returned lean, weathered, and respected." },
        failOutcome: { goldDelta: 0, healthDelta: -12, moodDelta: -5, skillDeltas: [["survival", 1]], addTraits: [], log: "Cold rain and hunger cut your trial short." },
      },
      { label: "Forage smartly along the river", outcome: { goldDelta: 10, healthDelta: 0, skillDeltas: [["survival", 2], ["farming", 1]], addTraits: [], log: "You fished and gathered herbs with ease." } },
    ],
  },
  {
    id: "smugglers_offer",
    title: "Lanterns at the Pier",
    text: "A hooded smuggler offers twenty gold if you guard a crate until dawn without asking questions.",
    minAge: 14,
    maxAge: 25,
    repeatable: true,
    choices: [
      {
        label: "Take the job and watch the shadows",
        check: { stat: "stealth", difficulty: 6 },
        outcome: { goldDelta: 35, healthDelta: 0, moodDelta: 3, skillDeltas: [["stealth", 2]], addTraits: [], log: "Dawn arrived without incident, and coin changed hands." },
        failOutcome: { goldDelta: 0, healthDelta: -6, moodDelta: -8, fameDelta: -3, skillDeltas: [], addTraits: ["Wanted"], log: "The town watch spotted you and chased you through the docks." },
      },
      { label: "Report the smuggler to the watch", outcome: { goldDelta: 15, healthDelta: 0, fameDelta: 5, skillDeltas: [], addTraits: ["Honest"], log: "The captain rewarded your tip with silver." } },
      { label: "Refuse and walk home", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [], addTraits: [], log: "You left the pier to its secrets." } },
    ],
  },
  {
    id: "wandering_bard",
    title: "The Wandering Bard",
    text: "A silver-tongued minstrel stays at the inn and invites you to join a night of song and wit.",
    minAge: 14,
    maxAge: 26,
    repeatable: true,
    choices: [
      { label: "Learn the art of persuasion", outcome: { goldDelta: 0, healthDelta: 0, moodDelta: 6, skillDeltas: [["charm", 3]], attrDeltas: [["charisma", 1]], addTraits: [], log: "You picked up cadence, timing, and charm." } },
      { label: "Perform for tips", outcome: { goldDelta: 20, healthDelta: 0, moodDelta: 5, fameDelta: 3, skillDeltas: [["charm", 1]], addTraits: [], log: "The tavern tossed copper and silver at your feet." } },
      { label: "Buy the bard an ale (-5 gold)", outcome: { goldDelta: -5, healthDelta: 0, moodDelta: 6, fameDelta: 2, skillDeltas: [["knowledge", 1]], addTraits: [], log: "Over ale, the bard shared news from the capital." } },
    ],
  },
  {
    id: "first_profession",
    title: "Choosing a Trade",
    text: "The time has come to choose how you will make your name and earn your keep.",
    minAge: 16,
    maxAge: 59,
    repeatable: false,
    choices: [
      { label: "Become a merchant", outcome: { goldDelta: 50, healthDelta: 0, fameDelta: 3, skillDeltas: [["trading", 3]], addTraits: [], setProfession: "Merchant", log: "You opened your ledger as a merchant." } },
      { label: "Become a laborer", outcome: { goldDelta: 40, healthDelta: -2, skillDeltas: [["labor", 3]], attrDeltas: [["strength", 1]], addTraits: [], setProfession: "Laborer", log: "You took honest work as a laborer." } },
      { label: "Enlist as a soldier", outcome: { goldDelta: 35, healthDelta: -4, fameDelta: 4, skillDeltas: [["combat", 3]], addTraits: ["Brave"], setProfession: "Soldier", log: "You swore the soldier's oath." } },
      { label: "Study as a scholar", outcome: { goldDelta: 25, healthDelta: 0, skillDeltas: [["knowledge", 3]], attrDeltas: [["intellect", 1]], addTraits: ["Studious"], setProfession: "Scholar", log: "You entered the archive as a scholar." } },
    ],
  },
  {
    id: "guild_exam",
    title: "Guild Mastery Trial",
    text: "The Merchant Guild opens seats for senior factors. Only sharp traders pass the audit.",
    minAge: 22,
    maxAge: 55,
    minFame: 5,
    repeatable: false,
    choices: [
      {
        label: "Sit the Guildmaster examination (-25 gold)",
        check: { stat: "trading", difficulty: 8 },
        outcome: { goldDelta: 75, healthDelta: 0, moodDelta: 10, fameDelta: 14, skillDeltas: [["trading", 4]], addTraits: ["Guilded"], setProfession: "Guildmaster", log: "The guild seal is pressed into your wax: you are named Guildmaster." },
        failOutcome: { goldDelta: -25, healthDelta: 0, moodDelta: -6, skillDeltas: [["trading", 1]], addTraits: [], log: "Your ledger fell short of the examiners' mark." },
      },
      { label: "Remain independent", outcome: { goldDelta: 15, healthDelta: 0, skillDeltas: [["trading", 1]], addTraits: [], log: "You kept your own counsel outside the guild walls." } },
    ],
  },
  {
    id: "arcane_academy",
    title: "Conclave of the Silver Tower",
    text: "Word of your arcane gift reaches the Silver Tower. Envoys invite you to undergo testing.",
    minAge: 18,
    maxAge: 55,
    requireTrait: "Arcane",
    repeatable: false,
    choices: [
      {
        label: "Attempt the Archmage thesis",
        check: { stat: "arcana", difficulty: 9 },
        outcome: { goldDelta: 80, healthDelta: 0, moodDelta: 12, fameDelta: 20, skillDeltas: [["arcana", 5], ["knowledge", 2]], addTraits: ["Archmage"], setProfession: "Archmage", log: "The Conclave robed you as an Archmage of the Tower." },
        failOutcome: { goldDelta: 0, healthDelta: -10, fameDelta: 4, skillDeltas: [["arcana", 2]], addTraits: [], log: "Your wards collapsed mid-ritual, though the masters praised your nerve." },
      },
      { label: "Serve as a hedge-mage instead", outcome: { goldDelta: 30, healthDelta: 0, skillDeltas: [["arcana", 2]], addTraits: [], log: "You kept your freedom and sold charms to travelers." } },
    ],
  },
  {
    id: "romance",
    title: "A Suitor",
    text: "Someone has taken a genuine liking to you and asks for your hand.",
    minAge: 18,
    maxAge: 59,
    excludeTrait: "Married",
    repeatable: true,
    choices: [
      { label: "Marry them (-30 gold)", outcome: { goldDelta: -30, healthDelta: 0, moodDelta: 14, fameDelta: 3, skillDeltas: [["charm", 2]], addTraits: ["Married"], log: "You wed beneath lanternlight." } },
      { label: "Decline politely", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["charm", 1]], addTraits: [], log: "You stayed single and focused on your own path." } },
      { label: "Court them slowly (-10 gold)", outcome: { goldDelta: -10, healthDelta: 0, moodDelta: 6, skillDeltas: [["charm", 2]], addTraits: [], log: "You courted at leisure." } },
    ],
  },
  {
    id: "family_blessing",
    title: "A Child's Cry",
    text: "Your household welcomes a new child, filling your home with noise and purpose.",
    minAge: 20,
    maxAge: 48,
    requireTrait: "Married",
    excludeTrait: "Parent",
    repeatable: false,
    choices: [
      { label: "Host a joyful naming feast (-20 gold)", outcome: { goldDelta: -20, healthDelta: 0, moodDelta: 14, fameDelta: 4, skillDeltas: [["charm", 1]], addTraits: ["Parent"], log: "Friends and kin toasted the new heir." } },
      { label: "Celebrate quietly at home", outcome: { goldDelta: 0, healthDelta: 0, moodDelta: 10, skillDeltas: [], addTraits: ["Parent"], log: "You cradled the child beside the warm hearth." } },
    ],
  },
  {
    id: "wanderlust",
    title: "Wanderlust",
    text: "The road calls, and distant lands beckon beyond the border stones.",
    minAge: 18,
    maxAge: 59,
    repeatable: true,
    choices: [
      { label: "Set out on a long journey (-20 gold)", outcome: { goldDelta: -20, healthDelta: -3, moodDelta: 6, fameDelta: 4, skillDeltas: [["survival", 2]], addTraits: ["Traveler"], log: "You traveled far across unfamiliar passes." } },
      { label: "Stay close to home", outcome: { goldDelta: 10, healthDelta: 2, skillDeltas: [["farming", 1]], addTraits: [], log: "You tended your own fields and stayed close to home." } },
      { label: "Take a short trip (-5 gold)", outcome: { goldDelta: -5, healthDelta: 0, moodDelta: 4, skillDeltas: [["survival", 1]], addTraits: [], log: "You took a short trip to the coast." } },
    ],
  },
  {
    id: "war_call",
    title: "The Call to War",
    text: "War breaks out along the frontier and conscription notices go up in every square.",
    minAge: 18,
    maxAge: 45,
    repeatable: true,
    choices: [
      {
        label: "Fight on the front line",
        check: { stat: "combat", difficulty: 8 },
        outcome: { goldDelta: 110, healthDelta: -14, moodDelta: 6, fameDelta: 18, skillDeltas: [["combat", 5]], addTraits: ["Veteran", "Brave"], log: "You held the breach and returned with spoils and glory." },
        failOutcome: { goldDelta: 30, healthDelta: -28, moodDelta: -10, fameDelta: 6, skillDeltas: [["combat", 2]], addTraits: ["Veteran"], log: "The campaign was brutal; you survived with deep scars." },
      },
      { label: "Flee to another land (-20 gold)", outcome: { goldDelta: -20, healthDelta: 0, moodDelta: -4, fameDelta: -6, skillDeltas: [["stealth", 2]], addTraits: ["Coward"], log: "You slipped across the border in the night." } },
      { label: "Pay to avoid service (-80 gold)", outcome: { goldDelta: -80, healthDelta: 0, skillDeltas: [], addTraits: [], log: "You bought your way out of the levy." } },
    ],
  },
  {
    id: "border_skirmish",
    title: "Raiders on the Ridge",
    text: "Outriders spot a band of hill raiders closing on a merchant wagon.",
    minAge: 17,
    maxAge: 55,
    repeatable: true,
    choices: [
      {
        label: "Lead the defense",
        check: { stat: "combat", difficulty: 7 },
        outcome: { goldDelta: 45, healthDelta: -6, moodDelta: 6, fameDelta: 10, skillDeltas: [["combat", 3]], addTraits: ["Brave"], log: "You routed the raiders and saved the wagon." },
        failOutcome: { goldDelta: 0, healthDelta: -18, moodDelta: -6, skillDeltas: [["combat", 1]], addTraits: [], log: "The raiders broke your guard before fleeing into the fog." },
      },
      { label: "Escort the wounded to safety", outcome: { goldDelta: 10, healthDelta: 0, fameDelta: 4, skillDeltas: [["survival", 2]], addTraits: ["Kind"], log: "You guided the drivers down a hidden path." } },
    ],
  },
  {
    id: "business_venture",
    title: "A Business Venture",
    text: "An opportunity to back a spice caravan across the Red Wastes appears.",
    minAge: 22,
    maxAge: 59,
    repeatable: true,
    choices: [
      {
        label: "Invest heavily (-50 gold)",
        check: { stat: "trading", difficulty: 7 },
        outcome: { goldDelta: 130, healthDelta: 0, moodDelta: 10, fameDelta: 6, skillDeltas: [["trading", 3]], addTraits: [], log: "The caravan returned laden with saffron and silk!" },
        failOutcome: { goldDelta: -50, healthDelta: 0, moodDelta: -8, skillDeltas: [["trading", 1]], addTraits: [], log: "Sandstorms delayed the caravan and ate your investment." },
      },
      { label: "Pass on the risk", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [], addTraits: ["Prudent"], log: "You kept your coin safely locked away." } },
      { label: "Split the stake with a partner (-25 gold)", outcome: { goldDelta: 15, healthDelta: 0, skillDeltas: [["trading", 2], ["charm", 1]], addTraits: [], log: "You shared the risk and turned a modest profit." } },
    ],
  },
  {
    id: "windfall",
    title: "A Windfall",
    text: "Fortune smiles: an unclaimed strongbox washes ashore with your seal.",
    minAge: 20,
    maxAge: 59,
    repeatable: true,
    choices: [
      { label: "Keep every coin", outcome: { goldDelta: 100, healthDelta: 0, moodDelta: 6, skillDeltas: [], addTraits: [], log: "You kept the windfall." } },
      { label: "Share half with the needy", outcome: { goldDelta: 50, healthDelta: 0, moodDelta: 10, fameDelta: 8, skillDeltas: [], addTraits: ["Generous"], log: "You shared your fortune with the poor." } },
      { label: "Reinvest into trade (-20 gold)", outcome: { goldDelta: -20, healthDelta: 0, skillDeltas: [["trading", 3]], addTraits: [], log: "You rolled the coin straight into trade contracts." } },
    ],
  },
  {
    id: "knight_path",
    title: "The Knight's Path",
    text: "Your courage is spoken of in the garrison. A knight offers to sponsor your vigil.",
    minAge: 18,
    maxAge: 42,
    requireTrait: "Brave",
    repeatable: false,
    choices: [
      { label: "Train rigorously for knighthood", outcome: { goldDelta: 0, healthDelta: -5, moodDelta: 8, fameDelta: 15, skillDeltas: [["combat", 4]], addTraits: ["Knight"], setProfession: "Knight", log: "You knelt at dawn and rose a Knight." } },
      {
        label: "Enter the grand tournament",
        check: { stat: "combat", difficulty: 9 },
        outcome: { goldDelta: 120, healthDelta: -8, moodDelta: 12, fameDelta: 20, skillDeltas: [["combat", 3]], addTraits: ["Champion"], log: "You unhorsed three champions before the cheering stands!" },
        failOutcome: { goldDelta: 20, healthDelta: -14, fameDelta: 4, skillDeltas: [["combat", 1]], addTraits: [], log: "A splintered lance sent you into the dirt, though the crowd applauded." },
      },
      { label: "Decline the vigil", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [], addTraits: [], log: "You declined the knight's offer." } },
    ],
  },
  {
    id: "plague_outbreak",
    title: "The Crimson Cough",
    text: "A dark sickness sweeps through the lower wards, shuttering shops and temples alike.",
    minAge: 16,
    maxAge: 70,
    repeatable: true,
    choices: [
      {
        label: "Tend the sick alongside the healers",
        check: { stat: "endurance", difficulty: 8 },
        outcome: { goldDelta: 20, healthDelta: -4, moodDelta: 6, fameDelta: 12, skillDeltas: [["knowledge", 2]], addTraits: ["Compassionate"], log: "You helped stem the outbreak without falling ill." },
        failOutcome: { goldDelta: 0, healthDelta: -22, moodDelta: -10, fameDelta: 6, skillDeltas: [], addTraits: [], log: "The fever caught you too; weeks passed before you could stand." },
      },
      { label: "Seal your doors and wait it out (-15 gold)", outcome: { goldDelta: -15, healthDelta: 2, skillDeltas: [], addTraits: [], log: "You bought stores and stayed indoors until the bells fell silent." } },
      { label: "Flee to the high country", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["survival", 1]], addTraits: [], log: "You camped in the pine ridges until spring." } },
    ],
  },
  {
    id: "bandit_ambush",
    title: "Ambush in the Hollow",
    text: "Felled pines block the road ahead. Masked highwaymen step out with drawn bows.",
    minAge: 18,
    maxAge: 62,
    repeatable: true,
    choices: [
      {
        label: "Draw steel and break their line",
        check: { stat: "combat", difficulty: 8 },
        outcome: { goldDelta: 55, healthDelta: -8, fameDelta: 8, skillDeltas: [["combat", 3]], addTraits: [], log: "You cut down their leader and scattered the rest." },
        failOutcome: { goldDelta: -20, healthDelta: -22, moodDelta: -8, skillDeltas: [], addTraits: [], log: "You were wounded and forced to abandon a saddlebag." },
      },
      {
        label: "Bluff that an armed escort rides behind you",
        check: { stat: "charisma", difficulty: 7 },
        outcome: { goldDelta: 0, healthDelta: 0, fameDelta: 4, skillDeltas: [["charm", 2]], addTraits: [], log: "The bandits hesitated and melted back into the brush." },
        failOutcome: { goldDelta: -25, healthDelta: 0, moodDelta: -5, skillDeltas: [], addTraits: [], log: "They called your bluff and relieved you of a pouch of silver." },
      },
      { label: "Pay the toll (-30 gold)", outcome: { goldDelta: -30, healthDelta: 0, skillDeltas: [], addTraits: [], log: "You tossed them coin and rode on unharmed." } },
    ],
  },
  {
    id: "noble_banquet",
    title: "The Baron's Banquet",
    text: "A gilded invitation arrives: the Baron is hosting nobles, captains, and guild leaders.",
    minAge: 20,
    maxAge: 65,
    minFame: 10,
    repeatable: true,
    choices: [
      {
        label: "Charm the high table",
        check: { stat: "charisma", difficulty: 8 },
        outcome: { goldDelta: 60, healthDelta: 0, moodDelta: 10, fameDelta: 14, skillDeltas: [["charm", 3]], addTraits: [], log: "The Baron toasted your wit and granted a patronage." },
        failOutcome: { goldDelta: 0, healthDelta: 0, moodDelta: -4, skillDeltas: [["charm", 1]], addTraits: [], log: "A spilled goblet drew snickers, though you recovered gracefully." },
      },
      { label: "Strike quiet trade deals in the gallery (-15 gold)", outcome: { goldDelta: -15, healthDelta: 0, skillDeltas: [["trading", 3]], addTraits: [], log: "You secured two profitable supply contracts." } },
      { label: "Feast and enjoy the music", outcome: { goldDelta: 0, healthDelta: 4, moodDelta: 8, skillDeltas: [], addTraits: [], log: "You dined on venison and spiced pears." } },
    ],
  },
  {
    id: "ancient_dungeon",
    title: "The Sunken Vault",
    text: "Shepherds uncover a stone stair descending into a pre-empire vault.",
    minAge: 20,
    maxAge: 58,
    repeatable: false,
    choices: [
      {
        label: "Descend with torch and blade",
        check: { stat: "combat", difficulty: 9 },
        outcome: { goldDelta: 90, healthDelta: -10, fameDelta: 16, skillDeltas: [["combat", 2], ["survival", 2]], addTraits: [], addItem: ["sunstone_relic", "Ancient Sunstone", 1], log: "You slew the vault's guardian and claimed an ancient sunstone." },
        failOutcome: { goldDelta: 20, healthDelta: -24, moodDelta: -6, skillDeltas: [["survival", 2]], addTraits: [], log: "A collapsing arch forced you to crawl back to the surface." },
      },
      {
        label: "Disarm the rune-locks from the threshold",
        check: { stat: "intellect", difficulty: 8 },
        outcome: { goldDelta: 70, healthDelta: 0, fameDelta: 14, skillDeltas: [["arcana", 3], ["knowledge", 2]], addTraits: [], addItem: ["sunstone_relic", "Ancient Sunstone", 1], log: "You bypassed the wards and recovered a pristine relic." },
        failOutcome: { goldDelta: 0, healthDelta: -10, skillDeltas: [["knowledge", 1]], addTraits: [], log: "A frost ward snapped shut, sealing the inner chamber." },
      },
      { label: "Map the entrance and sell the location", outcome: { goldDelta: 30, healthDelta: 0, skillDeltas: [["knowledge", 1]], addTraits: [], log: "A collector paid well for your survey map." } },
    ],
  },
  {
    id: "dragon_sighting",
    title: "Shadow of Wyrmfire",
    text: "A young wyvern-drake nests on the basalt crags, burning flocks at dusk.",
    minAge: 22,
    maxAge: 58,
    minFame: 15,
    repeatable: false,
    choices: [
      {
        label: "Hunt the beast in its lair",
        check: { stat: "combat", difficulty: 11 },
        outcome: { goldDelta: 200, healthDelta: -18, moodDelta: 15, fameDelta: 40, skillDeltas: [["combat", 5]], addTraits: ["Dragonslayer"], addItem: ["drake_scale", "Wyrmfire Scale", 1], log: "You drove steel through its scales and took a drake-scale trophy!" },
        failOutcome: { goldDelta: 0, healthDelta: -35, moodDelta: -12, fameDelta: 8, skillDeltas: [["combat", 2]], addTraits: ["Scarred"], log: "Dragonfire seared your cloak; only luck carried you down the crag." },
      },
      { label: "Organize watchtowers and evacuate the herds", outcome: { goldDelta: 25, healthDelta: 0, fameDelta: 12, skillDeltas: [["survival", 2]], addTraits: [], log: "Your warning bells saved dozens of lives." } },
    ],
  },
  {
    id: "rival_duel",
    title: "A Challenge at Dawn",
    text: "An ambitious rival insults your honor in the square and names steel at sunrise.",
    minAge: 18,
    maxAge: 55,
    minFame: 5,
    repeatable: true,
    choices: [
      {
        label: "Meet them at first light",
        check: { stat: "combat", difficulty: 8 },
        outcome: { goldDelta: 30, healthDelta: -5, moodDelta: 8, fameDelta: 12, skillDeltas: [["combat", 3]], addTraits: [], log: "You disarmed your rival with three clean strokes." },
        failOutcome: { goldDelta: 0, healthDelta: -20, moodDelta: -8, fameDelta: -4, skillDeltas: [["combat", 1]], addTraits: [], log: "Your rival's blade nicked your shoulder before seconds intervened." },
      },
      { label: "Turn the crowd with a sharp jest", outcome: { goldDelta: 0, healthDelta: 0, fameDelta: 6, skillDeltas: [["charm", 2]], addTraits: [], log: "Laughter stripped your rival's anger of all teeth." } },
    ],
  },
  {
    id: "bad_harvest",
    title: "The Lean Winter",
    text: "Early frost ruins the autumn grain, and bread prices triple across the province.",
    minAge: 18,
    maxAge: 75,
    repeatable: true,
    choices: [
      { label: "Buy extra provisions (-25 gold)", outcome: { goldDelta: -25, healthDelta: 4, skillDeltas: [], addTraits: [], log: "Your pantry stayed stocked through the white months." } },
      { label: "Share grain with your neighbors (-40 gold)", outcome: { goldDelta: -40, healthDelta: 0, moodDelta: 8, fameDelta: 12, skillDeltas: [], addTraits: ["Generous"], log: "The whole street remembered your kindness when spring came." } },
      { label: "Ration tightly and endure", outcome: { goldDelta: 0, healthDelta: -8, moodDelta: -6, skillDeltas: [["survival", 1]], addTraits: [], log: "You tightened your belt and weathered the frost." } },
    ],
  },
  {
    id: "court_intrigue",
    title: "Whispers in the Gallery",
    text: "A courtier slips you a sealed cipher implicating the Treasurer in grain hoarding.",
    minAge: 24,
    maxAge: 65,
    minFame: 15,
    repeatable: true,
    choices: [
      {
        label: "Decode the cipher and expose the plot",
        check: { stat: "intellect", difficulty: 9 },
        outcome: { goldDelta: 70, healthDelta: 0, moodDelta: 8, fameDelta: 18, skillDeltas: [["knowledge", 3]], addTraits: [], log: "The Crown thanked you publicly and seized the hidden stores." },
        failOutcome: { goldDelta: 0, healthDelta: 0, moodDelta: -5, skillDeltas: [["knowledge", 1]], addTraits: [], log: "The cipher proved incomplete; the Treasurer dismissed the rumor." },
      },
      { label: "Burn the letter and stay clear of politics", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [], addTraits: ["Prudent"], log: "You let the court fight its own shadows." } },
    ],
  },
  {
    id: "mysterious_merchant",
    title: "The Midnight Peddler",
    text: "A lantern-lit cart rolls into town after curfew, stocked with rare tonics and blades.",
    minAge: 18,
    maxAge: 85,
    repeatable: true,
    choices: [
      { label: "Purchase a Healing Draught (-30 gold)", outcome: { goldDelta: -30, healthDelta: 0, skillDeltas: [], addTraits: [], addItem: ["healing_draught", "Healing Draught", 1], log: "You stowed a glowing crimson draught in your pack." } },
      { label: "Haggle for strange curios (-15 gold)", outcome: { goldDelta: -15, healthDelta: 0, skillDeltas: [["trading", 2], ["arcana", 1]], addTraits: [], log: "You bargained down the peddler and learned rare lore." } },
      { label: "Pass by in the dark", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [], addTraits: [], log: "You kept your coin and walked on." } },
    ],
  },
  {
    id: "sea_voyage",
    title: "Voyage to the Sapphire Isles",
    text: "A merchant brig needs capable hands and passengers for a summer crossing.",
    minAge: 18,
    maxAge: 58,
    repeatable: true,
    choices: [
      {
        label: "Navigate through the gale",
        check: { stat: "survival", difficulty: 7 },
        outcome: { goldDelta: 85, healthDelta: -3, moodDelta: 8, fameDelta: 10, skillDeltas: [["survival", 3], ["trading", 1]], addTraits: ["Traveler"], log: "You brought the brig safely into harbor with exotic cargo." },
        failOutcome: { goldDelta: 15, healthDelta: -14, moodDelta: -6, skillDeltas: [["survival", 1]], addTraits: [], log: "The gale snapped the mainmast, though the crew limped ashore." },
      },
      { label: "Stay ashore and invest in cargo (-25 gold)", outcome: { goldDelta: 35, healthDelta: 0, skillDeltas: [["trading", 2]], addTraits: [], log: "Your share of the spice cargo sold cleanly at the docks." } },
    ],
  },
  {
    id: "cursed_shrine",
    title: "The Weeping Obelisk",
    text: "Deep in the marsh stands a black obelisk offering power to whoever touches its stone.",
    minAge: 20,
    maxAge: 70,
    repeatable: false,
    choices: [
      {
        label: "Wrest wisdom from the obelisk",
        check: { stat: "arcana", difficulty: 8 },
        outcome: { goldDelta: 0, healthDelta: -6, fameDelta: 10, skillDeltas: [["arcana", 4]], attrDeltas: [["intellect", 2]], addTraits: [], log: "Dark runes bent to your will and sharpened your mind." },
        failOutcome: { goldDelta: 0, healthDelta: -18, moodDelta: -12, skillDeltas: [], addTraits: ["Cursed"], log: "A chill seeped into your bones as the stone went silent." },
      },
      { label: "Smash the altar with iron", outcome: { goldDelta: 0, healthDelta: -4, moodDelta: 6, fameDelta: 10, skillDeltas: [["combat", 2]], addTraits: ["Brave"], log: "You shattered the dark stone and cleansed the marsh." } },
      { label: "Leave the marsh behind", outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [], addTraits: [], log: "You turned away from the whispering stone." } },
    ],
  },
  {
    id: "elven_starlight_vigil",
    title: "Vigil of the Silver Boughs",
    text: "Under a rare alignment of stars, elders of the Elven groves gather to sing the old songs.",
    minAge: 35,
    maxAge: 160,
    requireSpecies: "Elf",
    repeatable: false,
    choices: [
      { label: "Keep the three-night vigil", outcome: { goldDelta: 0, healthDelta: 8, moodDelta: 12, fameDelta: 14, skillDeltas: [["arcana", 3], ["knowledge", 2]], attrDeltas: [["intellect", 1], ["charisma", 1]], addTraits: ["Star-Blessed"], log: "Starlight lingered in your eyes long after dawn." } },
      { label: "Listen from the outer glade", outcome: { goldDelta: 0, healthDelta: 4, moodDelta: 8, skillDeltas: [["charm", 2]], addTraits: [], log: "The ancient harmonies steadied your heart." } },
    ],
  },
  {
    id: "dwarven_masterwork",
    title: "The Deep Forge",
    text: "A master smith of the mountain halls invites you to temper a blade in dragon-coal embers.",
    minAge: 28,
    maxAge: 120,
    requireSpecies: "Dwarf",
    repeatable: false,
    choices: [
      { label: "Forge a runed steel blade (-30 gold)", outcome: { goldDelta: -30, healthDelta: 0, fameDelta: 14, skillDeltas: [["craft", 4], ["combat", 2]], attrDeltas: [["strength", 1]], addTraits: ["Runesmith"], addItem: ["steel_blade", "Steel Blade", 1], log: "You hammered a masterwork blade from glowing ore." } },
      { label: "Stoke the bellows for a share of coin", outcome: { goldDelta: 45, healthDelta: -2, skillDeltas: [["craft", 2]], attrDeltas: [["endurance", 1]], addTraits: [], log: "Your endurance kept the forge roaring all night." } },
    ],
  },
  {
    id: "royal_summons",
    title: "Summons of the Crown",
    text: "Your deeds echo across the realm. Royal heralds arrive bearing the King's seal.",
    minAge: 25,
    maxAge: 150,
    minFame: 50,
    repeatable: false,
    choices: [
      { label: "Accept a Seat on the High Council", outcome: { goldDelta: 150, healthDelta: 0, moodDelta: 15, fameDelta: 30, skillDeltas: [["charm", 2], ["knowledge", 2]], addTraits: ["Noble"], log: "You took your seat beside the throne as a living legend." } },
      { label: "Request a royal charter for the people", outcome: { goldDelta: 50, healthDelta: 0, moodDelta: 15, fameDelta: 35, skillDeltas: [], addTraits: ["Beloved"], log: "Bards sang your name in every tavern across the kingdom." } },
    ],
  },
  {
    id: "retirement",
    title: "Retirement",
    text: "The time has come to lay down your daily toil and choose how your later years will unfold.",
    minAge: 60,
    maxAge: 90,
    repeatable: false,
    choices: [
      { label: "Rest at last", outcome: { goldDelta: 0, healthDelta: 6, moodDelta: 8, skillDeltas: [], addTraits: [], setProfession: "Retired", log: "You laid down your burdens and rested." } },
      { label: "Mentor the young", outcome: { goldDelta: 0, healthDelta: 0, moodDelta: 8, fameDelta: 8, skillDeltas: [["knowledge", 2]], addTraits: ["Wise"], setProfession: "Retired", log: "You mentored the next generation." } },
      { label: "Tend a quiet garden (-5 gold)", outcome: { goldDelta: -5, healthDelta: 5, moodDelta: 10, skillDeltas: [["farming", 2]], addTraits: [], setProfession: "Retired", log: "You tended herbs and roses in the sun." } },
    ],
  },
  {
    id: "passing_wisdom",
    title: "Passing Wisdom",
    text: "Young travelers gather at your porch to hear how the world was won and weathered.",
    minAge: 60,
    maxAge: 179,
    repeatable: true,
    choices: [
      { label: "Write a memoir", outcome: { goldDelta: 20, healthDelta: 0, moodDelta: 6, fameDelta: 8, skillDeltas: [["knowledge", 2]], addTraits: ["Author"], log: "Copies of your memoir circulated far and wide." } },
      { label: "Teach the village children", outcome: { goldDelta: 0, healthDelta: 0, moodDelta: 8, fameDelta: 5, skillDeltas: [["charm", 2]], addTraits: ["Wise"], log: "You taught the children by the oak tree." } },
      { label: "Keep your counsel", outcome: { goldDelta: 0, healthDelta: 2, skillDeltas: [], addTraits: [], log: "You watched the evening sky in peaceful silence." } },
    ],
  },
  {
    id: "aging_ailment",
    title: "An Ailment",
    text: "Winter brings stiff joints and a stubborn cough that lingers.",
    minAge: 60,
    maxAge: 179,
    repeatable: true,
    choices: [
      { label: "Rest and recover", outcome: { goldDelta: 0, healthDelta: 8, skillDeltas: [], addTraits: [], log: "You rested through the illness." } },
      { label: "Stubbornly push on", outcome: { goldDelta: 0, healthDelta: -8, skillDeltas: [], addTraits: ["Tough"], log: "You pushed through the illness." } },
      { label: "Pay a master healer (-30 gold)", outcome: { goldDelta: -30, healthDelta: 14, moodDelta: 6, skillDeltas: [], addTraits: [], log: "The healer's tonic restored your strength." } },
    ],
  },
  {
    id: "legacy",
    title: "Your Legacy",
    text: "You weigh what monument or memory your name will leave behind.",
    minAge: 68,
    maxAge: 179,
    repeatable: false,
    choices: [
      { label: "Endow a temple shrine (-50 gold)", outcome: { goldDelta: -50, healthDelta: 0, moodDelta: 10, fameDelta: 18, skillDeltas: [], addTraits: ["Generous"], log: "Your endowment carved your name into the temple pillars." } },
      { label: "Hoard your wealth", outcome: { goldDelta: 0, healthDelta: 0, fameDelta: -4, skillDeltas: [], addTraits: ["Miser"], log: "You counted your chests behind bolted doors." } },
      { label: "Provide for kin (-30 gold)", outcome: { goldDelta: -30, healthDelta: 0, moodDelta: 10, fameDelta: 10, skillDeltas: [], addTraits: ["Family"], log: "You secured land and coin for those who follow." } },
    ],
  },
  {
    id: "reflection",
    title: "Reflection",
    text: "On a still autumn evening, you look back across the long road of your life.",
    minAge: 65,
    maxAge: 179,
    repeatable: true,
    choices: [
      { label: "Feel proud of the road walked", outcome: { goldDelta: 0, healthDelta: 3, moodDelta: 10, skillDeltas: [], addTraits: ["Content"], log: "You looked back with quiet pride." } },
      { label: "Dwell on old regrets", outcome: { goldDelta: 0, healthDelta: -3, moodDelta: -8, skillDeltas: [], addTraits: ["Regretful"], log: "Old ghosts lingered in the twilight." } },
      { label: "Make peace with everything", outcome: { goldDelta: 0, healthDelta: 5, moodDelta: 12, skillDeltas: [], addTraits: ["At Peace"], log: "You made peace with the turning of the world." } },
    ],
  },
  {
    id: "elder_harvest_festival",
    title: "Toast of the Elders",
    text: "The town raises a lantern parade in honor of its eldest citizens.",
    minAge: 72,
    maxAge: 179,
    repeatable: true,
    choices: [
      { label: "Speak at the town square", outcome: { goldDelta: 0, healthDelta: 2, moodDelta: 10, fameDelta: 8, skillDeltas: [["charm", 1]], addTraits: [], log: "Your blessing drew warm cheers beneath the lanterns." } },
      { label: "Gift silver to the young apprentices (-15 gold)", outcome: { goldDelta: -15, healthDelta: 2, moodDelta: 10, fameDelta: 10, skillDeltas: [], addTraits: ["Generous"], log: "You pressed silver into eager hands." } },
    ],
  },
];
