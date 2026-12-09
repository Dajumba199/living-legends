export interface Appearance {
  skin_tone: number;
  hair_style: number;
  hair_color: number;
  eye_style: number;
  eye_color: number;
  facial_hair: number;
  accessory: number;
}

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
  fame: number;
  appearance: Appearance;
}

export interface InventoryItem {
  item_id: string;
  name: string;
  quantity: number;
}

export interface Character {
  id: string;
  name: string;
  species: string;
  age_years: number;
  health: number;
  gold: number;
  mood: number;
  fame: number;
  is_alive: boolean;
  profession: string | null;
  attributes: Record<string, number>;
  skills: Record<string, number>;
  traits: string[];
  inventory: InventoryItem[];
  appearance: Appearance;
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
  actions_remaining: number;
}

export interface ChoiceView {
  index: number;
  label: string;
  gold_delta: number;
  health_delta: number;
  affordable: boolean;
  check_stat: string | null;
  success_chance: number | null;
}

export interface EventView {
  id: string;
  title: string;
  text: string;
  choices: ChoiceView[];
}

export interface ActivityView {
  id: string;
  label: string;
  description: string;
  gold_cost: number;
  available: boolean;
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
  mood_delta: number;
  fame_delta: number;
  annual_wage: number;
  check_succeeded: boolean | null;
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
  available_activities: ActivityView[];
}

export interface TurnResult {
  snapshot: SessionSnapshot;
  delta: TurnDelta | null;
}
