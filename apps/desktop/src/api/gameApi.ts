import { invoke } from "@tauri-apps/api/core";
import type {
  EventView,
  GameState,
  SaveSlotSummary,
  SessionSnapshot,
  ShopItem,
  TurnDelta,
  TurnResult,
} from "../types/game";

function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function listSaves(): Promise<SaveSlotSummary[]> {
  if (isTauri()) {
    return invoke<SaveSlotSummary[]>("list_saves");
  }
  return previewStore.listSaves();
}

export async function createLife(
  name: string,
  species: string,
  seed?: number,
): Promise<SessionSnapshot> {
  if (isTauri()) {
    return invoke<SessionSnapshot>("create_life", {
      name,
      species,
      seed: seed ?? null,
    });
  }
  return previewStore.createLife(name, species, seed);
}

export async function loadLife(saveId: string): Promise<SessionSnapshot> {
  if (isTauri()) {
    return invoke<SessionSnapshot>("load_life", { saveId });
  }
  return previewStore.loadLife(saveId);
}

export async function advanceYear(saveId: string): Promise<TurnResult> {
  if (isTauri()) {
    return invoke<TurnResult>("advance_year", { saveId });
  }
  return previewStore.advanceYear(saveId);
}

export async function chooseOption(
  saveId: string,
  choiceIndex: number,
): Promise<TurnResult> {
  if (isTauri()) {
    return invoke<TurnResult>("choose_option", { saveId, choiceIndex });
  }
  return previewStore.chooseOption(saveId, choiceIndex);
}

export async function shopCatalog(saveId: string): Promise<ShopItem[]> {
  if (isTauri()) {
    return invoke<ShopItem[]>("shop_catalog", { saveId });
  }
  return previewStore.shopCatalog(saveId);
}

export async function buyItem(saveId: string, itemId: string): Promise<TurnResult> {
  if (isTauri()) {
    return invoke<TurnResult>("buy_item", { saveId, itemId });
  }
  return previewStore.buyItem(saveId, itemId);
}

export async function succeedLife(saveId: string): Promise<SessionSnapshot> {
  if (isTauri()) {
    return invoke<SessionSnapshot>("succeed_life", { saveId });
  }
  return previewStore.succeedLife(saveId);
}

export async function deleteLife(saveId: string): Promise<boolean> {
  if (isTauri()) {
    return invoke<boolean>("delete_life", { saveId });
  }
  return previewStore.deleteLife(saveId);
}

export async function backupSaves(): Promise<string> {
  if (isTauri()) {
    return invoke<string>("backup_saves");
  }
  return previewStore.backupSaves();
}

// ---------------------------------------------------------------------------
// Browser preview fallback (mirrors game-core/life.rs when running in Vite)
// ---------------------------------------------------------------------------

interface PreviewOutcome {
  goldDelta: number;
  healthDelta: number;
  skillDeltas: Array<[string, number]>;
  addTraits: string[];
  setProfession?: string;
  log: string;
}

interface PreviewEvent {
  id: string;
  title: string;
  text: string;
  minAge: number;
  maxAge: number;
  requireTrait?: string;
  excludeTrait?: string;
  repeatable: boolean;
  choices: Array<{ label: string; outcome: PreviewOutcome }>;
}

interface PreviewShopItem {
  id: string;
  name: string;
  price: number;
  minAge: number;
  repeatable: boolean;
}

/** Mirrors `game-core::shop` so the browser preview can price goods. */
const PREVIEW_SHOP: PreviewShopItem[] = [
  { id: "herb_bundle", name: "Herb Bundle", price: 8, minAge: 6, repeatable: true },
  { id: "warm_cloak", name: "Warm Cloak", price: 14, minAge: 6, repeatable: false },
  { id: "hand_tools", name: "Hand Tools", price: 18, minAge: 8, repeatable: false },
  { id: "old_book", name: "Old Book", price: 26, minAge: 9, repeatable: false },
  { id: "short_sword", name: "Short Sword", price: 40, minAge: 14, repeatable: false },
  { id: "horse", name: "Horse", price: 70, minAge: 12, repeatable: false },
  { id: "cart", name: "Trade Cart", price: 110, minAge: 16, repeatable: false },
  { id: "small_house", name: "Small House", price: 180, minAge: 20, repeatable: false },
];

const PREVIEW_EVENTS: PreviewEvent[] = [
  {
    id: "first_steps",
    title: "First Steps",
    text: "As a toddler you take your first wobbly steps.",
    minAge: 1,
    maxAge: 4,
    repeatable: false,
    choices: [
      {
        label: "Practice until you walk",
        outcome: { goldDelta: 0, healthDelta: 2, skillDeltas: [["mobility", 2]], addTraits: [], log: "You walked early." },
      },
      {
        label: "Crawl everywhere",
        outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["mobility", 1]], addTraits: ["Cautious"], log: "You took your time." },
      },
      {
        label: "Cry until carried",
        outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [], addTraits: ["Pampered"], log: "You were carried everywhere." },
      },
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
      {
        label: "Study hard",
        outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["knowledge", 2]], addTraits: [], log: "You studied diligently." },
      },
      {
        label: "Make friends",
        outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["charm", 1]], addTraits: ["Gregarious"], log: "You made many friends." },
      },
      {
        label: "Skip lessons",
        outcome: { goldDelta: 0, healthDelta: -2, skillDeltas: [["stealth", 1]], addTraits: ["Sneaky"], log: "You skipped lessons to explore." },
      },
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
      {
        label: "Rest and recover",
        outcome: { goldDelta: 0, healthDelta: 8, skillDeltas: [], addTraits: [], log: "You rested and recovered." },
      },
      {
        label: "Tough it out",
        outcome: { goldDelta: 0, healthDelta: -6, skillDeltas: [], addTraits: ["Tough"], log: "You gritted through the fever." },
      },
      {
        label: "Take a bitter remedy",
        outcome: { goldDelta: -10, healthDelta: 12, skillDeltas: [], addTraits: [], log: "The healer's remedy cost coin but worked." },
      },
    ],
  },
  {
    id: "apprenticeship",
    title: "An Apprenticeship",
    text: "A master offers to take you on as an apprentice.",
    minAge: 13,
    maxAge: 20,
    repeatable: false,
    choices: [
      {
        label: "Accept",
        outcome: { goldDelta: 10, healthDelta: 0, skillDeltas: [["craft", 3]], addTraits: [], setProfession: "Apprentice", log: "You became an apprentice." },
      },
      {
        label: "Refuse and learn alone",
        outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["craft", 1]], addTraits: ["Independent"], log: "You taught yourself." },
      },
      {
        label: "Demand a wage",
        outcome: { goldDelta: 30, healthDelta: 0, skillDeltas: [["craft", 1]], addTraits: ["Greedy"], log: "You negotiated a wage." },
      },
    ],
  },
  {
    id: "first_profession",
    title: "Choosing a Trade",
    text: "The time has come to choose how you will earn a living.",
    minAge: 16,
    maxAge: 59,
    repeatable: false,
    choices: [
      {
        label: "Become a merchant",
        outcome: { goldDelta: 50, healthDelta: 0, skillDeltas: [["trading", 2]], addTraits: [], setProfession: "Merchant", log: "You became a merchant." },
      },
      {
        label: "Become a laborer",
        outcome: { goldDelta: 40, healthDelta: -2, skillDeltas: [["labor", 2]], addTraits: [], setProfession: "Laborer", log: "You toiled as a laborer." },
      },
      {
        label: "Enlist as a soldier",
        outcome: { goldDelta: 30, healthDelta: -5, skillDeltas: [["combat", 2]], addTraits: ["Brave"], setProfession: "Soldier", log: "You enlisted as a soldier." },
      },
    ],
  },
  {
    id: "romance",
    title: "A Suitor",
    text: "Someone has taken a liking to you.",
    minAge: 18,
    maxAge: 59,
    excludeTrait: "Married",
    repeatable: true,
    choices: [
      {
        label: "Marry them",
        outcome: { goldDelta: -30, healthDelta: 0, skillDeltas: [["charm", 1]], addTraits: ["Married"], log: "You married." },
      },
      {
        label: "Decline politely",
        outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["charm", 1]], addTraits: [], log: "You stayed single." },
      },
      {
        label: "Court them slowly",
        outcome: { goldDelta: -10, healthDelta: 0, skillDeltas: [["charm", 2]], addTraits: [], log: "You courted at leisure." },
      },
    ],
  },
  {
    id: "wanderlust",
    title: "Wanderlust",
    text: "The road calls, and distant lands beckon.",
    minAge: 18,
    maxAge: 59,
    repeatable: true,
    choices: [
      {
        label: "Set out on a long journey",
        outcome: { goldDelta: -20, healthDelta: -3, skillDeltas: [["survival", 2]], addTraits: ["Traveler"], log: "You traveled far." },
      },
      {
        label: "Stay close to home",
        outcome: { goldDelta: 10, healthDelta: 2, skillDeltas: [["farming", 1]], addTraits: [], log: "You stayed close to home." },
      },
      {
        label: "Take a short trip",
        outcome: { goldDelta: -5, healthDelta: 0, skillDeltas: [["survival", 1]], addTraits: [], log: "You took a short trip." },
      },
    ],
  },
  {
    id: "war_call",
    title: "The Call to War",
    text: "War breaks out and conscription notices go up.",
    minAge: 18,
    maxAge: 40,
    repeatable: true,
    choices: [
      {
        label: "Fight for your home",
        outcome: { goldDelta: 100, healthDelta: -20, skillDeltas: [["combat", 5]], addTraits: ["Veteran", "Brave"], log: "You fought in the war." },
      },
      {
        label: "Flee to another land",
        outcome: { goldDelta: -20, healthDelta: 0, skillDeltas: [["stealth", 2]], addTraits: ["Coward"], log: "You fled the war." },
      },
      {
        label: "Pay to avoid service",
        outcome: { goldDelta: -80, healthDelta: 0, skillDeltas: [], addTraits: [], log: "You bought your way out." },
      },
    ],
  },
  {
    id: "windfall",
    title: "A Windfall",
    text: "Fortune smiles: you come into unexpected coin.",
    minAge: 20,
    maxAge: 59,
    repeatable: true,
    choices: [
      {
        label: "Keep it all",
        outcome: { goldDelta: 100, healthDelta: 0, skillDeltas: [], addTraits: [], log: "You kept the windfall." },
      },
      {
        label: "Share it with the needy",
        outcome: { goldDelta: 50, healthDelta: 0, skillDeltas: [], addTraits: ["Generous"], log: "You shared your fortune." },
      },
      {
        label: "Invest it",
        outcome: { goldDelta: -20, healthDelta: 0, skillDeltas: [["trading", 2]], addTraits: [], log: "You invested the windfall." },
      },
    ],
  },
  {
    id: "retirement",
    title: "Retirement",
    text: "The time has come to lay down your work.",
    minAge: 60,
    maxAge: 75,
    repeatable: false,
    choices: [
      {
        label: "Rest at last",
        outcome: { goldDelta: 0, healthDelta: 6, skillDeltas: [], addTraits: [], setProfession: "Retired", log: "You rested at last." },
      },
      {
        label: "Mentor the young",
        outcome: { goldDelta: 0, healthDelta: 0, skillDeltas: [["knowledge", 1]], addTraits: ["Wise"], setProfession: "Retired", log: "You mentored the young." },
      },
      {
        label: "Tend a garden",
        outcome: { goldDelta: -5, healthDelta: 4, skillDeltas: [["farming", 1]], addTraits: [], setProfession: "Retired", log: "You tended a garden." },
      },
    ],
  },
  {
    id: "aging_ailment",
    title: "An Ailment",
    text: "Age brings aches and a stubborn illness.",
    minAge: 60,
    maxAge: 119,
    repeatable: true,
    choices: [
      {
        label: "Rest and recover",
        outcome: { goldDelta: 0, healthDelta: 8, skillDeltas: [], addTraits: [], log: "You rested through the illness." },
      },
      {
        label: "Stubbornly push on",
        outcome: { goldDelta: 0, healthDelta: -8, skillDeltas: [], addTraits: ["Tough"], log: "You pushed through the illness." },
      },
      {
        label: "Pay a healer",
        outcome: { goldDelta: -30, healthDelta: 12, skillDeltas: [], addTraits: [], log: "The healer eased your ailment." },
      },
    ],
  },
];

interface StoredPreviewSave {
  meta: SaveSlotSummary;
  state: GameState;
}

const PREVIEW_KEY = "living_legends_preview_saves_v1";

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
}

const previewStore = {
  listSaves(): SaveSlotSummary[] {
    const map = loadPreviewMap();
    return Object.values(map)
      .map((x) => x.meta)
      .sort((a, b) => b.last_played_at.localeCompare(a.last_played_at));
  },
  createLife(name: string, species: string, seed?: number): SessionSnapshot {
    const map = loadPreviewMap();
    const id = crypto.randomUUID();
    const now = new Date().toISOString().replace("T", " ").slice(0, 19);
    const chosenSeed = seed ?? Math.floor(Date.now() % 1_000_000_000);
    const state: GameState = {
      character: {
        id: crypto.randomUUID(),
        name,
        species,
        age_years: 0,
        health: 100,
        gold: 0,
        is_alive: true,
        profession: null,
        attributes: {},
        skills: {},
        traits: [],
        inventory: [],
        spouse: null,
        children: [],
      },
      world: { name: "Living Legends", seed: chosenSeed, generation_version: 1 },
      calendar: { year: 0, month: 1, day: 1 },
      rng: { state: chosenSeed, steps: 0 },
      event_log: [],
      pending_event_id: null,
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
    s.calendar.year += 1;
    s.character.age_years += 1;
    const age = s.character.age_years;
    const drift = age < 20 ? 0 : age < 50 ? -1 : age < 70 ? -2 : -3;
    const jitter = Math.floor(nextPreviewRng(s) * 5) - 2;
    s.character.health = Math.max(0, Math.min(100, s.character.health + drift + jitter));

    const pushLog = (eventType: string, title: string, description: string) => {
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
    };

    if (s.character.health <= 0 || age >= 120 || (age >= 60 && nextPreviewRng(s) < (age - 59) / 61)) {
      s.character.is_alive = false;
      s.character.health = 0;
      s.pending_event_id = null;
      pushLog("death", "Death", `Died of ${age >= 60 ? "old age" : "illness"} at age ${age}.`);
    } else {
      const eligible = PREVIEW_EVENTS.filter((e) => {
        if (age < e.minAge || age > e.maxAge) return false;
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
      gold_delta: 0,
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
    const prevProf = s.character.profession;
    const newTraits: string[] = [];

    s.pending_event_id = null;
    s.character.gold = Math.max(0, s.character.gold + ch.outcome.goldDelta);
    s.character.health = Math.max(0, Math.min(100, s.character.health + ch.outcome.healthDelta));
    for (const [skill, delta] of ch.outcome.skillDeltas) {
      s.character.skills[skill] = (s.character.skills[skill] ?? 0) + delta;
    }
    for (const trait of ch.outcome.addTraits) {
      if (!s.character.traits.includes(trait)) {
        s.character.traits.push(trait);
        s.character.traits.sort();
        newTraits.push(trait);
      }
    }
    if (ch.outcome.setProfession) {
      s.character.profession = ch.outcome.setProfession;
    }

    const seq = s.event_log.length > 0 ? s.event_log[s.event_log.length - 1].sequence + 1 : 1;
    s.event_log.push({
      sequence: seq,
      event_type: ev.id,
      title: ev.title,
      description: ch.outcome.log,
      year: s.calendar.year,
      month: s.calendar.month,
      day: s.calendar.day,
    });
    if (s.character.health <= 0) {
      s.character.is_alive = false;
      s.character.health = 0;
      s.event_log.push({
        sequence: seq + 1,
        event_type: "death",
        title: "Death",
        description: `Died of fatal injuries at age ${s.character.age_years}.`,
        year: s.calendar.year,
        month: s.calendar.month,
        day: s.calendar.day,
      });
    }

    syncMeta(entry);
    savePreviewMap(map);
    const delta: TurnDelta = {
      aged_from: s.character.age_years,
      aged_to: s.character.age_years,
      health_delta: s.character.health - prevHp,
      gold_delta: s.character.gold - prevGold,
      new_traits: newTraits,
      removed_traits: [],
      skill_deltas: ch.outcome.skillDeltas.map(([skill, d]) => ({ skill, delta: d })),
      new_profession: s.character.profession !== prevProf ? s.character.profession : null,
    };
    return { snapshot: makeSnapshot(entry), delta };
  },
  shopCatalog(saveId: string): ShopItem[] {
    const map = loadPreviewMap();
    const entry = map[saveId];
    if (!entry) throw new Error(`Save not found: ${saveId}`);
    const c = entry.state.character;
    return PREVIEW_SHOP.map((item) => ({
      id: item.id,
      price: item.price,
      min_age: item.minAge,
      repeatable: item.repeatable,
      owned: (c.inventory.find((row) => row.item_id === item.id)?.quantity ?? 0) > 0,
      affordable: c.gold >= item.price,
    }));
  },
  buyItem(saveId: string, itemId: string): TurnResult {
    const map = loadPreviewMap();
    const entry = map[saveId];
    if (!entry) throw new Error(`Save not found: ${saveId}`);
    const s = entry.state;
    const item = PREVIEW_SHOP.find((row) => row.id === itemId);
    if (!item) throw new Error("Unknown item");
    const owned = s.character.inventory.find((row) => row.item_id === item.id);
    if (s.character.age_years < item.minAge) throw new Error("too_young");
    if (!item.repeatable && owned) throw new Error("already_owned");
    if (s.character.gold < item.price) throw new Error("not_enough_gold");

    const prevHp = s.character.health;
    const prevGold = s.character.gold;
    s.character.gold -= item.price;
    if (owned) {
      owned.quantity += 1;
    } else {
      s.character.inventory.push({ item_id: item.id, name: item.name, quantity: 1 });
    }

    const seq = s.event_log.length > 0 ? s.event_log[s.event_log.length - 1].sequence + 1 : 1;
    s.event_log.push({
      sequence: seq,
      event_type: "purchase",
      title: item.name,
      description: `Bought a ${item.name} for ${item.price} gold.`,
      year: s.calendar.year,
      month: s.calendar.month,
      day: s.calendar.day,
    });

    syncMeta(entry);
    savePreviewMap(map);
    const delta: TurnDelta = {
      aged_from: s.character.age_years,
      aged_to: s.character.age_years,
      health_delta: s.character.health - prevHp,
      gold_delta: s.character.gold - prevGold,
      new_traits: [],
      removed_traits: [],
      skill_deltas: [],
      new_profession: null,
    };
    return { snapshot: makeSnapshot(entry), delta };
  },
  succeedLife(saveId: string): SessionSnapshot {
    const map = loadPreviewMap();
    const entry = map[saveId];
    if (!entry) throw new Error(`Save not found: ${saveId}`);
    const s = entry.state;
    const heir = s.character.children[0];
    if (!heir) throw new Error("no heir");
    s.character.children = s.character.children.slice(1);
    s.character.name = heir.name;
    s.character.age_years = heir.age_years;
    s.character.gold = Math.floor(s.character.gold / 2);
    s.character.is_alive = true;
    s.character.health = 100;
    s.pending_event_id = null;
    syncMeta(entry);
    savePreviewMap(map);
    return makeSnapshot(entry);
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
