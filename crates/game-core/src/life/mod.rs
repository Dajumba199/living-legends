//! Gameplay rules: data-driven event table, skill checks, annual activities,
//! profession wages, and the year tick.
//!
//! Pure functions over `&mut GameState` — no I/O, no async, no printing, and no
//! randomness except through `state.rng`. Same seed + same choices = same life,
//! byte for byte.

mod events;

use serde::Serialize;

use crate::character::InventoryItem;
use crate::state::{GameState, LifeEvent};

use events::EVENTS;

/// A deterministic outcome applied when a choice is taken (or failed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Outcome {
    pub gold_delta: i64,
    pub health_delta: i64,
    pub mood_delta: i64,
    pub fame_delta: i64,
    pub skill_deltas: &'static [(&'static str, i64)],
    pub attr_deltas: &'static [(&'static str, i64)],
    pub add_traits: &'static [&'static str],
    pub remove_traits: &'static [&'static str],
    pub set_profession: Option<&'static str>,
    pub add_item: Option<(&'static str, &'static str, i64)>,
    /// Optional line appended to the event log when this outcome is applied.
    pub log: Option<&'static str>,
}

impl Outcome {
    pub(super) const fn with_profession(mut self, profession: &'static str) -> Self {
        self.set_profession = Some(profession);
        self
    }

    pub(super) const fn with_mood(mut self, mood_delta: i64) -> Self {
        self.mood_delta = mood_delta;
        self
    }

    pub(super) const fn with_fame(mut self, fame_delta: i64) -> Self {
        self.fame_delta = fame_delta;
        self
    }

    pub(super) const fn with_attrs(mut self, attr_deltas: &'static [(&'static str, i64)]) -> Self {
        self.attr_deltas = attr_deltas;
        self
    }

    pub(super) const fn with_item(
        mut self,
        item_id: &'static str,
        name: &'static str,
        quantity: i64,
    ) -> Self {
        self.add_item = Some((item_id, name, quantity));
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SkillCheck {
    pub stat: &'static str,
    pub difficulty: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub label: &'static str,
    pub outcome: Outcome,
    pub check: Option<SkillCheck>,
    pub fail_outcome: Option<Outcome>,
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
    /// Optional species requirement (case-insensitive).
    pub require_species: Option<&'static str>,
    /// Minimum fame required for the event to fire.
    pub min_fame: i64,
    /// Whether this event may fire more than once in a character's life.
    pub repeatable: bool,
    pub choices: &'static [Choice],
}

/// An event waiting for the player's choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PendingEvent {
    pub event: &'static GameEvent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ChoiceResolution {
    /// `None` for deterministic choices; `Some(true/false)` when a `SkillCheck` rolled.
    pub succeeded: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActivityView {
    pub id: String,
    pub label: String,
    pub description: String,
    pub gold_cost: i64,
    pub available: bool,
}

pub(super) const fn o(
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
        mood_delta: 0,
        fame_delta: 0,
        skill_deltas,
        attr_deltas: &[],
        add_traits,
        remove_traits,
        set_profession: None,
        add_item: None,
        log,
    }
}

pub(super) const fn choice(label: &'static str, outcome: Outcome) -> Choice {
    Choice {
        label,
        outcome,
        check: None,
        fail_outcome: None,
    }
}

pub(super) const fn check_choice(
    label: &'static str,
    check: SkillCheck,
    success: Outcome,
    fail: Outcome,
) -> Choice {
    Choice {
        label,
        outcome: success,
        check: Some(check),
        fail_outcome: Some(fail),
    }
}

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

/// Computes the success chance percentage (`10..=95`) for a `SkillCheck` based
/// on the character's skills, attributes, traits, mood, and gear.
pub fn check_success_chance(state: &GameState, check: SkillCheck) -> u8 {
    let c = &state.character;
    let skill = c.skills.get(check.stat).copied().unwrap_or(0);
    let direct_attr = c.attributes.get(check.stat).copied().unwrap_or(0);

    let linked_attr = match check.stat {
        "combat" | "labor" => c.attributes.get("strength").copied().unwrap_or(0) / 2,
        "knowledge" | "arcana" | "craft" => c.attributes.get("intellect").copied().unwrap_or(0) / 2,
        "charm" | "trading" => c.attributes.get("charisma").copied().unwrap_or(0) / 2,
        "survival" | "stealth" | "mobility" | "farming" => {
            c.attributes.get("endurance").copied().unwrap_or(0) / 2
        }
        _ => 0,
    };

    let mut bonus = 0i64;
    if c.traits.contains("Lucky") {
        bonus += 2;
    }
    if c.mood >= 80 {
        bonus += 1;
    } else if c.mood <= 25 {
        bonus -= 1;
    }

    if has_item(state, "steel_blade") && (check.stat == "combat" || check.stat == "strength") {
        bonus += 2;
    }
    if has_item(state, "scholars_tome")
        && (check.stat == "intellect" || check.stat == "knowledge" || check.stat == "arcana")
    {
        bonus += 2;
    }
    if has_item(state, "merchant_ledger") && (check.stat == "trading" || check.stat == "charisma") {
        bonus += 2;
    }

    let score = skill + direct_attr + linked_attr + bonus;
    let raw = 55 + (score - check.difficulty) * 6;
    raw.clamp(10, 95) as u8
}

fn has_item(state: &GameState, item_id: &str) -> bool {
    state
        .character
        .inventory
        .iter()
        .any(|it| it.item_id == item_id && it.quantity > 0)
}

/// Annual income earned from the character's current profession and skills.
pub fn profession_annual_wage(state: &GameState) -> i64 {
    let c = &state.character;
    if !c.is_alive || c.age_years < 13 {
        return 0;
    }
    let skill = |k: &str| c.skills.get(k).copied().unwrap_or(0).max(0);
    match c.profession.as_deref() {
        Some("Apprentice") => 12 + skill("craft"),
        Some("Laborer") => 20 + skill("labor") * 2,
        Some("Merchant") => 28 + skill("trading") * 4,
        Some("Soldier") => 24 + skill("combat") * 3,
        Some("Scholar") => 26 + skill("knowledge") * 4,
        Some("Knight") => 42 + skill("combat") * 4,
        Some("Guildmaster") => 65 + skill("trading") * 5,
        Some("Archmage") => 70 + skill("arcana") * 5,
        Some("Retired") => 10,
        Some(_) => 15,
        None => 0,
    }
}

/// Advances the calendar one year (360 days), ages the character, pays any
/// profession wage, applies natural health/mood drift and death checks via
/// `state.rng`, resets annual actions, and returns at most one eligible event.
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
    state.actions_remaining = 2;

    let wage = profession_annual_wage(state);
    if wage > 0 {
        state.character.gold = state.character.gold.saturating_add(wage);
    }

    let age = state.character.age_years;

    // Mood drifts gently toward baseline 65.
    if state.character.mood > 65 {
        state.character.mood = (state.character.mood - 2).max(65);
    } else if state.character.mood < 65 {
        state.character.mood = (state.character.mood + 2).min(65);
    }

    // Natural health drift: slow decline, faster in old age; low mood hurts vitality.
    let mood_penalty = if state.character.mood < 25 { -1 } else { 0 };
    let drift = if age < 20 {
        0
    } else if age < 50 {
        -1
    } else if age < 75 {
        -2
    } else {
        -3
    };
    let jitter = state.rng.range_i64(-2, 2);
    state.character.health = state
        .character
        .health
        .saturating_add(drift + mood_penalty + jitter)
        .clamp(0, 100);

    if state.character.health <= 0 {
        die(state, "illness");
        return None;
    }

    let max_life = state.character.max_lifespan();
    if age >= max_life {
        die(state, "old age");
        return None;
    }

    // Age-based mortality starts rising after 55% of species lifespan.
    let senior_age = (max_life * 55) / 100;
    if age >= senior_age {
        let span = (max_life - senior_age).max(1) as f64;
        let p = ((age - senior_age + 1) as f64 / span).min(1.0);
        if state.rng.chance(p) {
            die(state, "old age");
            return None;
        }
    }

    let pending = pick_event(state);
    state.pending_event_id = pending.map(|ev| ev.event.id.to_string());
    pending
}

/// Applies the chosen outcome (backward-compatible wrapper).
pub fn apply_choice(state: &mut GameState, event: &PendingEvent, choice: usize) {
    let _ = apply_choice_detailed(state, event, choice);
}

/// Applies the chosen outcome (rolling any `SkillCheck`), appends a `LifeEvent`,
/// and returns whether a skill check succeeded.
pub fn apply_choice_detailed(
    state: &mut GameState,
    event: &PendingEvent,
    choice: usize,
) -> ChoiceResolution {
    if !state.character.is_alive {
        state.pending_event_id = None;
        return ChoiceResolution { succeeded: None };
    }
    state.pending_event_id = None;
    let ch = &event.event.choices[choice];

    let (outcome, succeeded) = match ch.check {
        Some(check) => {
            let pct = check_success_chance(state, check);
            let ok = state.rng.chance(pct as f64 / 100.0);
            if ok {
                (&ch.outcome, Some(true))
            } else {
                (ch.fail_outcome.as_ref().unwrap_or(&ch.outcome), Some(false))
            }
        }
        None => (&ch.outcome, None),
    };

    apply_outcome(state, outcome);
    let description = outcome.log.unwrap_or(ch.label);
    push_event(state, event.event.id, event.event.title, description);
    if state.character.health <= 0 {
        die(state, "fatal injuries");
    }
    ChoiceResolution { succeeded }
}

fn apply_outcome(state: &mut GameState, o: &Outcome) {
    let c = &mut state.character;
    c.gold = c.gold.saturating_add(o.gold_delta).max(0);
    c.health = c.health.saturating_add(o.health_delta).clamp(0, 100);
    c.mood = c.mood.saturating_add(o.mood_delta).clamp(0, 100);
    c.fame = c.fame.saturating_add(o.fame_delta).max(0);
    for &(skill, delta) in o.skill_deltas {
        let entry = c.skills.entry(skill.to_string()).or_insert(0);
        *entry = entry.saturating_add(delta);
    }
    for &(attr, delta) in o.attr_deltas {
        let entry = c.attributes.entry(attr.to_string()).or_insert(5);
        *entry = entry.saturating_add(delta).max(1);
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
    if let Some((item_id, name, qty)) = o.add_item {
        give_item(c, item_id, name, qty);
    }
}

fn give_item(c: &mut crate::character::Character, item_id: &str, name: &str, qty: i64) {
    if let Some(existing) = c.inventory.iter_mut().find(|i| i.item_id == item_id) {
        existing.quantity = existing.quantity.saturating_add(qty);
    } else {
        c.inventory.push(InventoryItem {
            item_id: item_id.to_string(),
            name: name.to_string(),
            quantity: qty,
        });
    }
}

/// Lists annual activities available to the character this year.
pub fn list_activities(state: &GameState) -> Vec<ActivityView> {
    let can_act =
        state.character.is_alive && state.pending_event_id.is_none() && state.actions_remaining > 0;
    let gold = state.character.gold;
    let has_blade = has_item(state, "steel_blade");
    let has_tome = has_item(state, "scholars_tome");
    let has_ledger = has_item(state, "merchant_ledger");

    vec![
        ActivityView {
            id: "train_arms".into(),
            label: "Train Arms".into(),
            description: "+1 Combat, +1 Strength (-5 HP)".into(),
            gold_cost: 0,
            available: can_act && state.character.health > 10,
        },
        ActivityView {
            id: "study_tomes".into(),
            label: "Study Tomes".into(),
            description: "+1 Knowledge, +1 Intellect".into(),
            gold_cost: 0,
            available: can_act,
        },
        ActivityView {
            id: "work_shift".into(),
            label: "Odd Jobs".into(),
            description: "+18 Gold, +1 Labor (-3 Mood)".into(),
            gold_cost: 0,
            available: can_act,
        },
        ActivityView {
            id: "rest_recover".into(),
            label: "Rest & Feast".into(),
            description: "+12 HP, +10 Mood (-10 Gold)".into(),
            gold_cost: 10,
            available: can_act && gold >= 10,
        },
        ActivityView {
            id: "socialize_tavern".into(),
            label: "Visit Tavern".into(),
            description: "+1 Charm, +8 Mood, +2 Fame (-10 Gold)".into(),
            gold_cost: 10,
            available: can_act && gold >= 10,
        },
        ActivityView {
            id: "buy_draught".into(),
            label: "Buy Healing Draught".into(),
            description: "Adds consumable (+25 HP when used)".into(),
            gold_cost: 30,
            available: can_act && gold >= 30,
        },
        ActivityView {
            id: "buy_blade".into(),
            label: "Buy Steel Blade".into(),
            description: "+2 to Combat checks (passive)".into(),
            gold_cost: 60,
            available: can_act && gold >= 60 && !has_blade,
        },
        ActivityView {
            id: "buy_tome".into(),
            label: "Buy Scholar's Tome".into(),
            description: "+2 to Intellect & Arcana checks".into(),
            gold_cost: 60,
            available: can_act && gold >= 60 && !has_tome,
        },
        ActivityView {
            id: "buy_ledger".into(),
            label: "Buy Merchant Ledger".into(),
            description: "+2 to Trading & Charisma checks".into(),
            gold_cost: 60,
            available: can_act && gold >= 60 && !has_ledger,
        },
    ]
}

/// Performs one of the character's annual activities, consuming 1 action point.
pub fn perform_activity(state: &mut GameState, activity_id: &str) -> Result<String, String> {
    if !state.character.is_alive {
        return Err("Character is no longer alive.".into());
    }
    if state.pending_event_id.is_some() {
        return Err("Resolve the current Crossroads event first.".into());
    }
    if state.actions_remaining == 0 {
        return Err("No actions remaining this year.".into());
    }

    let summary = match activity_id {
        "train_arms" => {
            if state.character.health <= 10 {
                return Err("Too wounded to train right now.".into());
            }
            apply_outcome(
                state,
                &o(0, -5, &[("combat", 1)], &[], &[], None).with_attrs(&[("strength", 1)]),
            );
            "You drilled with sword and shield."
        }
        "study_tomes" => {
            apply_outcome(
                state,
                &o(0, 0, &[("knowledge", 1)], &[], &[], None).with_attrs(&[("intellect", 1)]),
            );
            "You studied history and natural philosophy."
        }
        "work_shift" => {
            apply_outcome(
                state,
                &o(18, 0, &[("labor", 1)], &[], &[], None).with_mood(-3),
            );
            "You worked odd shifts around the market."
        }
        "rest_recover" => {
            if state.character.gold < 10 {
                return Err("Need 10 Gold to rest at the inn.".into());
            }
            apply_outcome(state, &o(-10, 12, &[], &[], &[], None).with_mood(10));
            "You rested in comfort and restored your vigor."
        }
        "socialize_tavern" => {
            if state.character.gold < 10 {
                return Err("Need 10 Gold for a round at the tavern.".into());
            }
            apply_outcome(
                state,
                &o(-10, 0, &[("charm", 1)], &[], &[], None)
                    .with_mood(8)
                    .with_fame(2),
            );
            "You swapped stories at the tavern and made acquaintances."
        }
        "buy_draught" => {
            if state.character.gold < 30 {
                return Err("Need 30 Gold to buy a Healing Draught.".into());
            }
            apply_outcome(
                state,
                &o(-30, 0, &[], &[], &[], None).with_item("healing_draught", "Healing Draught", 1),
            );
            "Purchased a Healing Draught."
        }
        "buy_blade" => {
            if state.character.gold < 60 {
                return Err("Need 60 Gold to buy a Steel Blade.".into());
            }
            if has_item(state, "steel_blade") {
                return Err("You already own a Steel Blade.".into());
            }
            apply_outcome(
                state,
                &o(-60, 0, &[], &[], &[], None).with_item("steel_blade", "Steel Blade", 1),
            );
            "Purchased a Steel Blade."
        }
        "buy_tome" => {
            if state.character.gold < 60 {
                return Err("Need 60 Gold to buy a Scholar's Tome.".into());
            }
            if has_item(state, "scholars_tome") {
                return Err("You already own a Scholar's Tome.".into());
            }
            apply_outcome(
                state,
                &o(-60, 0, &[], &[], &[], None).with_item("scholars_tome", "Scholar's Tome", 1),
            );
            "Purchased a Scholar's Tome."
        }
        "buy_ledger" => {
            if state.character.gold < 60 {
                return Err("Need 60 Gold to buy a Merchant Ledger.".into());
            }
            if has_item(state, "merchant_ledger") {
                return Err("You already own a Merchant Ledger.".into());
            }
            apply_outcome(
                state,
                &o(-60, 0, &[], &[], &[], None).with_item("merchant_ledger", "Merchant Ledger", 1),
            );
            "Purchased a Merchant Ledger."
        }
        _ => return Err(format!("Unknown activity: {activity_id}")),
    };

    state.actions_remaining -= 1;
    push_event(state, "activity", "Annual Activity", summary);
    Ok(summary.to_string())
}

/// Consumes a usable inventory item (currently `healing_draught`).
pub fn use_inventory_item(state: &mut GameState, item_id: &str) -> Result<String, String> {
    if !state.character.is_alive {
        return Err("Character is no longer alive.".into());
    }
    if item_id != "healing_draught" {
        return Err("This item grants a passive bonus and cannot be consumed.".into());
    }
    let idx = state
        .character
        .inventory
        .iter()
        .position(|i| i.item_id == item_id && i.quantity > 0)
        .ok_or_else(|| "You do not have a Healing Draught.".to_string())?;

    state.character.inventory[idx].quantity -= 1;
    if state.character.inventory[idx].quantity <= 0 {
        state.character.inventory.remove(idx);
    }
    state.character.health = (state.character.health + 25).clamp(0, 100);
    state.character.mood = (state.character.mood + 5).clamp(0, 100);
    push_event(
        state,
        "item_used",
        "Healing Draught",
        "You drank a Healing Draught and recovered 25 Vitality.",
    );
    Ok("Recovered 25 Vitality.".to_string())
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
    if state.character.fame < e.min_fame {
        return false;
    }
    if let Some(req_species) = e.require_species {
        if !state
            .character
            .species
            .trim()
            .eq_ignore_ascii_case(req_species)
        {
            return false;
        }
    }
    if !e.repeatable && state.event_log.iter().any(|ev| ev.event_type == e.id) {
        return false;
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

fn die(state: &mut GameState, cause: &str) {
    state.character.is_alive = false;
    state.character.health = 0;
    state.pending_event_id = None;
    let description = format!("Died of {cause} at age {}.", state.character.age_years);
    push_event(state, "death", "Death", &description);
}

fn push_event(state: &mut GameState, event_type: &str, title: &str, description: &str) {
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
                let idx = c % ev.event.choices.len();
                apply_choice(state, &ev, idx);
            }
        }
    }

    #[test]
    fn same_seed_same_choices_same_life() {
        let mut a = GameState::new("A", "Human", 42);
        let mut b = GameState::new("A", "Human", 42);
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
        state.character.age_years = 104;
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
    fn every_event_has_two_choices_and_valid_ranges() {
        assert!(
            EVENTS.len() >= 40,
            "need at least 40 events, have {}",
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
    fn life_always_terminates_in_death() {
        for seed in [1u64, 2, 3, 5, 8, 13, 21, 34, 55, 89] {
            let mut state = GameState::new("Z", "Human", seed);
            let mut guard = 0;
            while state.character.is_alive && guard < 1000 {
                if let Some(ev) = age_one_year(&mut state) {
                    let c = (seed as usize) % ev.event.choices.len();
                    if can_choose(&state, &ev.event.choices[c]) {
                        apply_choice(&mut state, &ev, c);
                    } else {
                        let fallback = ev
                            .event
                            .choices
                            .iter()
                            .position(|ch| can_choose(&state, ch))
                            .unwrap();
                        apply_choice(&mut state, &ev, fallback);
                    }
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
    fn fatal_choice_kills_character_immediately() {
        let mut state = GameState::new("Fighter", "Human", 7);
        state.character.age_years = 20;
        state.character.health = 5;
        let war = event_by_id("war_call").expect("war_call event exists");
        state.pending_event_id = Some("war_call".to_string());

        apply_choice(&mut state, &war, 0);
        assert!(!state.character.is_alive);
        assert_eq!(state.character.health, 0);
        assert!(state.pending_event_id.is_none());
        assert_eq!(
            state.event_log.last().map(|e| e.event_type.as_str()),
            Some("death")
        );
        assert!(age_one_year(&mut state).is_none());
        assert!(!state.character.is_alive);
    }

    #[test]
    fn skill_check_chance_scales_with_stats_and_gear() {
        let mut state = GameState::new("Blade", "Dwarf", 9);
        let check = SkillCheck {
            stat: "combat",
            difficulty: 8,
        };
        let base = check_success_chance(&state, check);
        state.character.skills.insert("combat".into(), 4);
        let trained = check_success_chance(&state, check);
        assert!(trained > base);

        give_item(&mut state.character, "steel_blade", "Steel Blade", 1);
        let armed = check_success_chance(&state, check);
        assert!(armed > trained);
    }

    #[test]
    fn activities_budget_resets_each_year_and_draught_heals() {
        let mut state = GameState::new("Active", "Human", 4);
        state.character.gold = 100;
        state.character.health = 50;

        perform_activity(&mut state, "study_tomes").unwrap();
        perform_activity(&mut state, "buy_draught").unwrap();
        assert_eq!(state.actions_remaining, 0);
        assert!(perform_activity(&mut state, "study_tomes").is_err());

        use_inventory_item(&mut state, "healing_draught").unwrap();
        assert_eq!(state.character.health, 75);
        assert!(state.character.inventory.is_empty());

        let _ = age_one_year(&mut state);
        assert_eq!(state.actions_remaining, 2);
    }

    #[test]
    fn profession_pays_annual_wage_on_age() {
        let mut state = GameState::new("Merchant", "Human", 12);
        state.character.age_years = 20;
        state.character.profession = Some("Merchant".into());
        state.character.skills.insert("trading".into(), 3);
        let before = state.character.gold;
        let _ = age_one_year(&mut state);
        assert_eq!(state.character.gold, before + 28 + 12);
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
        let again = age_one_year(&mut state).expect("pending event returned");
        assert_eq!(again.event.id, ev.event.id);
        assert_eq!(state.character.age_years, age_when_triggered);
        apply_choice(&mut state, &again, 0);
        assert!(state.pending_event_id.is_none());
    }
}
