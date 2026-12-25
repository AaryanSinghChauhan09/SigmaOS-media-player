use sigmaos_media_player::{
    load_playlist, load_state, save_state, PlayerState, Queue, Repeat, Track,
};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn usage() -> &'static str {
    "Usage: sigmaos-media-player <command> [args] [options]\n\
     \n\
     Commands:\n\
     \x20 info <playlist> [--json]        Parse and list tracks\n\
     \x20 load <playlist>                 Load playlist into player state\n\
     \x20 status [--json]                 Show queue position/repeat/shuffle\n\
     \x20 now-playing [--json]            Show current track\n\
     \x20 next | prev | jump <n>          Move playback position\n\
     \x20 shuffle on|off [--seed N]       Toggle deterministic shuffle\n\
     \x20 repeat off|all|one              Set repeat mode\n\
     \n\
     Options:\n\
     \x20 --state <file>   Player state path (default ~/.local/state/sigmaos-media-player.json)\n\
     \x20 --json           Machine-readable output\n\
     \x20 -h, --help"
}

struct Cli {
    positional: Vec<String>,
    json: bool,
    state: PathBuf,
    seed: u64,
}

fn parse_args(args: &[String]) -> Result<Cli, String> {
    let mut cli = Cli {
        positional: Vec::new(),
        json: false,
        state: default_state_path(),
        seed: 1,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => cli.json = true,
            "--state" => {
                i += 1;
                cli.state = args.get(i).ok_or("--state requires a path")?.into();
            }
            "--seed" => {
                i += 1;
                cli.seed = args
                    .get(i)
                    .and_then(|v| v.parse().ok())
                    .ok_or("bad --seed")?;
            }
            s if s.starts_with('-') => return Err(format!("unknown option: {s}")),
            s => cli.positional.push(s.to_string()),
        }
        i += 1;
    }
    Ok(cli)
}

fn default_state_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_STATE_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("sigmaos-media-player/state.json");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
    PathBuf::from(home).join(".local/state/sigmaos-media-player/state.json")
}

fn load_or_default(cli: &Cli) -> PlayerState {
    load_state(&cli.state)
}

fn track_json(t: &Track) -> serde_json::Value {
    serde_json::json!({
        "location": t.location,
        "title": t.title,
        "artist": t.artist,
        "album": t.album,
        "duration_secs": t.duration_secs,
    })
}

fn status_json(state: &PlayerState) -> serde_json::Value {
    let q = &state.queue;
    serde_json::json!({
        "position": q.current + 1,
        "total": q.tracks.len(),
        "repeat": format!("{:?}", q.repeat).to_lowercase(),
        "shuffle": q.shuffle,
        "current": q.current_track().map(track_json),
        "source": state.source,
    })
}

fn render_status(state: &PlayerState) -> String {
    use std::fmt::Write as _;
    let q = &state.queue;
    let mut out = String::new();
    let _ = writeln!(out, "Queue: {}/{}", q.current + 1, q.tracks.len());
    let _ = writeln!(out, "Repeat: {:?}", q.repeat);
    let _ = writeln!(out, "Shuffle: {}", q.shuffle);
    if let Some(t) = q.current_track() {
        let artist = t
            .artist
            .as_deref()
            .map(|a| format!("{a} — "))
            .unwrap_or_default();
        let _ = writeln!(out, "Now playing: {artist}{}", t.title);
    } else {
        let _ = writeln!(out, "Now playing: (empty queue)");
    }
    if let Some(src) = &state.source {
        let _ = writeln!(out, "Source: {src}");
    }
    out
}

fn run() -> Result<ExitCode, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        eprintln!("{}", usage());
        return Ok(if args.is_empty() {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        });
    }
    let cli = parse_args(&args)?;
    let cmd = cli.positional.first().map(String::as_str).unwrap_or("");

    match cmd {
        "info" => {
            let file = cli
                .positional
                .get(1)
                .ok_or("info requires a playlist path")?;
            let tracks = load_playlist(Path::new(file)).map_err(|e| e.to_string())?;
            if cli.json {
                let v: Vec<_> = tracks.iter().map(track_json).collect();
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
            } else {
                for (i, t) in tracks.iter().enumerate() {
                    let artist = t
                        .artist
                        .as_deref()
                        .map(|a| format!("{a} — "))
                        .unwrap_or_default();
                    let dur = if t.duration_secs >= 0 {
                        format!(" {:>6}s", t.duration_secs)
                    } else {
                        String::new()
                    };
                    println!("{:>3}. {artist}{}{}", i + 1, t.title, dur);
                }
                eprintln!("{} track(s)", tracks.len());
            }
            Ok(ExitCode::SUCCESS)
        }
        "load" => {
            let file = cli
                .positional
                .get(1)
                .ok_or("load requires a playlist path")?;
            let tracks = load_playlist(Path::new(file)).map_err(|e| e.to_string())?;
            let mut state = load_or_default(&cli);
            state.queue = Queue::new(tracks);
            state.source = Some(file.clone());
            save_state(&cli.state, &state).map_err(|e| e.to_string())?;
            println!(
                "loaded {} track(s) -> {}",
                state.queue.tracks.len(),
                cli.state.display()
            );
            Ok(ExitCode::SUCCESS)
        }
        "status" | "now-playing" => {
            let state = load_or_default(&cli);
            if cli.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&status_json(&state)).unwrap()
                );
            } else if cmd == "now-playing" {
                match state.queue.current_track() {
                    Some(t) => println!("{}", t.title),
                    None => println!("(empty queue)"),
                }
            } else {
                print!("{}", render_status(&state));
            }
            Ok(ExitCode::SUCCESS)
        }
        "next" | "prev" => {
            let mut state = load_or_default(&cli);
            let advanced = if cmd == "next" {
                state.queue.advance()
            } else {
                state.queue.retreat()
            };
            save_state(&cli.state, &state).map_err(|e| e.to_string())?;
            if cli.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&status_json(&state)).unwrap()
                );
            } else {
                match state.queue.current_track() {
                    Some(t) => println!(
                        "{} ({}/{})",
                        t.title,
                        state.queue.current + 1,
                        state.queue.tracks.len()
                    ),
                    None => println!("(end of queue)"),
                }
                if !advanced && cmd == "next" && state.queue.repeat == Repeat::Off {
                    eprintln!("end of queue");
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        "jump" => {
            let n: usize = cli
                .positional
                .get(1)
                .and_then(|v| v.parse().ok())
                .ok_or("jump requires a 1-based index")?;
            let mut state = load_or_default(&cli);
            if !state.queue.jump(n.saturating_sub(1)) {
                return Err(format!(
                    "index {n} out of range ({} tracks)",
                    state.queue.tracks.len()
                ));
            }
            save_state(&cli.state, &state).map_err(|e| e.to_string())?;
            println!(
                "jumped to {}",
                state
                    .queue
                    .current_track()
                    .map(|t| t.title.as_str())
                    .unwrap_or("?")
            );
            Ok(ExitCode::SUCCESS)
        }
        "shuffle" => {
            let on = match cli.positional.get(1).map(String::as_str) {
                Some("on") => true,
                Some("off") => false,
                _ => return Err("shuffle requires on|off".into()),
            };
            let mut state = load_or_default(&cli);
            state.queue.set_shuffle(on, cli.seed);
            save_state(&cli.state, &state).map_err(|e| e.to_string())?;
            println!("shuffle {}", if on { "on" } else { "off" });
            Ok(ExitCode::SUCCESS)
        }
        "repeat" => {
            let r = match cli.positional.get(1).map(String::as_str) {
                Some("off") => Repeat::Off,
                Some("all") => Repeat::All,
                Some("one") => Repeat::One,
                _ => return Err("repeat requires off|all|one".into()),
            };
            let mut state = load_or_default(&cli);
            state.queue.set_repeat(r);
            save_state(&cli.state, &state).map_err(|e| e.to_string())?;
            println!("repeat set");
            Ok(ExitCode::SUCCESS)
        }
        _ => Err(format!("unknown command '{}'\n{}", cmd, usage())),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("sigmaos-media-player: {e}");
            ExitCode::from(2)
        }
    }
}
