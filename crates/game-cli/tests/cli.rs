//! Integration tests that drive the CLI's loops with scripted input.

use std::io::Cursor;

use game_cli::{play_life, resume};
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
        input.push_str("1\n");
    }
    let output = play(7, &input);
    let s = String::from_utf8(output).unwrap();
    assert!(s.contains("died"), "expected a death in output:\n{s}");
}

#[test]
fn quit_and_resume_restores_age() {
    let dir = tempfile::tempdir().unwrap();
    let conn = Box::leak(Box::new(
        open_database(&dir.path().join("db.sqlite")).unwrap(),
    ));
    let repo = SaveRepository::new(conn);

    // Play some years, then quit. "1" doubles as both "advance" and "choice".
    let mut input = String::from("Hero\nElf\n");
    for _ in 0..30 {
        input.push_str("1\n");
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
