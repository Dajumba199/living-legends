//! RED first: the dynasty API these tests describe does not exist yet.

use game_core::dynasty::{add_heir, age_heirs, marry, succeed};
use game_core::GameState;

fn adult(gold: i64) -> GameState {
    let mut state = GameState::new("Founder", "Human", 21);
    state.character.age_years = 30;
    state.character.gold = gold;
    state
}

#[test]
fn marrying_records_a_spouse() {
    let mut state = adult(0);
    marry(&mut state, "Aster");
    assert_eq!(state.character.spouse.as_deref(), Some("Aster"));
    assert!(state.character.traits.contains("Married"));
}

#[test]
fn a_child_is_added_and_ages_with_its_parent() {
    let mut state = adult(0);
    marry(&mut state, "Aster");
    add_heir(&mut state, "Rowan", 0);
    assert_eq!(state.character.children.len(), 1);
    assert_eq!(state.character.children[0].name, "Rowan");

    age_heirs(&mut state);
    age_heirs(&mut state);
    assert_eq!(state.character.children[0].age_years, 2);
}

#[test]
fn succession_moves_the_life_to_the_eldest_child() {
    let mut state = adult(100);
    marry(&mut state, "Aster");
    add_heir(&mut state, "Rowan", 18);
    add_heir(&mut state, "Wren", 12);
    state.character.traits.insert("Brave".to_string());
    state.character.skills.insert("combat".to_string(), 6);

    let heir = succeed(&mut state).expect("heir available");
    assert_eq!(state.character.name, "Rowan");
    assert_eq!(state.character.age_years, 18);
    assert!(state.character.is_alive);
    assert_eq!(state.character.gold, 50, "half the estate passes on");
    assert_eq!(heir.name, "Rowan");

    // The eldest leaves the list; the younger child stays as the next heir.
    assert_eq!(state.character.children.len(), 1);
    assert_eq!(state.character.children[0].name, "Wren");

    // A child inherits a share of the parent's traits and a head start in skills.
    assert!(state.character.traits.contains("Brave"));
    assert_eq!(state.character.skills.get("combat"), Some(&2));
    assert!(state
        .event_log
        .iter()
        .any(|ev| ev.event_type == "succession"));
}

#[test]
fn a_life_without_children_cannot_be_continued() {
    let mut state = adult(10);
    marry(&mut state, "Aster");
    assert!(succeed(&mut state).is_none());
    assert_eq!(state.character.name, "Founder");
}

#[test]
fn the_marriage_choice_gives_the_character_a_named_spouse() {
    let mut state = GameState::new("Aster", "Human", 4);
    state.character.age_years = 22;
    let romance = game_core::event_by_id("romance").expect("romance event");
    game_core::apply_choice(&mut state, &romance, 0); // "Marry them"
    assert!(state.character.traits.contains("Married"));
    assert!(
        state.character.spouse.is_some(),
        "a married character must have a spouse name"
    );
}

#[test]
fn the_first_child_event_adds_an_heir() {
    let mut state = GameState::new("Aster", "Human", 4);
    state.character.age_years = 25;
    game_core::dynasty::marry(&mut state, "Bram");
    let birth = game_core::event_by_id("first_child").expect("first_child event");
    game_core::apply_choice(&mut state, &birth, 0);
    assert_eq!(state.character.children.len(), 1);
    assert!(state.character.children[0].age_years == 0);
}
