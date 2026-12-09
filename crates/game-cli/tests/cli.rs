//! Integration tests that drive the CLI's loops with scripted input.

use std::io::Cursor;

use game_cli::{play_life, resume, run};
use game_core::GameState;
use game_storage::{open_database, SaveRepository};

fn play(seed: u64, input: &str) -> Vec<u8> {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("db.sqlite")).unwrap();
    let repo = SaveRepository::new(&conn);
    let mut input = Cursor::new(input.to_string().into_bytes());
    let mut output = Vec::new();
    play_life(&repo, &mut input, &mut output, seed).unwrap();
    output
}

fn last_age(s: &str) -> Option<u32> {
    s.lines().filter_map(parse_age).next_back()
}

fn first_age(s: &str) -> Option<u32> {
    s.lines().filter_map(parse_age).next()
}

fn parse_age(line: &str) -> Option<u32> {
    let marker = ", age ";
    let pos = line.find(marker)?;
    let rest = &line[pos + marker.len()..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

#[test]
fn scripted_life_reaches_death() {
    let mut input = String::from("Test Hero\nHuman\n");
    for _ in 0..400 {
        input.push_str("\n1\n");
    }
    let output = play(7, &input);
    let s = String::from_utf8(output).unwrap();
    assert!(s.contains("died"), "expected a death in output:\n{s}");
}

#[test]
fn quit_and_resume_restores_age() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("db.sqlite")).unwrap();
    let repo = SaveRepository::new(&conn);

    // Advance several years (empty line), resolving any event with choice 1,
    // then quit cleanly.
    let mut input = String::from("Hero\nElf\n");
    for _ in 0..10 {
        input.push_str("\n1\n");
    }
    input.push_str("q\n");

    let mut input = Cursor::new(input.into_bytes());
    let mut out1 = Vec::new();
    play_life(&repo, &mut input, &mut out1, 42).unwrap();
    let s1 = String::from_utf8(out1).unwrap();
    let age_at_quit = last_age(&s1).expect("age in play output");

    // Resume and quit immediately; the age must match.
    let mut input2 = Cursor::new(b"q\n".to_vec());
    let mut out2 = Vec::new();
    resume(&repo, &mut input2, &mut out2).unwrap();
    let s2 = String::from_utf8(out2).unwrap();
    let age_resumed = first_age(&s2).expect("age in resume output");

    assert_eq!(age_at_quit, age_resumed);
}

#[test]
fn quit_during_event_preserves_pending_event_on_resume() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("db.sqlite")).unwrap();
    let repo = SaveRepository::new(&conn);

    // Year 0 -> Enter -> Year 1 triggers "First Steps" (only childhood event at age 1).
    let mut input1 = Cursor::new(b"Toddler\nHuman\n\nq\n".to_vec());
    let mut out1 = Vec::new();
    play_life(&repo, &mut input1, &mut out1, 42).unwrap();
    let s1 = String::from_utf8(out1).unwrap();
    assert!(s1.contains("First Steps"), "expected First Steps:\n{s1}");

    // Resuming must re-present First Steps immediately without aging to year 2.
    let mut input2 = Cursor::new(b"1\nq\n".to_vec());
    let mut out2 = Vec::new();
    resume(&repo, &mut input2, &mut out2).unwrap();
    let s2 = String::from_utf8(out2).unwrap();
    assert!(
        s2.contains("First Steps"),
        "expected pending First Steps on resume:\n{s2}"
    );
    assert_eq!(first_age(&s2), Some(1));
}

#[test]
fn continue_with_multiple_slots_allows_selection() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("db.sqlite")).unwrap();
    let repo = SaveRepository::new(&conn);

    let mut s1 = GameState::new("First", "Human", 1);
    s1.character.age_years = 10;
    let mut s2 = GameState::new("Second", "Elf", 2);
    s2.character.age_years = 25;
    repo.create_save("First (Human)", &s1).unwrap();
    repo.create_save("Second (Elf)", &s2).unwrap();

    // Select slot 2 ("Second (Elf)" or "First (Human)" depending on order) and quit.
    let mut input = Cursor::new(b"2\nq\n".to_vec());
    let mut out = Vec::new();
    resume(&repo, &mut input, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(
        text.contains("Continue which number"),
        "expected slot picker:\n{text}"
    );
    assert!(text.contains("Continuing '"), "expected load:\n{text}");
}

#[test]
fn continue_dead_save_shows_summary_without_aging() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("db.sqlite")).unwrap();
    let repo = SaveRepository::new(&conn);

    let mut dead = GameState::new("Fallen", "Human", 9);
    dead.character.age_years = 77;
    dead.character.is_alive = false;
    dead.character.health = 0;
    repo.create_save("Fallen (Human)", &dead).unwrap();

    // Even with empty input, dead save prints summary and exits without prompting to age.
    let mut input = Cursor::new(Vec::new());
    let mut out = Vec::new();
    resume(&repo, &mut input, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("Viewing completed life"));
    assert!(text.contains("died at age 77"));
    assert!(!text.contains("Press Enter to age"));
}

#[test]
fn delete_flow_requires_confirmation() {
    let dir = tempfile::tempdir();
    let dir = dir.unwrap();
    {
        let conn = open_database(&dir.path().join("living_legends.db")).unwrap();
        let repo = SaveRepository::new(&conn);
        repo.create_save("KeepMe (Human)", &GameState::new("KeepMe", "Human", 1))
            .unwrap();
    }

    // Menu -> 3 (Delete) -> 1 -> "n" (cancel) -> 4 (Quit)
    let mut in_cancel = Cursor::new(b"3\n1\nn\n4\n".to_vec());
    let mut out_cancel = Vec::new();
    run(dir.path(), &mut in_cancel, &mut out_cancel).unwrap();
    let text_cancel = String::from_utf8(out_cancel).unwrap();
    assert!(text_cancel.contains("Cancelled."));
    assert!(text_cancel.contains("Continue (1 save(s))"));

    // Menu -> 3 (Delete) -> 1 -> "y" (confirm) -> 4 (Quit)
    let mut in_confirm = Cursor::new(b"3\n1\ny\n4\n".to_vec());
    let mut out_confirm = Vec::new();
    run(dir.path(), &mut in_confirm, &mut out_confirm).unwrap();
    let text_confirm = String::from_utf8(out_confirm).unwrap();
    assert!(text_confirm.contains("Deleted."));
    assert!(text_confirm.contains("Continue (0 save(s))"));
}

#[test]
fn eof_during_new_life_returns_ok_without_creating_save() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("db.sqlite")).unwrap();
    let repo = SaveRepository::new(&conn);

    let mut input = Cursor::new(b"OnlyName\n".to_vec());
    let mut out = Vec::new();
    play_life(&repo, &mut input, &mut out, 1).unwrap();
    assert!(repo.list_saves().unwrap().is_empty());
}

#[test]
fn quit_word_exits_life_loop_instead_of_aging() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_database(&dir.path().join("db.sqlite")).unwrap();
    let repo = SaveRepository::new(&conn);

    let mut input = Cursor::new(b"Quitter\nHuman\nquit\n".to_vec());
    let mut out = Vec::new();
    play_life(&repo, &mut input, &mut out, 1).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert_eq!(last_age(&text), Some(0));
    assert!(text.contains("Saved."));
}
