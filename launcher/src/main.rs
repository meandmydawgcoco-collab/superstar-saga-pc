//! Play Superstar Saga: one click to recompile your own copy of Mario & Luigi: Superstar Saga + Bowser's Minions for the 3DS (the first
//! time only), set it up, and start it in the patched Zakuro that sits next to this exe.
//!
//! BRING YOUR OWN GAME: nothing from the game ships with this. It asks for your own decrypted dump.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// the version this was made and tested with, Europe's (Mario & Luigi: Superstar Saga + Bowser's Minions); the
/// American and Japanese ones should work too
const TESTED_TITLE: &str = "00040000001B9000";
/// the game's product code (CTR-P-BRMP in Europe, BRME in America, BRMJ in Japan) without its region letter
const PRODUCT: &str = "BRM";
const MSYS_GCC: &str = r"C:\msys64\ucrt64\bin";

fn main() {
    println!("Play Superstar Saga  (BRING YOUR OWN GAME)");
    println!("------------------------------------------");
    if let Err(problem) = run() {
        println!();
        println!("Stopped: {problem}");
        pause();
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let here = std::env::current_exe().map_err(|e| e.to_string())?.parent().unwrap().to_path_buf();
    let zakuro = here.join("zakuro.exe");
    if !zakuro.exists() {
        return Err(format!("{} is missing. Keep this exe in the folder it came in.", zakuro.display()));
    }
    // portable mode: a folder named portable next to the exes keeps everything, Zakuro's things too (it looks for the same folder)
    let portable = here.join("portable");
    // the way many other recomps ask for it: a portable.txt next to the exe makes the folder (Zakuro then finds it too)
    if here.join("portable.txt").is_file() && !portable.exists() {
        let _ = std::fs::create_dir(&portable);
    }
    let portable = portable.is_dir().then_some(portable);
    let appdata = match &portable {
        Some(portable) => {
            println!("Portable mode: everything is kept in {}", portable.display());
            move_to_portable(portable);
            portable.clone()
        }
        None => PathBuf::from(std::env::var_os("APPDATA").ok_or("APPDATA isn't set")?),
    };
    let ours = appdata.join("superstar-saga-pc");
    let _ = std::fs::create_dir_all(&ours);

    let (rom, title) = game(&zakuro, &ours)?;
    println!("Your game: {}", rom.display());
    if title != TESTED_TITLE {
        println!("Note: this is title {title}. It was tested with the European version ({TESTED_TITLE}); yours should work, but nobody has checked yet.");
    }
    // the library is made from the game, so a different file is recompiled
    let library = appdata.join("3dsrecomp").join(format!("{title}.dll"));
    let marker = ours.join("built-with.txt");
    let pair = rom.display().to_string();
    let built = std::fs::read_to_string(&marker).ok().is_some_and(|text| text.trim() == pair);
    if library.exists() && built {
        println!("Already recompiled, skipping that step.");
    } else {
        recompile(&zakuro, &rom)?;
        if !library.exists() {
            return Err("the recompile finished but made no library for this game. Is this file Mario & Luigi: Superstar Saga + Bowser's Minions for the 3DS?".into());
        }
        let _ = std::fs::write(&marker, &pair);
    }

    settings(&appdata, &ours, &title)?;
    backup_saves(&appdata, &ours, &title);

    println!("Starting the game...");
    let mut play = Command::new(&zakuro);
    play.arg("--fullscreen").arg(&rom).current_dir(&here);
    play.spawn().map_err(|e| format!("couldn't start Zakuro, {e}"))?;
    Ok(())
}

/// the game dragged onto the exe, or the one picked last time, or a new pick, and its title id
fn game(zakuro: &Path, ours: &Path) -> Result<(PathBuf, String), String> {
    let saved = ours.join("rom-path.txt");
    let dropped = std::env::args_os().nth(1).map(PathBuf::from).filter(|path| path.is_file());
    let remembered = std::fs::read_to_string(&saved).ok().map(|text| PathBuf::from(text.trim())).filter(|path| path.is_file());
    let mut rom = match dropped.or(remembered) {
        Some(rom) => rom,
        None => pick_game()?,
    };
    loop {
        let out = Command::new(zakuro).arg("--title-id").arg(&rom).output().map_err(|e| format!("couldn't start Zakuro, {e}"))?;
        let code = product_code(&rom);
        let other = code.as_deref().filter(|code| !code[6..].starts_with(PRODUCT));
        if out.status.success() && other.is_none() {
            let title = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            let _ = std::fs::write(&saved, rom.to_string_lossy().as_bytes());
            return Ok((rom, title));
        }
        let said = String::from_utf8_lossy(&out.stderr).to_lowercase();
        println!();
        if let Some(code) = other {
            println!("That file is another game ({code}), not Mario & Luigi: Superstar Saga + Bowser's Minions (CTR-P-{PRODUCT}x). Pick the right game.");
        } else if said.contains("encrypt") {
            return Err("your game file is encrypted. Dump a DECRYPTED copy from your own 3DS with GodMode9, then run this again.".into());
        } else {
            println!("That file can't be read as a 3DS game: {}", said.trim());
        }
        let _ = std::fs::remove_file(&saved);
        rom = pick_game()?;
    }
}

/// the product code in the game's header (CTR-P-XXXX), which sits in the first few KB of a .cia, .3ds, .cci or .cxi;
/// None when it isn't there (the file is then left to Zakuro to judge)
fn product_code(rom: &Path) -> Option<String> {
    use std::io::Read;
    let mut head = Vec::new();
    std::fs::File::open(rom).ok()?.take(1 << 20).read_to_end(&mut head).ok()?;
    find_product_code(&head)
}

fn find_product_code(head: &[u8]) -> Option<String> {
    head.windows(10).find(|w| {
        w.starts_with(b"CTR-") && b"PNUT".contains(&w[4]) && w[5] == b'-' && w[6..].iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    }).map(|w| String::from_utf8_lossy(w).into_owned())
}

fn pick_game() -> Result<PathBuf, String> {
    println!("Pick your DECRYPTED Mario & Luigi: Superstar Saga + Bowser's Minions (3DS), dumped from your own 3DS...");
    rfd::FileDialog::new()
        .set_title("Pick your decrypted Mario & Luigi: Superstar Saga + Bowser's Minions for the 3DS (.cia, .3ds, .cci or .cxi)")
        .add_filter("3DS game", &["cia", "3ds", "cci", "cxi"])
        .pick_file()
        .ok_or_else(|| "no game was picked".to_owned())
}

/// recompiles the game through Zakuro: gcc when the PC has it, else Zakuro downloads the free Zig compiler (no questions)
fn recompile(zakuro: &Path, rom: &Path) -> Result<(), String> {
    println!();
    println!("First time: recompiling your game into PC code. This takes about 20 minutes, once.");
    let (gcc_dir, zig) = match find_gcc() {
        Ok(dir) => (dir, false),
        Err(()) => {
            println!("No C compiler found, so the free Zig compiler (about 50 MB) is downloaded for this.");
            (None, true)
        }
    };
    let mut path = std::ffi::OsString::new();
    if let Some(dir) = &gcc_dir {
        path.push(dir);
        path.push(";");
    }
    path.push(std::env::var_os("PATH").unwrap_or_default());

    let mut command = Command::new(zakuro);
    command.arg("--recompile").arg(rom);
    if zig {
        command.arg("--download-compiler");
    }
    let mut child = command
        .env("PATH", path)
        .env("RUST_LOG", "warn")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("couldn't start Zakuro, {e}"))?;
    let out = child.stdout.take().unwrap();
    let echo = std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            println!("  {line}");
        }
    });
    let mut said = String::new();
    for line in BufReader::new(child.stderr.take().unwrap()).lines().map_while(Result::ok) {
        println!("  {line}");
        said.push_str(&line);
        said.push('\n');
    }
    let _ = echo.join();
    let status = child.wait().map_err(|e| e.to_string())?;
    if status.success() {
        return Ok(());
    }
    if said.to_lowercase().contains("encrypted") {
        return Err("your game file is encrypted. Dump a DECRYPTED copy from your own 3DS with GodMode9, then run this again.".into());
    }
    Err("the recompile failed. The messages above say why.".into())
}

/// a folder to put on PATH for gcc, None when it's on PATH already
fn find_gcc() -> Result<Option<PathBuf>, ()> {
    let runs = |gcc: &Path| Command::new(gcc).arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    if runs(Path::new("gcc")) {
        return Ok(None);
    }
    let msys = PathBuf::from(MSYS_GCC);
    if runs(&msys.join("gcc.exe")) {
        return Ok(Some(msys));
    }
    Err(())
}

/// portable mode the first time: says where earlier data in the user's AppData folders is, to move it in by hand if wanted
fn move_to_portable(portable: &Path) {
    let var = |name: &str| std::env::var_os(name).filter(|dir| !dir.is_empty()).map(PathBuf::from);
    let (Some(roaming), Some(local)) = (var("APPDATA"), var("LOCALAPPDATA")) else { return };
    // Zakuro's saves, settings and logs, the recompiled games, this launcher's own notes, then Zakuro's shader cache and
    // downloaded tools, and 3dsrecomp's build folders. they lie the same way in the portable folder
    let folders: Vec<PathBuf> = [roaming.join("zakuro"), roaming.join("3dsrecomp"), roaming.join("superstar-saga-pc"), local.join("zakuro"), local.join("3dsrecomp")]
        .into_iter()
        .filter(|folder| folder.is_dir())
        .collect();
    // only once, into a portable folder that has nothing of its own yet
    let fresh = ["zakuro", "3dsrecomp", "superstar-saga-pc"].iter().all(|name| !portable.join(name).exists());
    if folders.is_empty() || !fresh {
        return;
    }
    println!();
    println!("Portable mode starts empty. Your earlier Zakuro data stays in AppData; move these folders into the portable folder yourself to bring it along:");
    for folder in &folders {
        println!("  {}", folder.display());
    }
}

/// the game's own settings, added once and left alone after, so changes made in Zakuro's menu stay
fn settings(appdata: &Path, ours: &Path, title: &str) -> Result<(), String> {
    let settings = appdata.join("zakuro").join("settings.toml");
    let section = format!("[per_game.{title}]");
    let mut text = std::fs::read_to_string(&settings).unwrap_or_default();
    if text.contains(&section) {
        return Ok(());
    }
    if zakuro_running() {
        println!("Zakuro is open, so the game's settings weren't added. Close it and run this again for them.");
        return Ok(());
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("\n{section}\nresolution = 3\nlanguage = \"english\"\nlayout = \"remaster\"\n"));
    let _ = std::fs::create_dir_all(settings.parent().unwrap());
    let _ = std::fs::create_dir_all(ours);
    std::fs::write(&settings, text).map_err(|e| e.to_string())?;
    println!("Superstar Saga set to: one screen (remaster) layout, 3x resolution, English.");
    Ok(())
}

/// how many save backups are kept, the oldest go first
const BACKUPS: usize = 10;

/// copies the game's saves into backups/<when> before each start, keeping the last BACKUPS
fn backup_saves(appdata: &Path, ours: &Path, title: &str) {
    let saves = appdata.join("zakuro").join("user").join("savedata").join(title);
    let Ok(entries) = std::fs::read_dir(&saves) else { return };
    let files: Vec<PathBuf> = entries.filter_map(Result::ok).map(|entry| entry.path()).filter(|path| path.is_file()).collect();
    if files.is_empty() {
        return;
    }
    let backups = ours.join("backups");
    let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_secs());
    let into = backups.join(when.to_string());
    if std::fs::create_dir_all(&into).is_err() {
        return;
    }
    for file in &files {
        let _ = std::fs::copy(file, into.join(file.file_name().unwrap_or_default()));
    }
    // the folders are named by the time, so sorted they're oldest first
    let mut kept: Vec<PathBuf> = std::fs::read_dir(&backups)
        .map(|entries| entries.filter_map(Result::ok).map(|entry| entry.path()).filter(|path| path.is_dir()).collect())
        .unwrap_or_default();
    kept.sort_by_key(|path| path.file_name().and_then(|name| name.to_str()?.parse::<u64>().ok()).unwrap_or(0));
    while kept.len() > BACKUPS {
        let old = kept.remove(0);
        let _ = std::fs::remove_dir_all(old);
    }
    println!("Saves backed up to {} (the last {BACKUPS} are kept).", into.display());
}

fn zakuro_running() -> bool {
    Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq zakuro.exe", "/NH"])
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).to_lowercase().contains("zakuro.exe"))
}

fn pause() {
    print!("Press Enter to close.");
    let _ = std::io::stdout().flush();
    let _ = std::io::stdin().read_line(&mut String::new());
}

#[cfg(test)]
mod remaster_tests {
    use super::*;

    #[test]
    fn product_codes() {
        let mut head = vec![0u8; 16384];
        head[14992..15002].copy_from_slice(b"CTR-P-BRMP");
        assert_eq!(find_product_code(&head).as_deref(), Some("CTR-P-BRMP"));
        head[14992..15002].copy_from_slice(b"CTR-P-AYMP");
        assert!(!find_product_code(&head).unwrap()[6..].starts_with(PRODUCT));
        assert_eq!(find_product_code(&[0u8; 64]), None);
    }

    #[test]
    fn new_players_get_remaster_and_changes_stay() {
        let root = std::env::temp_dir().join(format!("mlss-launcher-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (appdata, ours) = (root.join("appdata"), root.join("ours"));
        let file = appdata.join("zakuro").join("settings.toml");
        settings(&appdata, &ours, TESTED_TITLE).unwrap();
        let fresh = std::fs::read_to_string(&file).unwrap();
        assert!(fresh.contains("[per_game.00040000001B9000]\nresolution = 3") && fresh.contains("layout = \"remaster\""));
        // the player picks another layout: it stays
        let picked = fresh.replace("remaster", "large_top");
        std::fs::write(&file, &picked).unwrap();
        settings(&appdata, &ours, TESTED_TITLE).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), picked);
        let _ = std::fs::remove_dir_all(&root);
    }
}
