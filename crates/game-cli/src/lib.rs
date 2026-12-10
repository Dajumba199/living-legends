//! Terminal UI for Living Legends. All game logic lives in `game-core`; this
//! crate only reads input, writes text, and persists through `game-storage`.
//!
//! The menu and turn loops are split into functions that take `impl BufRead`
//! and `impl Write` so integration tests can drive them with scripted input.

use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use game_core::{age_one_year, apply_choice, can_choose, event_by_id, GameState, PendingEvent};
use game_storage::{open_database, SaveRepository};

/// OS-specific data directory for the save database. No dependency: uses
/// standard environment variables, falling back to `./saves`.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("LIVING_LEGENDS_DATA") {
        return PathBuf::from(dir);
    }
    #[cfg(windows)]
    if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(dir).join("LivingLegends");
    }
    #[cfg(not(windows))]
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(dir).join("living-legends");
    }
    #[cfg(not(windows))]
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("living-legends");
    }
    PathBuf::from("saves")
}

/// A seed for a new life, taken from the system time. The seed is an *input*
/// (like the name), not game logic, so system time is allowed here.
pub fn seed_from_time() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

/// Full interactive menu loop. `data_dir` is where `living_legends.db` lives.
pub fn run(data_dir: &Path, input: &mut impl BufRead, output: &mut impl Write) -> io::Result<()> {
    std::fs::create_dir_all(data_dir).map_err(io_error)?;
    let conn = open_database(&data_dir.join("living_legends.db")).map_err(io_error)?;
    let repo = SaveRepository::new(&conn);

    loop {
        match menu(&repo, input, output)? {
            MenuAction::NewLife => play_life(&repo, input, output, seed_from_time())?,
            MenuAction::Continue => resume(&repo, input, output)?,
            MenuAction::Delete => delete_flow(&repo, input, output)?,
            MenuAction::Quit => break,
        }
    }
    Ok(())
}

/// Plays one full life from a fixed seed (the menu passes `seed_from_time()`).
/// Exposed so tests can inject a deterministic seed.
pub fn play_life(
    repo: &SaveRepository,
    input: &mut impl BufRead,
    output: &mut impl Write,
    seed: u64,
) -> io::Result<()> {
    let Some(name) = read_required(input, output, "Name: ")? else {
        return Ok(());
    };
    let Some(species) = read_required(input, output, "Species: ")? else {
        return Ok(());
    };
    let mut state = GameState::new(&name, &species, seed);
    writeln!(output, "Seed: {seed}")?;
    let meta = repo
        .create_save(&format!("{name} ({species})"), &state)
        .map_err(io_error)?;
    writeln!(output, "Your life begins.")?;
    life_loop(repo, meta.id, &mut state, input, output)
}

/// Resumes a saved game (prompts when multiple saves exist). Exposed so tests
/// can drive it directly.
pub fn resume(
    repo: &SaveRepository,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> io::Result<()> {
    let saves = repo.list_saves().map_err(io_error)?;
    if saves.is_empty() {
        writeln!(output, "No saves yet.")?;
        return Ok(());
    }
    let meta = if saves.len() == 1 {
        saves.into_iter().next().unwrap()
    } else {
        for (i, m) in saves.iter().enumerate() {
            writeln!(
                output,
                "  {}. {} (last played {})",
                i + 1,
                m.name,
                m.last_played_at
            )?;
        }
        loop {
            write!(output, "Continue which number (q to cancel): ")?;
            output.flush()?;
            let Some(line) = read_line(input)? else {
                return Ok(());
            };
            if is_quit(&line) {
                return Ok(());
            }
            match line.parse::<usize>() {
                Ok(n) if n >= 1 && n <= saves.len() => {
                    break saves.into_iter().nth(n - 1).unwrap();
                }
                _ => writeln!(output, "Invalid choice.")?,
            }
        }
    };

    let mut state = repo.load_save(&meta.id).map_err(io_error)?;
    if !state.character.is_alive {
        writeln!(output, "Viewing completed life '{}'...", meta.name)?;
        print_summary(&state, output)?;
        return Ok(());
    }
    writeln!(output, "Continuing '{}'...", meta.name)?;
    life_loop(repo, meta.id, &mut state, input, output)
}

enum MenuAction {
    NewLife,
    Continue,
    Delete,
    Quit,
}

fn menu(
    repo: &SaveRepository,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> io::Result<MenuAction> {
    loop {
        let saves = repo.list_saves().map_err(io_error)?;
        writeln!(output, "\n=== LIVING LEGENDS ===")?;
        writeln!(output, "1. New life")?;
        writeln!(output, "2. Continue ({} save(s))", saves.len())?;
        writeln!(output, "3. Delete a save")?;
        writeln!(output, "4. Quit")?;
        write!(output, "> ")?;
        output.flush()?;
        let Some(line) = read_line(input)? else {
            return Ok(MenuAction::Quit);
        };
        match line.as_str() {
            "1" => return Ok(MenuAction::NewLife),
            "2" => return Ok(MenuAction::Continue),
            "3" => return Ok(MenuAction::Delete),
            "4" | "q" | "quit" => return Ok(MenuAction::Quit),
            _ => writeln!(output, "Invalid choice.")?,
        }
    }
}

fn delete_flow(
    repo: &SaveRepository,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> io::Result<()> {
    let saves = repo.list_saves().map_err(io_error)?;
    if saves.is_empty() {
        writeln!(output, "No saves to delete.")?;
        return Ok(());
    }
    for (i, m) in saves.iter().enumerate() {
        writeln!(
            output,
            "  {}. {} (last played {})",
            i + 1,
            m.name,
            m.last_played_at
        )?;
    }
    write!(output, "Delete which number (q to cancel): ")?;
    output.flush()?;
    let Some(line) = read_line(input)? else {
        return Ok(());
    };
    if is_quit(&line) {
        return Ok(());
    }
    match line.parse::<usize>() {
        Ok(n) if n >= 1 && n <= saves.len() => {
            let target = &saves[n - 1];
            write!(output, "Permanently delete '{}'? (y/N): ", target.name)?;
            output.flush()?;
            let Some(confirm) = read_line(input)? else {
                writeln!(output, "Cancelled.")?;
                return Ok(());
            };
            if confirm.eq_ignore_ascii_case("y") || confirm.eq_ignore_ascii_case("yes") {
                repo.delete_save(&target.id).map_err(io_error)?;
                writeln!(output, "Deleted.")?;
            } else {
                writeln!(output, "Cancelled.")?;
            }
        }
        _ => writeln!(output, "Invalid choice.")?,
    }
    Ok(())
}

fn life_loop(
    repo: &SaveRepository,
    save_id: uuid::Uuid,
    state: &mut GameState,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> io::Result<()> {
    loop {
        if !state.character.is_alive {
            print_summary(state, output)?;
            return Ok(());
        }

        writeln!(output, "{}", status(state))?;

        let event = match state.pending_event_id.as_deref().and_then(event_by_id) {
            Some(ev) => Some(ev),
            None => {
                state.pending_event_id = None;
                match prompt_advance_year_step(repo, save_id, state, input, output)? {
                    YearStep::Quit => return Ok(()),
                    YearStep::Aged(ev) => {
                        if !state.character.is_alive {
                            return Ok(());
                        }
                        ev
                    }
                }
            }
        };

        if let Some(event) = event {
            let Some(choice) = prompt_event_choice(repo, save_id, state, &event, input, output)?
            else {
                return Ok(());
            };
            apply_choice(state, &event, choice);
            if !state.character.is_alive {
                save(repo, save_id, state, output)?;
                print_summary(state, output)?;
                return Ok(());
            }
        }

        // Autosave after every completed turn.
        repo.save_state(&save_id, state).map_err(io_error)?;
    }
}

enum YearStep {
    Quit,
    Aged(Option<PendingEvent>),
}

fn prompt_advance_year_step(
    repo: &SaveRepository,
    save_id: uuid::Uuid,
    state: &mut GameState,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> io::Result<YearStep> {
    loop {
        write!(output, "Press Enter to age one year (q to save & quit): ")?;
        output.flush()?;
        let Some(line) = read_line(input)? else {
            save(repo, save_id, state, output)?;
            return Ok(YearStep::Quit);
        };
        if is_quit(&line) {
            save(repo, save_id, state, output)?;
            return Ok(YearStep::Quit);
        }
        if line.is_empty() {
            let ev = age_one_year(state);
            if !state.character.is_alive {
                save(repo, save_id, state, output)?;
                print_summary(state, output)?;
            }
            return Ok(YearStep::Aged(ev));
        }
        writeln!(
            output,
            "Invalid input. Press Enter to age one year, or 'q' to save & quit."
        )?;
    }
}

fn prompt_event_choice(
    repo: &SaveRepository,
    save_id: uuid::Uuid,
    state: &GameState,
    event: &PendingEvent,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> io::Result<Option<usize>> {
    writeln!(output, "\n{}", event.event.title)?;
    writeln!(output, "{}", event.event.text)?;
    for (i, ch) in event.event.choices.iter().enumerate() {
        let check = ch
            .check
            .map(|c| {
                let adv = if c.advantage { ", advantage" } else { "" };
                format!(" [{} check, DC {}{}]", c.ability.key().to_uppercase(), c.dc, adv)
            })
            .unwrap_or_default();
        if can_choose(state, ch) {
            writeln!(output, "  {}. {}{}", i + 1, ch.label, check)?;
        } else {
            writeln!(
                output,
                "  {}. {} [need {} gold]{}",
                i + 1,
                ch.label,
                ch.outcome.gold_delta.unsigned_abs(),
                check
            )?;
        }
    }
    loop {
        write!(
            output,
            "Choice (1..{}, q to save & quit): ",
            event.event.choices.len()
        )?;
        output.flush()?;
        let Some(line) = read_line(input)? else {
            save(repo, save_id, state, output)?;
            return Ok(None);
        };
        if is_quit(&line) {
            save(repo, save_id, state, output)?;
            return Ok(None);
        }
        match line.parse::<usize>() {
            Ok(n) if n >= 1 && n <= event.event.choices.len() => {
                if can_choose(state, &event.event.choices[n - 1]) {
                    return Ok(Some(n - 1));
                }
                writeln!(output, "Not enough gold.")?;
            }
            _ => writeln!(output, "Invalid choice.")?,
        }
    }
}

fn is_quit(line: &str) -> bool {
    line.eq_ignore_ascii_case("q") || line.eq_ignore_ascii_case("quit")
}

fn save(
    repo: &SaveRepository,
    save_id: uuid::Uuid,
    state: &GameState,
    output: &mut impl Write,
) -> io::Result<()> {
    repo.save_state(&save_id, state).map_err(io_error)?;
    writeln!(output, "Saved.")?;
    Ok(())
}

fn status(state: &GameState) -> String {
    let profession = state
        .character
        .profession
        .as_deref()
        .map(|p| format!(", {p}"))
        .unwrap_or_default();
    let progression = state
        .character
        .class
        .map(|class| format!(", Lv {} {}", state.character.level, class.name()))
        .unwrap_or_default();
    let skills = if state.character.skills.is_empty() {
        String::new()
    } else {
        let list = state
            .character
            .skills
            .iter()
            .map(|(k, v)| format!("{k}:{v}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(" | Skills: {list}")
    };
    let traits = if state.character.traits.is_empty() {
        String::new()
    } else {
        format!(
            " [{}]",
            state
                .character
                .traits
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    format!(
        "Year {} | {} ({}{}{}), age {}, HP {}, Gold {}, XP {}{}{}",
        state.calendar.year,
        state.character.name,
        state.character.species,
        profession,
        progression,
        state.character.age_years,
        state.character.health,
        state.character.gold,
        state.character.xp,
        skills,
        traits,
    )
}

fn print_summary(state: &GameState, output: &mut impl Write) -> io::Result<()> {
    writeln!(
        output,
        "\n--- {} died at age {}. ---",
        state.character.name, state.character.age_years
    )?;
    if let Some(prof) = state.character.profession.as_deref() {
        writeln!(output, "Profession: {prof}")?;
    }
    if let Some(class) = state.character.class {
        writeln!(
            output,
            "Class: {} (Level {})",
            class.name(),
            state.character.level
        )?;
        writeln!(output, "XP: {}", state.character.xp)?;
    } else {
        writeln!(output, "Level: {}", state.character.level)?;
        writeln!(output, "XP: {}", state.character.xp)?;
    }
    writeln!(output, "Alignment: {}", state.character.alignment())?;
    writeln!(output, "Gold: {}", state.character.gold)?;
    if !state.character.skills.is_empty() {
        let skills = state
            .character
            .skills
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(output, "Skills: {skills}")?;
    }
    let traits = if state.character.traits.is_empty() {
        "(none)".to_string()
    } else {
        state
            .character
            .traits
            .iter()
            .cloned()
            .collect::<Vec<_>>()
            .join(", ")
    };
    writeln!(output, "Traits: {traits}")?;
    writeln!(output, "\nLife story:")?;
    for ev in &state.event_log {
        writeln!(
            output,
            "  [Year {}] {} - {}",
            ev.year, ev.title, ev.description
        )?;
    }
    Ok(())
}

/// Reads a trimmed line; `None` means EOF.
fn read_line(input: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut buf = String::new();
    let n = input.read_line(&mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    Ok(Some(buf.trim().to_string()))
}

fn read_required(
    input: &mut impl BufRead,
    output: &mut impl Write,
    prompt: &str,
) -> io::Result<Option<String>> {
    loop {
        write!(output, "{prompt}")?;
        output.flush()?;
        match read_line(input)? {
            Some(line) if !line.is_empty() => return Ok(Some(line)),
            Some(_) => writeln!(output, "Cannot be empty.")?,
            None => return Ok(None),
        }
    }
}

fn io_error<E: std::fmt::Display>(e: E) -> io::Error {
    io::Error::other(e.to_string())
}
