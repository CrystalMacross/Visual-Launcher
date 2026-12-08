//! From a prepared version to a running game.
//!
//! Speed: the command is built from cached data only (no network, no hashing), Java's class data sharing
//! archive is in place (see [`crate::java::ensure_cds_base`]), and the heap starts large enough that the game
//! does not resize it while loading.
//!
//! Privacy: the access token never appears on the command line, where every program on the computer could read
//! it. It goes into a Java argument file only the user can read, which is deleted as soon as Java has read it.
//! `--clientId` and `--xuid` (only used for Mojang's telemetry) are not passed at all.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::Serialize;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::{watch, Notify};
use zeroize::Zeroizing;

use crate::error::{coded, Result};
use crate::java::JavaInstall;
use crate::mojang::VersionJson;
use crate::rules::Environment;
use crate::settings::GcPreset;
use crate::{fsutil, redact, Paths, LAUNCHER_NAME, LAUNCHER_VERSION};

/// Who plays.
#[derive(Clone)]
pub struct LaunchAuth {
    pub name: String,
    /// Without dashes.
    pub uuid: String,
    pub access_token: Zeroizing<String>,
}

impl std::fmt::Debug for LaunchAuth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LaunchAuth")
            .field("name", &self.name)
            .field("uuid", &self.uuid)
            .field("access_token", &"[entfernt]")
            .finish()
    }
}

/// Per-start choices.
#[derive(Clone, Debug, Default)]
pub struct LaunchOptions {
    pub memory_mb: u32,
    pub gc: GcPreset,
    pub extra_jvm_args: Vec<String>,
    pub resolution: Option<(u32, u32)>,
    pub join_server: Option<String>,
    pub fast_start: bool,
    /// Windows: start the game with "above normal" priority.
    pub high_priority: bool,
}

/// Everything a start needs, resolved.
pub struct LaunchPlan<'a> {
    pub paths: &'a Paths,
    pub version: &'a VersionJson,
    pub classpath: &'a [PathBuf],
    pub natives_dir: &'a Path,
    pub asset_index: &'a str,
    pub game_dir: &'a Path,
    pub java: &'a JavaInstall,
}

/// A ready command line.
pub struct GameCommand {
    pub java: PathBuf,
    pub java_major: u32,
    pub jvm: Vec<String>,
    pub main_class: String,
    pub game: Vec<String>,
    pub game_dir: PathBuf,
    /// Values that must never show up in output.
    pub secrets: Vec<Zeroizing<String>>,
    pub high_priority: bool,
}

impl GameCommand {
    /// The command line with secrets masked, for the log.
    pub fn display(&self) -> String {
        let mut parts = vec![self.java.display().to_string()];
        parts.extend(self.jvm.iter().cloned());
        parts.push(self.main_class.clone());
        parts.extend(self.game.iter().cloned());
        let secrets: Vec<&str> = self.secrets.iter().map(|s| s.as_str()).collect();
        redact::redact(&parts.join(" "), &secrets)
    }
}

pub fn gc_flags(gc: GcPreset, java_major: u32) -> Vec<String> {
    let flags: &[&str] = match gc {
        GcPreset::Zgc if java_major >= 23 => &["-XX:+UseZGC"],
        GcPreset::Zgc if java_major >= 21 => &["-XX:+UseZGC", "-XX:+ZGenerational"],
        // The vanilla launcher's G1 tuning (also the fallback for ZGC on old Java, where it is not generational).
        _ => &[
            "-XX:+UnlockExperimentalVMOptions",
            "-XX:+UseG1GC",
            "-XX:G1NewSizePercent=20",
            "-XX:G1ReservePercent=20",
            "-XX:MaxGCPauseMillis=50",
            "-XX:G1HeapRegionSize=32M",
        ],
    };
    flags.iter().map(|s| s.to_string()).collect()
}

/// Splits user-entered JVM arguments; quotes group words.
pub fn split_args(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut has_token = false;
    for c in text.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => current.push(c),
            (None, '"' | '\'') => {
                quote = Some(c);
                has_token = true;
            }
            (None, c) if c.is_whitespace() => {
                if has_token || !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                    has_token = false;
                }
            }
            (None, c) => current.push(c),
        }
    }
    if has_token || !current.is_empty() {
        out.push(current);
    }
    out
}

fn substitute(arg: &str, vars: &BTreeMap<&str, String>) -> String {
    let mut out = String::with_capacity(arg.len());
    let mut rest = arg;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find('}') {
            Some(end) => {
                let name = &after[..end];
                match vars.get(name) {
                    Some(value) => out.push_str(value),
                    None => out.push_str(&rest[start..start + 3 + end]),
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// Arguments that only feed Mojang's telemetry: dropped together with their value.
const DROPPED_GAME_ARGS: [&str; 2] = ["--clientId", "--xuid"];

pub fn build_command(
    plan: &LaunchPlan,
    auth: &LaunchAuth,
    opts: &LaunchOptions,
    env: &Environment,
) -> Result<GameCommand> {
    let version = plan.version;
    let main_class = version.main_class.clone().ok_or_else(|| coded("version.broken", "version without main class"))?;
    let mut env = env.clone();
    if opts.resolution.is_some() {
        env = env.with_feature("has_custom_resolution", true);
    }
    let quick_play = opts.join_server.is_some()
        && version.arguments.as_ref().is_some_and(|a| {
            a.game.iter().any(|arg| {
                matches!(arg, crate::mojang::Argument::Ruled { value, .. }
                if matches!(value, crate::mojang::ArgValue::Many(v) if v.iter().any(|s| s == "--quickPlayMultiplayer")))
            })
        });
    if quick_play {
        env = env.with_feature("is_quick_play_multiplayer", true);
    }

    let separator = if cfg!(windows) { ";" } else { ":" };
    let classpath = plan.classpath.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(separator);
    let (width, height) = opts.resolution.unwrap_or((854, 480));
    let mut vars: BTreeMap<&str, String> = BTreeMap::new();
    vars.insert("auth_player_name", auth.name.clone());
    vars.insert("version_name", version.id.clone());
    vars.insert("game_directory", plan.game_dir.display().to_string());
    vars.insert("assets_root", plan.paths.assets().display().to_string());
    vars.insert("game_assets", plan.paths.assets().join("virtual").join(plan.asset_index).display().to_string());
    vars.insert("assets_index_name", plan.asset_index.to_owned());
    vars.insert("auth_uuid", auth.uuid.clone());
    vars.insert("auth_access_token", auth.access_token.to_string());
    vars.insert("auth_session", auth.access_token.to_string());
    vars.insert("user_type", "msa".into());
    vars.insert("version_type", version.kind.clone().unwrap_or_else(|| "release".into()));
    vars.insert("user_properties", "{}".into());
    vars.insert("resolution_width", width.to_string());
    vars.insert("resolution_height", height.to_string());
    vars.insert("natives_directory", plan.natives_dir.display().to_string());
    vars.insert("launcher_name", LAUNCHER_NAME.into());
    vars.insert("launcher_version", LAUNCHER_VERSION.into());
    vars.insert("classpath", classpath);
    vars.insert("classpath_separator", separator.into());
    vars.insert("library_directory", plan.paths.libraries().display().to_string());
    vars.insert("quickPlayMultiplayer", opts.join_server.clone().unwrap_or_default());
    vars.insert("clientid", String::new());
    vars.insert("auth_xuid", String::new());

    // JVM: memory and GC first, so that the version's and the user's own flags can override them.
    let memory = opts.memory_mb.max(512);
    let mut jvm = vec![format!("-Xmx{memory}M"), format!("-Xms{}M", (memory / 2).max(512))];
    let user_picks_gc = opts.extra_jvm_args.iter().any(|a| a.starts_with("-XX:+Use") && a.ends_with("GC"));
    if !user_picks_gc {
        jvm.extend(gc_flags(opts.gc, plan.java.major));
    }
    // No shared memory file for performance counters: saves disk writes and hides the JVM from other users.
    jvm.push("-XX:+PerfDisableSharedMem".into());
    match &version.arguments {
        Some(arguments) if !arguments.jvm.is_empty() => {
            for arg in &arguments.jvm {
                jvm.extend(arg.values(&env).iter().map(|a| substitute(a, &vars)));
            }
        }
        _ => {
            if env.os == "osx" {
                jvm.push("-XstartOnFirstThread".into());
            }
            jvm.push(format!("-Djava.library.path={}", vars["natives_directory"]));
            jvm.push(format!("-Dminecraft.launcher.brand={LAUNCHER_NAME}"));
            jvm.push(format!("-Dminecraft.launcher.version={LAUNCHER_VERSION}"));
            jvm.push("-cp".into());
            jvm.push(vars["classpath"].clone());
        }
    }
    // The user's own flags go last but before the class path, which must stay right after -cp.
    let cp_at = jvm.iter().position(|a| a == "-cp" || a == "-classpath").unwrap_or(jvm.len());
    for (i, arg) in opts.extra_jvm_args.iter().enumerate() {
        jvm.insert(cp_at + i, arg.clone());
    }

    // Game arguments.
    let raw: Vec<String> = match (&version.arguments, &version.minecraft_arguments) {
        (Some(arguments), _) if !arguments.game.is_empty() => {
            arguments.game.iter().flat_map(|a| a.values(&env)).collect()
        }
        (_, Some(legacy)) => legacy.split_whitespace().map(str::to_owned).collect(),
        _ => Vec::new(),
    };
    let mut game = Vec::new();
    let mut iter = raw.into_iter().peekable();
    while let Some(arg) = iter.next() {
        if DROPPED_GAME_ARGS.contains(&arg.as_str()) {
            if iter.peek().is_some_and(|next| !next.starts_with("--")) {
                iter.next();
            }
            continue;
        }
        game.push(substitute(&arg, &vars));
    }
    if let Some(server) = opts.join_server.as_ref().filter(|_| !quick_play) {
        let (host, port) = match server.rsplit_once(':') {
            Some((h, p)) if p.parse::<u16>().is_ok() => (h.to_owned(), p.to_owned()),
            _ => (server.clone(), "25565".to_owned()),
        };
        game.extend(["--server".into(), host, "--port".into(), port]);
    }
    if opts.resolution.is_some() && !game.iter().any(|a| a == "--width") {
        game.extend(["--width".into(), width.to_string(), "--height".into(), height.to_string()]);
    }

    Ok(GameCommand {
        java: plan.java.java.clone(),
        java_major: plan.java.major,
        jvm,
        main_class,
        game,
        game_dir: plan.game_dir.to_path_buf(),
        secrets: vec![auth.access_token.clone()],
        high_priority: opts.high_priority,
    })
}

/// One argument in Java's argument file syntax.
pub fn quote_argfile(arg: &str) -> String {
    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    for c in arg.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Java reads argument files in the system's ANSI code page on Windows (like command lines), UTF-8 elsewhere.
fn encode_for_java(text: &str) -> Vec<u8> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Globalization::{GetACP, WideCharToMultiByte, CP_ACP};
        // SAFETY: plain Win32 calls with buffers sized as the API asks.
        unsafe {
            if GetACP() != 65001 {
                let wide: Vec<u16> = text.encode_utf16().collect();
                let len = WideCharToMultiByte(
                    CP_ACP,
                    0,
                    wide.as_ptr(),
                    wide.len() as i32,
                    std::ptr::null_mut(),
                    0,
                    std::ptr::null(),
                    std::ptr::null_mut(),
                );
                if len > 0 {
                    let mut out = vec![0u8; len as usize];
                    WideCharToMultiByte(
                        CP_ACP,
                        0,
                        wide.as_ptr(),
                        wide.len() as i32,
                        out.as_mut_ptr(),
                        len,
                        std::ptr::null(),
                        std::ptr::null_mut(),
                    );
                    return out;
                }
            }
        }
    }
    text.as_bytes().to_vec()
}

/// A line the game printed.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputLine {
    pub line: String,
    pub error: bool,
}

pub type OutputFn = Arc<dyn Fn(OutputLine) + Send + Sync>;

/// How a game session ended.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExitInfo {
    pub code: Option<i32>,
    pub seconds: u64,
    pub crash_report: Option<String>,
    pub killed: bool,
}

/// A running game.
pub struct RunningGame {
    pub pid: Option<u32>,
    pub started: Instant,
    kill: Arc<Notify>,
    exit: watch::Receiver<Option<ExitInfo>>,
}

impl RunningGame {
    pub fn kill(&self) {
        self.kill.notify_one();
    }
    pub async fn wait(&self) -> ExitInfo {
        let mut exit = self.exit.clone();
        loop {
            if let Some(info) = exit.borrow().clone() {
                return info;
            }
            if exit.changed().await.is_err() {
                return exit.borrow().clone().unwrap_or(ExitInfo {
                    code: None,
                    seconds: 0,
                    crash_report: None,
                    killed: false,
                });
            }
        }
    }
    pub fn exited(&self) -> Option<ExitInfo> {
        self.exit.borrow().clone()
    }
}

/// Starts the game. Output lines go through `on_output` with secrets masked.
pub fn start(paths: &Paths, cmd: GameCommand, on_output: OutputFn) -> Result<RunningGame> {
    std::fs::create_dir_all(&cmd.game_dir)?;
    let mut command = tokio::process::Command::new(&cmd.java);
    command.current_dir(&cmd.game_dir).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // An AppImage puts its own libraries on the search path; the game must not see them.
    if std::env::var_os("APPIMAGE").is_some() {
        command.env_remove("LD_LIBRARY_PATH");
    }
    #[cfg(windows)]
    // CREATE_NO_WINDOW, and ABOVE_NORMAL_PRIORITY_CLASS so that background programs do not steal frames
    command.creation_flags(0x0800_0000 | if cmd.high_priority { 0x0000_8000 } else { 0 });
    #[cfg(unix)]
    command.process_group(0); // the game survives the launcher (and its terminal) closing

    let argfile = if cmd.java_major >= 9 {
        // java @file: everything from the first JVM flag to the last game argument.
        let mut text = String::new();
        for arg in cmd.jvm.iter().chain(std::iter::once(&cmd.main_class)).chain(cmd.game.iter()) {
            text.push_str(&quote_argfile(arg));
            text.push('\n');
        }
        let path = paths.tmp().join(format!("launch-{}.args", fsutil::random_suffix()));
        let bytes = Zeroizing::new(encode_for_java(&text));
        drop(Zeroizing::new(text));
        fsutil::write_private(&path, &bytes)?;
        command.arg(format!("@{}", path.display()));
        Some(path)
    } else {
        // Java 8 cannot read argument files.
        command.args(&cmd.jvm).arg(&cmd.main_class).args(&cmd.game);
        None
    };
    log::info!("starting: {}", cmd.display());

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            if let Some(path) = &argfile {
                let _ = std::fs::remove_file(path);
            }
            return Err(coded("launch.spawn", format!("Java could not be started: {e}")));
        }
    };
    let pid = child.id();
    let started = Instant::now();
    let secrets: Arc<Vec<String>> = Arc::new(cmd.secrets.iter().map(|s| s.to_string()).collect());
    let crash_report: Arc<std::sync::Mutex<Option<String>>> = Arc::default();
    let first_output = Arc::new(Notify::new());

    // The argument file holds the token: delete it once Java has read it (it has as soon as the game prints
    // anything), at the latest after 30 seconds or when the game ends.
    let argfile = Arc::new(std::sync::Mutex::new(argfile));
    let delete_argfile = {
        let argfile = argfile.clone();
        move || {
            if let Some(path) = argfile.lock().unwrap().take() {
                let _ = std::fs::remove_file(path);
            }
        }
    };
    {
        let first_output = first_output.clone();
        let delete_argfile = delete_argfile.clone();
        tokio::spawn(async move {
            let _ = tokio::time::timeout(Duration::from_secs(30), first_output.notified()).await;
            delete_argfile();
        });
    }

    let mut readers = Vec::new();
    for (stream, error) in [
        (child.stdout.take().map(|s| Box::new(s) as Box<dyn tokio::io::AsyncRead + Send + Unpin>), false),
        (child.stderr.take().map(|s| Box::new(s) as Box<dyn tokio::io::AsyncRead + Send + Unpin>), true),
    ] {
        let Some(stream) = stream else { continue };
        let on_output = on_output.clone();
        let secrets = secrets.clone();
        let crash_report = crash_report.clone();
        let first_output = first_output.clone();
        readers.push(tokio::spawn(async move {
            let mut reader = BufReader::new(stream);
            let mut buf = Vec::new();
            loop {
                buf.clear();
                match reader.read_until(b'\n', &mut buf).await {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                first_output.notify_one();
                let text = String::from_utf8_lossy(&buf);
                let text = text.trim_end_matches(['\n', '\r']);
                let refs: Vec<&str> = secrets.iter().map(String::as_str).collect();
                let line = redact::redact(text, &refs);
                if let Some(path) = line.split("Crash report saved to:").nth(1) {
                    let path = path.trim().trim_start_matches("#@!@#").trim().to_owned();
                    *crash_report.lock().unwrap() = Some(path);
                }
                on_output(OutputLine { line, error });
            }
        }));
    }

    let kill = Arc::new(Notify::new());
    let (exit_tx, exit_rx) = watch::channel(None);
    {
        let kill = kill.clone();
        tokio::spawn(async move {
            let mut killed = false;
            let status = tokio::select! {
                status = child.wait() => status,
                _ = kill.notified() => {
                    killed = true;
                    let _ = child.start_kill();
                    child.wait().await
                }
            };
            for reader in readers {
                let _ = tokio::time::timeout(Duration::from_secs(2), reader).await;
            }
            delete_argfile();
            let info = ExitInfo {
                code: status.ok().and_then(|s| s.code()),
                seconds: started.elapsed().as_secs(),
                crash_report: crash_report.lock().unwrap().clone(),
                killed,
            };
            log::info!("game ended: {info:?}");
            let _ = exit_tx.send(Some(info));
        });
    }
    Ok(RunningGame { pid, started, kill, exit: exit_rx })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mojang::VersionJson;

    #[test]
    fn splitting() {
        assert_eq!(
            split_args(r#"-Xss2M  -Dfoo="a b" '-Dx=y z' -Dempty="""#),
            ["-Xss2M", "-Dfoo=a b", "-Dx=y z", "-Dempty="]
        );
        assert!(split_args("   ").is_empty());
    }

    #[test]
    fn substitution() {
        let mut vars = BTreeMap::new();
        vars.insert("a", "1".to_string());
        assert_eq!(substitute("x${a}y${b}z${", &vars), "x1y${b}z${");
    }

    #[test]
    fn argfile_quoting() {
        assert_eq!(quote_argfile(r#"C:\Users\Jörg "x""#), r#""C:\\Users\\Jörg \"x\"""#);
        assert_eq!(quote_argfile(""), "\"\"");
    }

    fn version() -> VersionJson {
        serde_json::from_str(include_str!("../tests/data/version.json")).unwrap()
    }

    #[test]
    fn command() {
        let paths = Paths::new("/data");
        let v = version();
        let java = JavaInstall { java: "/java/bin/java".into(), major: 21, version: "21".into() };
        let classpath =
            vec![PathBuf::from("/data/libraries/a.jar"), PathBuf::from("/data/versions/1.21.11/1.21.11.jar")];
        let plan = LaunchPlan {
            paths: &paths,
            version: &v,
            classpath: &classpath,
            natives_dir: Path::new("/data/natives/1.21.11"),
            asset_index: "29",
            game_dir: Path::new("/data/instances/x/minecraft"),
            java: &java,
        };
        let auth = LaunchAuth {
            name: "Steve".into(),
            uuid: "0123".into(),
            access_token: Zeroizing::new("tok-123456789-secret".into()),
        };
        let opts = LaunchOptions {
            memory_mb: 4096,
            gc: GcPreset::Zgc,
            extra_jvm_args: vec!["-Dx=1".into()],
            join_server: Some("play.example.net".into()),
            fast_start: false,
            resolution: None,
            high_priority: true,
        };
        let env = Environment { os: "linux", os_version: "6".into(), arch: "x86_64", features: Default::default() };
        let cmd = build_command(&plan, &auth, &opts, &env).unwrap();
        assert_eq!(cmd.main_class, "net.fabricmc.loader.impl.launch.knot.KnotClient");
        assert_eq!(&cmd.jvm[..4], ["-Xmx4096M", "-Xms2048M", "-XX:+UseZGC", "-XX:+ZGenerational"]);
        let cp = cmd.jvm.iter().position(|a| a == "-cp").unwrap();
        assert_eq!(cmd.jvm[cp + 1], "/data/libraries/a.jar:/data/versions/1.21.11/1.21.11.jar");
        assert_eq!(cmd.jvm[cp - 1], "-Dx=1");
        assert!(cmd.jvm.contains(&"-Djava.library.path=/data/natives/1.21.11".to_string()));
        assert!(cmd.jvm.contains(&"-DFabricMcEmu= net.minecraft.client.main.Main ".to_string()));
        assert!(!cmd.jvm.iter().any(|a| a == "-XstartOnFirstThread"));
        // telemetry ids are gone, quick play joins the server
        assert!(!cmd.game.iter().any(|a| a == "--clientId" || a == "--xuid"));
        let i = cmd.game.iter().position(|a| a == "--quickPlayMultiplayer").unwrap();
        assert_eq!(cmd.game[i + 1], "play.example.net");
        assert!(!cmd.game.iter().any(|a| a == "--demo" || a == "--width" || a == "--server"));
        let token = cmd.game.iter().position(|a| a == "--accessToken").unwrap();
        assert_eq!(cmd.game[token + 1], "tok-123456789-secret");
        assert_eq!(cmd.game[cmd.game.iter().position(|a| a == "--versionType").unwrap() + 1], "release");
        assert!(cmd.display().contains("--accessToken [entfernt]"), "{}", cmd.display());
        assert!(!cmd.game.iter().any(|a| a.contains("${")), "{:?}", cmd.game);
        assert!(!cmd.jvm.iter().any(|a| a.contains("${")), "{:?}", cmd.jvm);

        // G1 by default, resolution feature
        let opts =
            LaunchOptions { memory_mb: 2048, resolution: Some((1280, 720)), fast_start: true, ..Default::default() };
        let cmd = build_command(&plan, &auth, &opts, &env).unwrap();
        assert!(cmd.jvm.contains(&"-XX:+UseG1GC".to_string()));
        assert!(!cmd.jvm.iter().any(|a| a.contains("SharedArchiveFile")));
        let w = cmd.game.iter().position(|a| a == "--width").unwrap();
        assert_eq!(cmd.game[w + 1], "1280");
    }
}
