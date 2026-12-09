//! Terminal UI for Living Legends. All game logic lives in `game-core`; this
//! crate only reads input, writes text, and persists through `game-storage`.
//!
//! The menu and turn loops are split into functions that take `impl BufRead`
//! and `impl Write` so integration tests can drive them with scripted input.

use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use game_core::{age_one_year, apply_choice, GameState};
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
    let name = read_required(input, output, "Name: ")?;
    let species = read_required(input, output, "Species: ")?;
    let mut state = GameState::new(&name, &species, seed);
    writeln!(output, "Seed: {seed}")?;
    let meta = repo
        .create_save(&format!("{name} ({species})"), &state)
        .map_err(io_error)?;
    writeln!(output, "Your life begins.")?;
    life_loop(repo, meta.id, &mut state, input, output)
}

/// Resumes the most recent save. Exposed so tests can drive it directly.
pub fn resume(
    repo: &SaveRepository,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> io::Result<()> {
    let saves = repo.list_saves().map_err(io_error)?;
    let Some(meta) = saves.into_iter().next() else {
        writeln!(output, "No saves yet.")?;
        return Ok(());
    };
    let mut state = repo.load_save(&meta.id).map_err(io_error)?;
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
    if line.eq_ignore_ascii_case("q") {
        return Ok(());
    }
    match line.parse::<usize>() {
        Ok(n) if n >= 1 && n <= saves.len() => {
            repo.delete_save(&saves[n - 1].id).map_err(io_error)?;
            writeln!(output, "Deleted.")?;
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
        writeln!(output, "{}", status(state))?;
        write!(output, "Press Enter to age one year (q to save & quit): ")?;
        output.flush()?;
        let Some(line) = read_line(input)? else {
            save(repo, save_id, state, output)?;
            return Ok(());
        };
        if line.eq_ignore_ascii_case("q") {
            save(repo, save_id, state, output)?;
            return Ok(());
        }

        let event = age_one_year(state);
        if !state.character.is_alive {
            save(repo, save_id, state, output)?;
            print_summary(state, output)?;
            return Ok(());
        }
        if let Some(event) = event {
            writeln!(output, "\n{}", event.event.title)?;
            writeln!(output, "{}", event.event.text)?;
            for (i, ch) in event.event.choices.iter().enumerate() {
                writeln!(output, "  {}. {}", i + 1, ch.label)?;
            }
            let choice = loop {
                write!(output, "Choice (1..{}): ", event.event.choices.len())?;
                output.flush()?;
                let Some(line) = read_line(input)? else {
                    save(repo, save_id, state, output)?;
                    return Ok(());
                };
                if line.eq_ignore_ascii_case("q") {
                    save(repo, save_id, state, output)?;
                    return Ok(());
                }
                match line.parse::<usize>() {
                    Ok(n) if n >= 1 && n <= event.event.choices.len() => break n - 1,
                    _ => writeln!(output, "Invalid choice.")?,
                }
            };
            apply_choice(state, &event, choice);
        }

        // Autosave after every completed turn.
        repo.save_state(&save_id, state).map_err(io_error)?;
    }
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
        "Year {} | {} ({}), age {}, HP {}, Gold {}{}",
        state.calendar.year,
        state.character.name,
        state.character.species,
        state.character.age_years,
        state.character.health,
        state.character.gold,
        traits,
    )
}

fn print_summary(state: &GameState, output: &mut impl Write) -> io::Result<()> {
    writeln!(
        output,
        "\n\u{1f480} {} died at age {}.",
        state.character.name, state.character.age_years
    )?;
    writeln!(output, "Gold: {}", state.character.gold)?;
    let traits = state
        .character
        .traits
        .iter()
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    writeln!(output, "Traits: {}", traits)?;
    writeln!(output, "\nLife story:")?;
    for ev in &state.event_log {
        writeln!(
            output,
            "  [Year {}] {} — {}",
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
) -> io::Result<String> {
    loop {
        write!(output, "{prompt}")?;
        output.flush()?;
        match read_line(input)? {
            Some(line) if !line.is_empty() => return Ok(line),
            Some(_) => writeln!(output, "Cannot be empty.")?,
            None => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "end of input")),
        }
    }
}

fn io_error<E: std::fmt::Display>(e: E) -> io::Error {
    io::Error::other(e.to_string())
}
