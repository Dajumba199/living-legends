export interface SaveSlotSummary {
  id: string;
  name: string;
  save_version: number;
  created_at: string;
  updated_at: string;
  last_played_at: string;
  character_name: string;
  species: string;
  age_years: number;
  health: number;
  gold: number;
  is_alive: boolean;
  profession: string | null;
  year: number;
}

export interface InventoryItem {
  item_id: string;
  name: string;
  quantity: number;
}

export interface Heir {
  name: string;
  age_years: number;
  traits: string[];
}

export interface Character {
  id: string;
  name: string;
  species: string;
  age_years: number;
  health: number;
  gold: number;
  is_alive: boolean;
  profession: string | null;
  attributes: Record<string, number>;
  skills: Record<string, number>;
  traits: string[];
  inventory: InventoryItem[];
  spouse: string | null;
  children: Heir[];
}

export interface World {
  name: string;
  seed: number;
  generation_version: number;
}

export interface GameCalendar {
  year: number;
  month: number;
  day: number;
}

export interface RngState {
  state: number;
  steps: number;
}

export interface LifeEvent {
  sequence: number;
  event_type: string;
  title: string;
  description: string;
  year: number;
  month: number;
  day: number;
}

export interface GameState {
  character: Character;
  world: World;
  calendar: GameCalendar;
  rng: RngState;
  event_log: LifeEvent[];
  pending_event_id: string | null;
}

export interface ChoiceView {
  index: number;
  label: string;
  gold_delta: number;
  health_delta: number;
  affordable: boolean;
}

export interface EventView {
  id: string;
  title: string;
  text: string;
  choices: ChoiceView[];
}

export interface SkillDelta {
  skill: string;
  delta: number;
}

export interface TurnDelta {
  aged_from: number;
  aged_to: number;
  health_delta: number;
  gold_delta: number;
  new_traits: string[];
  removed_traits: string[];
  skill_deltas: SkillDelta[];
  new_profession: string | null;
}

export interface SessionSnapshot {
  save_id: string;
  save_name: string;
  state: GameState;
  pending_event: EventView | null;
}

export interface TurnResult {
  snapshot: SessionSnapshot;
  delta: TurnDelta | null;
}

export interface ShopItem {
  id: string;
  price: number;
  min_age: number;
  repeatable: boolean;
  owned: boolean;
  affordable: boolean;
}
