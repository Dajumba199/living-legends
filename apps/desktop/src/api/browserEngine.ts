import type {
  ActivityView,
  Appearance,
  EventView,
  GameState,
  SaveSlotSummary,
  SessionSnapshot,
  TurnDelta,
  TurnResult,
} from "../types/game";
import {
  PREVIEW_EVENTS,
  type PreviewEvent,
  type PreviewOutcome,
  type PreviewSkillCheck,
} from "./browserEvents";

interface StoredPreviewSave {
  meta: SaveSlotSummary;
  state: GameState;
}

const PREVIEW_KEY = "living_legends_preview_saves_v2";

const DEFAULT_APPEARANCE: Appearance = {
  skin_tone: 1,
  hair_style: 1,
  hair_color: 1,
  eye_style: 0,
  eye_color: 0,
  facial_hair: 0,
  accessory: 0,
};

function loadPreviewMap(): Record<string, StoredPreviewSave> {
  try {
    const raw = localStorage.getItem(PREVIEW_KEY);
    return raw ? (JSON.parse(raw) as Record<string, StoredPreviewSave>) : {};
  } catch {
    return {};
  }
}

function savePreviewMap(map: Record<string, StoredPreviewSave>): void {
  localStorage.setItem(PREVIEW_KEY, JSON.stringify(map));
}

function nextPreviewRng(state: GameState): number {
  const s = (state.rng.state * 1664525 + 1013904223) >>> 0;
  state.rng.state = s;
  state.rng.steps += 1;
  return s / 0x100000000;
}

function hasItem(state: GameState, itemId: string): boolean {
  return state.character.inventory.some((i) => i.item_id === itemId && i.quantity > 0);
}

function checkSuccessChance(state: GameState, check: PreviewSkillCheck): number {
  const c = state.character;
  const skill = c.skills[check.stat] ?? 0;
  const directAttr = c.attributes[check.stat] ?? 0;
  let linked = 0;
  if (check.stat === "combat" || check.stat === "labor") {
    linked = Math.floor((c.attributes.strength ?? 5) / 2);
  } else if (check.stat === "knowledge" || check.stat === "arcana" || check.stat === "craft") {
    linked = Math.floor((c.attributes.intellect ?? 5) / 2);
  } else if (check.stat === "charm" || check.stat === "trading") {
    linked = Math.floor((c.attributes.charisma ?? 5) / 2);
  } else if (
    check.stat === "survival" ||
    check.stat === "stealth" ||
    check.stat === "mobility" ||
    check.stat === "farming"
  ) {
    linked = Math.floor((c.attributes.endurance ?? 5) / 2);
  }
  let bonus = 0;
  if (c.traits.includes("Lucky")) bonus += 2;
  if (c.mood >= 80) bonus += 1;
  else if (c.mood <= 25) bonus -= 1;
  if (hasItem(state, "steel_blade") && (check.stat === "combat" || check.stat === "strength")) {
    bonus += 2;
  }
  if (
    hasItem(state, "scholars_tome") &&
    (check.stat === "intellect" || check.stat === "knowledge" || check.stat === "arcana")
  ) {
    bonus += 2;
  }
  if (hasItem(state, "merchant_ledger") && (check.stat === "trading" || check.stat === "charisma")) {
    bonus += 2;
  }
  const score = skill + directAttr + linked + bonus;
  return Math.max(10, Math.min(95, 55 + (score - check.difficulty) * 6));
}

function professionAnnualWage(state: GameState): number {
  const c = state.character;
  if (!c.is_alive || c.age_years < 13 || !c.profession) return 0;
  const sk = (k: string) => Math.max(0, c.skills[k] ?? 0);
  switch (c.profession) {
    case "Apprentice":
      return 12 + sk("craft");
    case "Laborer":
      return 20 + sk("labor") * 2;
    case "Merchant":
      return 28 + sk("trading") * 4;
    case "Soldier":
      return 24 + sk("combat") * 3;
    case "Scholar":
      return 26 + sk("knowledge") * 4;
    case "Knight":
      return 42 + sk("combat") * 4;
    case "Guildmaster":
      return 65 + sk("trading") * 5;
    case "Archmage":
      return 70 + sk("arcana") * 5;
    case "Retired":
      return 10;
    default:
      return 15;
  }
}

function maxLifespan(species: string): number {
  switch (species.trim().toLowerCase()) {
    case "elf":
      return 180;
    case "dwarf":
      return 140;
    case "halfling":
      return 115;
    case "human":
      return 105;
    default:
      return 120;
  }
}

function listActivities(state: GameState): ActivityView[] {
  const canAct =
    state.character.is_alive && !state.pending_event_id && state.actions_remaining > 0;
  const gold = state.character.gold;
  return [
    { id: "train_arms", label: "Train Arms", description: "+1 Combat, +1 Strength (-5 HP)", gold_cost: 0, available: canAct && state.character.health > 10 },
    { id: "study_tomes", label: "Study Tomes", description: "+1 Knowledge, +1 Intellect", gold_cost: 0, available: canAct },
    { id: "work_shift", label: "Odd Jobs", description: "+18 Gold, +1 Labor (-3 Mood)", gold_cost: 0, available: canAct },
    { id: "rest_recover", label: "Rest & Feast", description: "+12 HP, +10 Mood (-10 Gold)", gold_cost: 10, available: canAct && gold >= 10 },
    { id: "socialize_tavern", label: "Visit Tavern", description: "+1 Charm, +8 Mood, +2 Fame (-10 Gold)", gold_cost: 10, available: canAct && gold >= 10 },
    { id: "buy_draught", label: "Buy Healing Draught", description: "Adds consumable (+25 HP when used)", gold_cost: 30, available: canAct && gold >= 30 },
    { id: "buy_blade", label: "Buy Steel Blade", description: "+2 to Combat checks (passive)", gold_cost: 60, available: canAct && gold >= 60 && !hasItem(state, "steel_blade") },
    { id: "buy_tome", label: "Buy Scholar's Tome", description: "+2 to Intellect & Arcana checks", gold_cost: 60, available: canAct && gold >= 60 && !hasItem(state, "scholars_tome") },
    { id: "buy_ledger", label: "Buy Merchant Ledger", description: "+2 to Trading & Charisma checks", gold_cost: 60, available: canAct && gold >= 60 && !hasItem(state, "merchant_ledger") },
  ];
}

function toEventView(ev: PreviewEvent, state: GameState): EventView {
  return {
    id: ev.id,
    title: ev.title,
    text: ev.text,
    choices: ev.choices.map((c, index) => ({
      index,
      label: c.label,
      gold_delta: c.outcome.goldDelta,
      health_delta: c.outcome.healthDelta,
      affordable: c.outcome.goldDelta >= 0 || state.character.gold + c.outcome.goldDelta >= 0,
      check_stat: c.check ? c.check.stat : null,
      success_chance: c.check ? checkSuccessChance(state, c.check) : null,
    })),
  };
}

function makeSnapshot(entry: StoredPreviewSave): SessionSnapshot {
  const ev = entry.state.pending_event_id
    ? PREVIEW_EVENTS.find((e) => e.id === entry.state.pending_event_id) ?? null
    : null;
  return {
    save_id: entry.meta.id,
    save_name: entry.meta.name,
    state: entry.state,
    pending_event: ev ? toEventView(ev, entry.state) : null,
    available_activities: listActivities(entry.state),
  };
}

function syncMeta(entry: StoredPreviewSave): void {
  const now = new Date().toISOString().replace("T", " ").slice(0, 19);
  entry.meta.updated_at = now;
  entry.meta.last_played_at = now;
  entry.meta.age_years = entry.state.character.age_years;
  entry.meta.health = entry.state.character.health;
  entry.meta.gold = entry.state.character.gold;
  entry.meta.is_alive = entry.state.character.is_alive;
  entry.meta.profession = entry.state.character.profession;
  entry.meta.year = entry.state.calendar.year;
  entry.meta.fame = entry.state.character.fame;
  entry.meta.appearance = entry.state.character.appearance;
}

function pushLog(s: GameState, eventType: string, title: string, description: string): void {
  const seq = s.event_log.length > 0 ? s.event_log[s.event_log.length - 1].sequence + 1 : 1;
  s.event_log.push({
    sequence: seq,
    event_type: eventType,
    title,
    description,
    year: s.calendar.year,
    month: s.calendar.month,
    day: s.calendar.day,
  });
}

function applyOutcome(s: GameState, o: PreviewOutcome, newTraits: string[]): void {
  const c = s.character;
  c.gold = Math.max(0, c.gold + o.goldDelta);
  c.health = Math.max(0, Math.min(100, c.health + o.healthDelta));
  c.mood = Math.max(0, Math.min(100, c.mood + (o.moodDelta ?? 0)));
  c.fame = Math.max(0, c.fame + (o.fameDelta ?? 0));
  for (const [skill, delta] of o.skillDeltas) {
    c.skills[skill] = (c.skills[skill] ?? 0) + delta;
  }
  for (const [attr, delta] of o.attrDeltas ?? []) {
    c.attributes[attr] = Math.max(1, (c.attributes[attr] ?? 5) + delta);
  }
  for (const trait of o.addTraits) {
    if (!c.traits.includes(trait)) {
      c.traits.push(trait);
      c.traits.sort();
      newTraits.push(trait);
    }
  }
  if (o.setProfession) c.profession = o.setProfession;
  if (o.addItem) {
    const [id, name, qty] = o.addItem;
    const existing = c.inventory.find((i) => i.item_id === id);
    if (existing) existing.quantity += qty;
    else c.inventory.push({ item_id: id, name, quantity: qty });
  }
}

export const previewStore = {
  listSaves(): SaveSlotSummary[] {
    const map = loadPreviewMap();
    return Object.values(map)
      .map((x) => x.meta)
      .sort((a, b) => b.last_played_at.localeCompare(a.last_played_at));
  },

  createLife(name: string, species: string, seed?: number, appearance?: Appearance): SessionSnapshot {
    const map = loadPreviewMap();
    const id = crypto.randomUUID();
    const now = new Date().toISOString().replace("T", " ").slice(0, 19);
    const chosenSeed = seed ?? Math.floor(Date.now() % 1_000_000_000);
    const sp = species.trim().toLowerCase();
    const attrs =
      sp === "elf"
        ? { strength: 4, intellect: 7, charisma: 6, endurance: 4 }
        : sp === "dwarf"
          ? { strength: 7, intellect: 4, charisma: 3, endurance: 8 }
          : sp === "halfling"
            ? { strength: 3, intellect: 5, charisma: 7, endurance: 6 }
            : { strength: 5, intellect: 5, charisma: 5, endurance: 5 };
    const startTraits =
      sp === "elf"
        ? ["Long-Lived"]
        : sp === "dwarf"
          ? ["Stout"]
          : sp === "halfling"
            ? ["Lucky"]
            : sp === "human"
              ? ["Adaptable"]
              : [];
    const look = appearance ?? { ...DEFAULT_APPEARANCE };
    const state: GameState = {
      character: {
        id: crypto.randomUUID(),
        name,
        species,
        age_years: 0,
        health: 100,
        gold: 0,
        mood: 75,
        fame: 0,
        is_alive: true,
        profession: null,
        attributes: attrs,
        skills: {},
        traits: startTraits,
        inventory: [],
        appearance: look,
      },
      world: { name: "Living Legends", seed: chosenSeed, generation_version: 1 },
      calendar: { year: 0, month: 1, day: 1 },
      rng: { state: chosenSeed, steps: 0 },
      event_log: [],
      pending_event_id: null,
      actions_remaining: 2,
    };
    const entry: StoredPreviewSave = {
      meta: {
        id,
        name: `${name} (${species})`,
        save_version: 1,
        created_at: now,
        updated_at: now,
        last_played_at: now,
        character_name: name,
        species,
        age_years: 0,
        health: 100,
        gold: 0,
        is_alive: true,
        profession: null,
        year: 0,
        fame: 0,
        appearance: look,
      },
      state,
    };
    map[id] = entry;
    savePreviewMap(map);
    return makeSnapshot(entry);
  },

  loadLife(saveId: string): SessionSnapshot {
    const map = loadPreviewMap();
    const entry = map[saveId];
    if (!entry) throw new Error(`Save not found: ${saveId}`);
    syncMeta(entry);
    savePreviewMap(map);
    return makeSnapshot(entry);
  },

  advanceYear(saveId: string): TurnResult {
    const map = loadPreviewMap();
    const entry = map[saveId];
    if (!entry) throw new Error(`Save not found: ${saveId}`);
    const s = entry.state;
    if (!s.character.is_alive || s.pending_event_id) {
      return { snapshot: makeSnapshot(entry), delta: null };
    }
    const agedFrom = s.character.age_years;
    const prevHp = s.character.health;
    const prevGold = s.character.gold;
    const prevMood = s.character.mood;

    s.calendar.year += 1;
    s.character.age_years += 1;
    s.actions_remaining = 2;

    const wage = professionAnnualWage(s);
    if (wage > 0) s.character.gold += wage;

    if (s.character.mood > 65) s.character.mood = Math.max(65, s.character.mood - 2);
    else if (s.character.mood < 65) s.character.mood = Math.min(65, s.character.mood + 2);

    const age = s.character.age_years;
    const moodPenalty = s.character.mood < 25 ? -1 : 0;
    const drift = age < 20 ? 0 : age < 50 ? -1 : age < 75 ? -2 : -3;
    const jitter = Math.floor(nextPreviewRng(s) * 5) - 2;
    s.character.health = Math.max(0, Math.min(100, s.character.health + drift + moodPenalty + jitter));

    const maxLife = maxLifespan(s.character.species);
    const seniorAge = Math.floor((maxLife * 55) / 100);
    const oldAgeDeath =
      age >= maxLife ||
      (age >= seniorAge &&
        nextPreviewRng(s) < Math.min(1, (age - seniorAge + 1) / Math.max(1, maxLife - seniorAge)));

    if (s.character.health <= 0 || oldAgeDeath) {
      const cause = s.character.health <= 0 ? "illness" : "old age";
      s.character.is_alive = false;
      s.character.health = 0;
      s.pending_event_id = null;
      pushLog(s, "death", "Death", `Died of ${cause} at age ${age}.`);
    } else {
      const eligible = PREVIEW_EVENTS.filter((e) => {
        if (age < e.minAge || age > e.maxAge) return false;
        if (s.character.fame < (e.minFame ?? 0)) return false;
        if (e.requireSpecies && e.requireSpecies.toLowerCase() !== s.character.species.trim().toLowerCase()) {
          return false;
        }
        if (!e.repeatable && s.event_log.some((l) => l.event_type === e.id)) return false;
        if (e.requireTrait && !s.character.traits.includes(e.requireTrait)) return false;
        if (e.excludeTrait && s.character.traits.includes(e.excludeTrait)) return false;
        return true;
      });
      if (eligible.length > 0) {
        const picked = eligible[Math.floor(nextPreviewRng(s) * eligible.length)];
        s.pending_event_id = picked.id;
      }
    }

    syncMeta(entry);
    savePreviewMap(map);
    const delta: TurnDelta = {
      aged_from: agedFrom,
      aged_to: s.character.age_years,
      health_delta: s.character.health - prevHp,
      gold_delta: s.character.gold - prevGold,
      mood_delta: s.character.mood - prevMood,
      fame_delta: 0,
      annual_wage: wage,
      check_succeeded: null,
      new_traits: [],
      removed_traits: [],
      skill_deltas: [],
      new_profession: null,
    };
    return { snapshot: makeSnapshot(entry), delta };
  },

  chooseOption(saveId: string, choiceIndex: number): TurnResult {
    const map = loadPreviewMap();
    const entry = map[saveId];
    if (!entry) throw new Error(`Save not found: ${saveId}`);
    const s = entry.state;
    const ev = PREVIEW_EVENTS.find((e) => e.id === s.pending_event_id);
    if (!ev) throw new Error("No pending event");
    const ch = ev.choices[choiceIndex];
    if (!ch) throw new Error("Invalid choice");
    if (ch.outcome.goldDelta < 0 && s.character.gold + ch.outcome.goldDelta < 0) {
      throw new Error("Not enough gold");
    }

    const prevHp = s.character.health;
    const prevGold = s.character.gold;
    const prevMood = s.character.mood;
    const prevFame = s.character.fame;
    const prevProf = s.character.profession;
    const prevSkills = { ...s.character.skills };
    const newTraits: string[] = [];

    let checkSucceeded: boolean | null = null;
    let chosenOutcome = ch.outcome;
    if (ch.check) {
      const pct = checkSuccessChance(s, ch.check);
      checkSucceeded = nextPreviewRng(s) < pct / 100;
      if (!checkSucceeded && ch.failOutcome) {
        chosenOutcome = ch.failOutcome;
      }
    }

    s.pending_event_id = null;
    applyOutcome(s, chosenOutcome, newTraits);
    pushLog(s, ev.id, ev.title, chosenOutcome.log);

    if (s.character.health <= 0) {
      s.character.is_alive = false;
      s.character.health = 0;
      pushLog(s, "death", "Death", `Died of fatal injuries at age ${s.character.age_years}.`);
    }

    syncMeta(entry);
    savePreviewMap(map);

    const skillDeltas = Object.entries(s.character.skills)
      .map(([skill, val]) => ({ skill, delta: val - (prevSkills[skill] ?? 0) }))
      .filter((x) => x.delta !== 0);

    const delta: TurnDelta = {
      aged_from: s.character.age_years,
      aged_to: s.character.age_years,
      health_delta: s.character.health - prevHp,
      gold_delta: s.character.gold - prevGold,
      mood_delta: s.character.mood - prevMood,
      fame_delta: s.character.fame - prevFame,
      annual_wage: 0,
      check_succeeded: checkSucceeded,
      new_traits: newTraits,
      removed_traits: [],
      skill_deltas: skillDeltas,
      new_profession: s.character.profession !== prevProf ? s.character.profession : null,
    };
    return { snapshot: makeSnapshot(entry), delta };
  },

  performActivity(saveId: string, activityId: string): TurnResult {
    const map = loadPreviewMap();
    const entry = map[saveId];
    if (!entry) throw new Error(`Save not found: ${saveId}`);
    const s = entry.state;
    if (!s.character.is_alive || s.pending_event_id || s.actions_remaining <= 0) {
      throw new Error("No actions remaining this year.");
    }

    const prevHp = s.character.health;
    const prevGold = s.character.gold;
    const prevMood = s.character.mood;
    const prevFame = s.character.fame;
    const prevSkills = { ...s.character.skills };
    const newTraits: string[] = [];

    let log = "";
    switch (activityId) {
      case "train_arms":
        if (s.character.health <= 10) throw new Error("Too wounded to train.");
        applyOutcome(s, { goldDelta: 0, healthDelta: -5, skillDeltas: [["combat", 1]], attrDeltas: [["strength", 1]], addTraits: [], log: "" }, newTraits);
        log = "You drilled with sword and shield.";
        break;
      case "study_tomes":
        applyOutcome(s, { goldDelta: 0, healthDelta: 0, skillDeltas: [["knowledge", 1]], attrDeltas: [["intellect", 1]], addTraits: [], log: "" }, newTraits);
        log = "You studied history and natural philosophy.";
        break;
      case "work_shift":
        applyOutcome(s, { goldDelta: 18, healthDelta: 0, moodDelta: -3, skillDeltas: [["labor", 1]], addTraits: [], log: "" }, newTraits);
        log = "You worked odd shifts around the market.";
        break;
      case "rest_recover":
        if (s.character.gold < 10) throw new Error("Need 10 Gold.");
        applyOutcome(s, { goldDelta: -10, healthDelta: 12, moodDelta: 10, skillDeltas: [], addTraits: [], log: "" }, newTraits);
        log = "You rested in comfort and restored your vigor.";
        break;
      case "socialize_tavern":
        if (s.character.gold < 10) throw new Error("Need 10 Gold.");
        applyOutcome(s, { goldDelta: -10, healthDelta: 0, moodDelta: 8, fameDelta: 2, skillDeltas: [["charm", 1]], addTraits: [], log: "" }, newTraits);
        log = "You swapped stories at the tavern and made acquaintances.";
        break;
      case "buy_draught":
        if (s.character.gold < 30) throw new Error("Need 30 Gold.");
        applyOutcome(s, { goldDelta: -30, healthDelta: 0, skillDeltas: [], addTraits: [], addItem: ["healing_draught", "Healing Draught", 1], log: "" }, newTraits);
        log = "Purchased a Healing Draught.";
        break;
      case "buy_blade":
        if (s.character.gold < 60) throw new Error("Need 60 Gold.");
        applyOutcome(s, { goldDelta: -60, healthDelta: 0, skillDeltas: [], addTraits: [], addItem: ["steel_blade", "Steel Blade", 1], log: "" }, newTraits);
        log = "Purchased a Steel Blade.";
        break;
      case "buy_tome":
        if (s.character.gold < 60) throw new Error("Need 60 Gold.");
        applyOutcome(s, { goldDelta: -60, healthDelta: 0, skillDeltas: [], addTraits: [], addItem: ["scholars_tome", "Scholar's Tome", 1], log: "" }, newTraits);
        log = "Purchased a Scholar's Tome.";
        break;
      case "buy_ledger":
        if (s.character.gold < 60) throw new Error("Need 60 Gold.");
        applyOutcome(s, { goldDelta: -60, healthDelta: 0, skillDeltas: [], addTraits: [], addItem: ["merchant_ledger", "Merchant Ledger", 1], log: "" }, newTraits);
        log = "Purchased a Merchant Ledger.";
        break;
      default:
        throw new Error(`Unknown activity: ${activityId}`);
    }

    s.actions_remaining -= 1;
    pushLog(s, "activity", "Annual Activity", log);
    syncMeta(entry);
    savePreviewMap(map);

    const skillDeltas = Object.entries(s.character.skills)
      .map(([skill, val]) => ({ skill, delta: val - (prevSkills[skill] ?? 0) }))
      .filter((x) => x.delta !== 0);

    return {
      snapshot: makeSnapshot(entry),
      delta: {
        aged_from: s.character.age_years,
        aged_to: s.character.age_years,
        health_delta: s.character.health - prevHp,
        gold_delta: s.character.gold - prevGold,
        mood_delta: s.character.mood - prevMood,
        fame_delta: s.character.fame - prevFame,
        annual_wage: 0,
        check_succeeded: null,
        new_traits: newTraits,
        removed_traits: [],
        skill_deltas: skillDeltas,
        new_profession: null,
      },
    };
  },

  useItem(saveId: string, itemId: string): TurnResult {
    const map = loadPreviewMap();
    const entry = map[saveId];
    if (!entry) throw new Error(`Save not found: ${saveId}`);
    const s = entry.state;
    if (itemId !== "healing_draught") {
      throw new Error("This item grants a passive bonus.");
    }
    const idx = s.character.inventory.findIndex((i) => i.item_id === itemId && i.quantity > 0);
    if (idx < 0) throw new Error("You do not have a Healing Draught.");
    const prevHp = s.character.health;
    const prevMood = s.character.mood;
    s.character.inventory[idx].quantity -= 1;
    if (s.character.inventory[idx].quantity <= 0) {
      s.character.inventory.splice(idx, 1);
    }
    s.character.health = Math.min(100, s.character.health + 25);
    s.character.mood = Math.min(100, s.character.mood + 5);
    pushLog(s, "item_used", "Healing Draught", "You drank a Healing Draught and recovered 25 Vitality.");
    syncMeta(entry);
    savePreviewMap(map);
    return {
      snapshot: makeSnapshot(entry),
      delta: {
        aged_from: s.character.age_years,
        aged_to: s.character.age_years,
        health_delta: s.character.health - prevHp,
        gold_delta: 0,
        mood_delta: s.character.mood - prevMood,
        fame_delta: 0,
        annual_wage: 0,
        check_succeeded: null,
        new_traits: [],
        removed_traits: [],
        skill_deltas: [],
        new_profession: null,
      },
    };
  },

  deleteLife(saveId: string): boolean {
    const map = loadPreviewMap();
    if (!map[saveId]) return false;
    delete map[saveId];
    savePreviewMap(map);
    return true;
  },

  backupSaves(): string {
    return "browser-preview-backup.json";
  },
};
