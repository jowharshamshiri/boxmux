//! Building the program, and checking what was built before it is archived.

use crate::platform::Platform;
use crate::{commit, Result};
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The program of a release: the binary of the package of the same name.
pub const PROGRAM: &str = "boxmux";

/// What a build produced, and the paths of the machine it was built on, which the program may
/// not carry.
pub struct Built {
    pub program: PathBuf,
    pub machine_paths: Vec<PathBuf>,
}

fn run(cmd: &mut Command) -> Result<Vec<u8>> {
    let shown = format!("{:?}", cmd);
    let out = cmd
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("cannot run {}: {}", shown, e))?;
    if !out.status.success() {
        return Err(format!("{} failed ({})", shown, out.status));
    }
    Ok(out.stdout)
}

fn metadata(repo: &Path, deps: bool) -> Result<serde_json::Value> {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(repo)
        .args(["metadata", "--format-version", "1", "--locked"]);
    if !deps {
        cmd.arg("--no-deps");
    }
    serde_json::from_slice(&run(&mut cmd)?).map_err(|e| format!("cargo metadata: {}", e))
}

/// The version being released: the repository's `version.txt`, which the package must carry,
/// since `boxmux --version` reports its package's version.
pub fn version(repo: &Path) -> Result<String> {
    let file = repo.join("version.txt");
    let version = std::fs::read_to_string(&file)
        .map_err(|e| format!("cannot read {}: {}", file.display(), e))?
        .trim()
        .to_owned();
    package_agrees(&metadata(repo, false)?, &version)?;
    Ok(version)
}

fn package_agrees(meta: &serde_json::Value, version: &str) -> Result<()> {
    let packages = meta["packages"]
        .as_array()
        .ok_or("cargo metadata lists no packages")?;
    let package = packages
        .iter()
        .find(|p| p["name"] == PROGRAM)
        .ok_or_else(|| format!("the workspace has no package {}", PROGRAM))?;
    let carried = package["version"].as_str().unwrap_or_default();
    if carried != version {
        return Err(format!(
            "version.txt says {} and the package {} says {}: a release has one version",
            version, PROGRAM, carried
        ));
    }
    Ok(())
}

/// Cargo's home, as the dependency graph reads crates from it: the part of a registry or git
/// dependency's manifest path before its `registry` or `git` folder.
fn cargo_home(meta: &serde_json::Value) -> Option<PathBuf> {
    meta["packages"].as_array()?.iter().find_map(|p| {
        let manifest = p["manifest_path"].as_str()?;
        [
            "/registry/",
            "\\registry\\",
            "/git/checkouts/",
            "\\git\\checkouts\\",
        ]
        .iter()
        .find_map(|marker| {
            manifest
                .find(marker)
                .map(|at| PathBuf::from(&manifest[..at]))
        })
    })
}

/// The flags that replace this machine's paths, wherever rustc writes one into the program (a
/// panic's location, a file included at build time), with fixed ones. Rustc applies the last
/// prefix that matches, so the most specific comes last.
fn remaps(pairs: &[(PathBuf, &str)]) -> String {
    pairs
        .iter()
        .map(|(from, to)| format!("--remap-path-prefix={}={}", from.display(), to))
        .collect::<Vec<_>>()
        .join("\u{1f}")
}

/// The flags that link `platform`'s program, with the toolchain at `sysroot`. A Linux build
/// links with the rust-lld that toolchain ships, through cc as rustc links when it picks rust-lld
/// itself. rustc picks it for x86_64 Linux and not for arm64 Linux, where it links with GNU ld,
/// and the two linkers differ in what the programs then need of glibc: std references
/// `pidfd_spawnp` and `pidfd_getpid` (glibc 2.39) weakly, and runs without them where glibc has
/// none. rust-lld makes a version needed only by weak references a weak need, which an older
/// glibc's loader passes over; GNU ld makes it a hard need, and that loader refuses to start the
/// program.
fn link_flags(platform: &Platform, sysroot: &Path) -> Result<Vec<String>> {
    if !platform.target.ends_with("-linux-gnu") {
        return Ok(Vec::new());
    }
    // Where rustc looks for its own linker: the host's tools, and each platform is built on a
    // machine of its own target.
    let gcc_ld = sysroot
        .join("lib")
        .join("rustlib")
        .join(platform.target)
        .join("bin")
        .join("gcc-ld");
    let lld = gcc_ld.join("ld.lld");
    if !lld.is_file() {
        return Err(format!(
            "{} is not there: a Linux release links with the rust-lld its toolchain ships, and the toolchain at {} ships none",
            lld.display(),
            sysroot.display()
        ));
    }
    Ok(vec![
        "-Clink-arg=-fuse-ld=lld".to_owned(),
        format!("-Clink-arg=-B{}", gcc_ld.display()),
    ])
}

/// Builds the program for `platform`, on this machine.
/// The commit a release is built from: the checkout's own HEAD when it holds nothing else, or,
/// for a tree with no git metadata of its own (a release guest's), the commit its build is given
/// (`given`, [`commit::SOURCE_COMMIT`]); a given commit the checkout is not is refused. A
/// release says it was built from that commit, in `--version` and `--build-info`.
pub fn source_commit(repo: &Path, given: Option<String>) -> Result<String> {
    let stamp = commit::of(repo, given.as_deref())?.stamp;
    if let Some(named) = commit::named(&stamp) {
        return Ok(named.to_string());
    }
    Err(if stamp == commit::UNKNOWN {
        format!(
            "{} has no git metadata of its own, and {} names no commit: a release says the commit it \
             is built from",
            repo.display(),
            commit::SOURCE_COMMIT
        )
    } else {
        format!(
            "{} is {}: it holds changes no commit has, and a release is built from exactly a commit",
            repo.display(),
            stamp
        )
    })
}

/// Builds the program for `platform` in its release profile, given `commit`, which it names.
pub fn build(repo: &Path, platform: &Platform, commit: &str) -> Result<Built> {
    let meta = metadata(repo, true)?;
    let target_dir = PathBuf::from(
        meta["target_directory"]
            .as_str()
            .ok_or("cargo metadata names no target directory")?,
    );
    let sysroot = PathBuf::from(
        String::from_utf8_lossy(&run(Command::new("rustc").args(["--print", "sysroot"]))?).trim(),
    );
    let link = link_flags(platform, &sysroot)?;
    let mut pairs: Vec<(PathBuf, &str)> = Vec::new();
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    if let Some(home) = home.map(PathBuf::from).filter(|h| h.parent().is_some()) {
        pairs.push((home, "/home"));
    }
    if let Some(home) = cargo_home(&meta) {
        pairs.push((home, "/cargo"));
    }
    pairs.extend([
        (repo.to_path_buf(), "/boxmux"),
        (target_dir, "/build"),
        (sysroot, "/rustc"),
    ]);

    let rustflags: Vec<String> = std::iter::once(remaps(&pairs)).chain(link).collect();

    let mut cmd = Command::new("cargo");
    cmd.current_dir(repo)
        .env("CARGO_ENCODED_RUSTFLAGS", rustflags.join("\u{1f}"))
        .env(commit::SOURCE_COMMIT, commit)
        .args([
            "build",
            "--locked",
            "--release",
            "--target",
            platform.target,
            "-p",
            PROGRAM,
            "--bin",
            PROGRAM,
            "--message-format=json-render-diagnostics",
        ]);
    if let Some(floor) = platform.macos_deployment_target {
        cmd.env("MACOSX_DEPLOYMENT_TARGET", floor);
    }
    let shown = format!("{:?}", cmd);
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("cannot run {}: {}", shown, e))?;
    let stdout = child.stdout.take().expect("piped");
    let mut program = None;
    for line in std::io::BufReader::new(stdout).lines() {
        let line = line.map_err(|e| format!("reading cargo's messages: {}", e))?;
        if let Some(path) = executable(&line)? {
            program = Some(path);
        }
    }
    let status = child
        .wait()
        .map_err(|e| format!("waiting for {}: {}", shown, e))?;
    if !status.success() {
        return Err(format!("{} failed ({})", shown, status));
    }
    let program = program.ok_or_else(|| {
        format!(
            "cargo built no {}: its messages name no such executable",
            PROGRAM
        )
    })?;
    Ok(Built {
        program,
        machine_paths: pairs.into_iter().map(|(from, _)| from).collect(),
    })
}

/// The program a line of cargo's messages says was built, if it is [`PROGRAM`].
fn executable(line: &str) -> Result<Option<PathBuf>> {
    if !line.starts_with('{') {
        return Ok(None);
    }
    let message: serde_json::Value = serde_json::from_str(line)
        .map_err(|e| format!("cargo wrote a message that is not JSON ({}): {}", e, line))?;
    let is_bin = message["target"]["kind"]
        .as_array()
        .is_some_and(|k| k.iter().any(|k| k == "bin"));
    if message["reason"] != "compiler-artifact" || !is_bin || message["target"]["name"] != PROGRAM {
        return Ok(None);
    }
    let path = message["executable"]
        .as_str()
        .ok_or_else(|| format!("cargo built {} and names no executable for it", PROGRAM))?;
    Ok(Some(PathBuf::from(path)))
}

/// What a release of `version` built from `commit` on the release line `line` (as the build
/// bakes it: registry, channel, environment, roots, charter roots) answers to `--build-info`.
pub fn expected_build_info(version: &str, commit: &str, line: &str) -> serde_json::Value {
    let parts: Vec<&str> = line.split(' ').collect();
    serde_json::json!({
        "program": PROGRAM,
        "version": version,
        "commit": commit,
        "release": {"channel": parts[1], "registry": parts[0], "environment": parts[2]},
    })
}

/// Holds the program to what a release is: it carries none of the build machine's paths,
/// carries the release line it was given, says it is this version built from `commit` when run
/// on a machine that knows nothing of BoxMux, and says so in `--build-info`.
pub fn check(built: &Built, version: &str, line: &str, commit: &str) -> Result<()> {
    let path = &built.program;
    let bytes =
        std::fs::read(path).map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
    if let Some(found) = carried(&bytes, &built.machine_paths) {
        return Err(format!(
            "{} carries the build machine's path {}: it was built without its paths remapped",
            path.display(),
            found.display()
        ));
    }
    if !bytes.windows(line.len()).any(|w| w == line.as_bytes()) {
        return Err(format!(
            "{} was built without the release line it was given ({})",
            path.display(),
            line
        ));
    }
    let said = says(path, "--version")?;
    let expected = format!("{} {} commit {}", PROGRAM, version, commit);
    if said != expected {
        return Err(format!(
            "{} says {:?}, and the release is {}",
            path.display(),
            said,
            expected
        ));
    }
    let answered = says(path, "--build-info")?;
    let info: serde_json::Value = serde_json::from_str(&answered).map_err(|e| {
        format!(
            "{} --build-info printed {:?}, not JSON: {}",
            path.display(),
            answered,
            e
        )
    })?;
    let expected = expected_build_info(version, commit, line);
    if info != expected {
        return Err(format!(
            "{} --build-info says {}, and the release is {}",
            path.display(),
            info,
            expected
        ));
    }
    Ok(())
}

/// The first of `paths`, followed by a separator, that `bytes` contains.
fn carried<'a>(bytes: &[u8], paths: &'a [PathBuf]) -> Option<&'a PathBuf> {
    paths.iter().find(|path| {
        let needle = format!("{}{}", path.display(), std::path::MAIN_SEPARATOR);
        bytes.windows(needle.len()).any(|w| w == needle.as_bytes())
    })
}

/// The first line `<program> <argument>` prints, run with nothing of this machine's
/// environment but its system's path.
fn says(program: &Path, argument: &str) -> Result<String> {
    let mut cmd = Command::new(program);
    cmd.arg(argument).env_clear();
    for kept in ["PATH", "SystemRoot"] {
        if let Some(value) = std::env::var_os(kept) {
            cmd.env(kept, value);
        }
    }
    let out = run(&mut cmd)?;
    Ok(String::from_utf8_lossy(&out)
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or_default()
        .trim()
        .to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_programs_executable_is_taken_from_cargos_messages() {
        let artifact = |name: &str, kind: &str, exe: &str| {
            serde_json::json!({
                "reason": "compiler-artifact",
                "target": { "name": name, "kind": [kind] },
                "executable": exe,
            })
            .to_string()
        };
        assert_eq!(
            executable(&artifact("boxmux", "bin", "/b/boxmux")).unwrap(),
            Some(PathBuf::from("/b/boxmux"))
        );
        assert_eq!(
            executable(&artifact("boxmux", "lib", "/b/libboxmux.rlib")).unwrap(),
            None
        );
        assert_eq!(
            executable(&artifact("boxmux-dist", "bin", "/b/boxmux-dist")).unwrap(),
            None
        );
        assert_eq!(
            executable(r#"{"reason":"build-finished","success":true}"#).unwrap(),
            None
        );
        assert_eq!(executable("   Compiling boxmux v1.0.0").unwrap(), None);
        let none = serde_json::json!({
            "reason": "compiler-artifact",
            "target": { "name": "boxmux", "kind": ["bin"] },
            "executable": null,
        });
        assert!(executable(&none.to_string())
            .unwrap_err()
            .contains("names no executable"));
    }

    #[test]
    fn a_program_carrying_a_build_machine_path_is_caught() {
        let paths = [
            PathBuf::from("/home/someone"),
            PathBuf::from("/home/someone/ws/boxmux"),
        ];
        let program = b"\x7fELF...panicked at /home/someone/ws/boxmux/src/lib.rs:12...";
        assert_eq!(carried(program, &paths), Some(&paths[0]));
        assert_eq!(
            carried(
                b"panicked at /boxmux/src/lib.rs:12 /cargo/registry/x",
                &paths
            ),
            None
        );
        assert_eq!(carried(b"/home/someoneelse/x", &paths), None);
    }

    #[test]
    fn remapping_lists_the_most_specific_path_last() {
        let flags = remaps(&[
            (PathBuf::from("/home/u"), "/home"),
            (PathBuf::from("/home/u/repo"), "/boxmux"),
        ]);
        assert_eq!(
            flags,
            "--remap-path-prefix=/home/u=/home\u{1f}--remap-path-prefix=/home/u/repo=/boxmux"
        );
    }

    #[test]
    fn cargos_home_is_read_from_the_graph() {
        let meta = serde_json::json!({ "packages": [
            { "manifest_path": "/w/boxmux/Cargo.toml" },
            { "manifest_path": "/h/.qrust/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tar-0.4.46/Cargo.toml" },
        ]});
        assert_eq!(cargo_home(&meta), Some(PathBuf::from("/h/.qrust/cargo")));
    }

    #[test]
    fn a_package_with_another_version_than_version_txt_is_refused() {
        let meta =
            |v: &str| serde_json::json!({ "packages": [{ "name": "boxmux", "version": v }] });
        assert!(package_agrees(&meta("1.2.3"), "1.2.3").is_ok());
        assert_eq!(
            package_agrees(&meta("1.2.2"), "1.2.3").unwrap_err(),
            "version.txt says 1.2.3 and the package boxmux says 1.2.2: a release has one version"
        );
    }

    /// The repository's own version.txt is the version its package carries.
    #[test]
    fn the_repositorys_version_is_its_packages() {
        let repo = crate::repository().unwrap();
        let written = std::fs::read_to_string(repo.join("version.txt")).unwrap();
        assert_eq!(version(&repo).unwrap(), written.trim());
    }

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    /// A stand-in program that carries `line` in its bytes, as a released boxmux does, and says
    /// `version` for --version and `info` for --build-info.
    #[cfg(unix)]
    fn program(dir: &Path, line: &str, version: &str, info: &str) -> Built {
        use std::os::unix::fs::PermissionsExt;
        let program = dir.join("boxmux");
        std::fs::write(
            &program,
            format!(
                "#!/bin/sh\n# {}\n[ \"$1\" = --build-info ] && {{ printf '%s\\n' '{}'; exit 0; }}\nprintf '%s\\n' '{}'\n",
                line, info, version
            ),
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        Built {
            program,
            machine_paths: vec![],
        }
    }

    /// What a release of 1.2.3 from COMMIT on `line` answers to --build-info.
    fn info(line: &str) -> String {
        expected_build_info("1.2.3", COMMIT, line).to_string()
    }

    /// A program is held to the release line it was given, the version it says and the commit it
    /// names, in its --version and its --build-info alike.
    #[cfg(unix)]
    #[test]
    fn a_program_is_held_to_its_line_its_version_and_its_commit() {
        let dir = tempfile::tempdir().unwrap();
        let line = "https://r.example release prod a,b,c d,e,f";
        let said = format!("boxmux 1.2.3 commit {}", COMMIT);
        let built = program(dir.path(), line, &said, &info(line));
        assert!(check(&built, "1.2.3", line, COMMIT).is_ok());
        assert_eq!(
            check(&built, "1.2.4", line, COMMIT).unwrap_err(),
            format!(
                "{} says {:?}, and the release is boxmux 1.2.4 commit {}",
                built.program.display(),
                said,
                COMMIT
            )
        );
        let other = "https://r.example nightly prod a,b,c d,e,f";
        assert_eq!(
            check(&built, "1.2.3", other, COMMIT).unwrap_err(),
            format!(
                "{} was built without the release line it was given ({})",
                built.program.display(),
                other
            )
        );

        // A program that names no commit, or another, is no release of COMMIT.
        let unknown = program(
            dir.path(),
            line,
            "boxmux 1.2.3 commit unknown (built without git metadata)",
            &info(line),
        );
        let error = check(&unknown, "1.2.3", line, COMMIT).unwrap_err();
        assert!(error.contains("commit unknown"), "{}", error);
        let elsewhere = expected_build_info("1.2.3", &"f".repeat(40), line).to_string();
        let error = check(
            &program(dir.path(), line, &said, &elsewhere),
            "1.2.3",
            line,
            COMMIT,
        )
        .unwrap_err();
        assert!(
            error.contains("--build-info") && error.contains(&"f".repeat(40)),
            "{}",
            error
        );
    }

    #[test]
    fn a_release_says_what_it_is_in_the_shape_every_published_program_does() {
        assert_eq!(
            expected_build_info(
                "1.2.3",
                COMMIT,
                "https://r.example nightly staging a,b,c d,e,f"
            ),
            serde_json::json!({
                "program": "boxmux",
                "version": "1.2.3",
                "commit": COMMIT,
                "release": {"channel": "nightly", "registry": "https://r.example", "environment": "staging"},
            })
        );
    }

    /// Runs git in `dir` with nothing of the machine's configuration.
    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", dir.join(".no-global-config"))
            .output()
            .unwrap();
        assert!(out.status.success(), "git {:?}: {:?}", args, out);
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    /// A release is built from exactly a commit: its checkout's own, clean, or the one its build
    /// is given (BOXMUX_SOURCE_COMMIT) for a tree with no git metadata of its own, as a release
    /// guest's is; never none, and never a commit the checkout is not.
    #[test]
    fn a_release_is_built_from_exactly_a_commit() {
        let plain = tempfile::tempdir().unwrap();
        assert_eq!(
            source_commit(plain.path(), Some(COMMIT.to_string())).unwrap(),
            COMMIT
        );
        let error = source_commit(plain.path(), None).unwrap_err();
        assert!(
            error.contains("no git metadata") && error.contains("BOXMUX_SOURCE_COMMIT"),
            "{}",
            error
        );

        let repo = tempfile::tempdir().unwrap();
        git(repo.path(), &["init", "-q"]);
        std::fs::write(repo.path().join("tracked"), "one").unwrap();
        git(repo.path(), &["add", "tracked"]);
        git(repo.path(), &["commit", "-q", "-m", "one"]);
        let head = git(repo.path(), &["rev-parse", "HEAD"]);
        assert_eq!(source_commit(repo.path(), None).unwrap(), head);
        assert_eq!(
            source_commit(repo.path(), Some(head.clone())).unwrap(),
            head
        );
        let error = source_commit(repo.path(), Some(COMMIT.to_string())).unwrap_err();
        assert!(error.contains(COMMIT) && error.contains(&head), "{}", error);
        std::fs::write(repo.path().join("new"), "").unwrap();
        let error = source_commit(repo.path(), None).unwrap_err();
        assert!(
            error.contains(&format!("{}-dirty", head)) && error.contains("exactly a commit"),
            "{}",
            error
        );
    }

    /// The program `name` on `PATH`, which a test needs for `why`. Its absence fails the test,
    /// naming the program: a test that needs one never passes or skips without it.
    #[cfg(target_os = "linux")]
    fn needed(name: &str, why: &str) -> PathBuf {
        let path = std::env::var_os("PATH").unwrap_or_default();
        std::env::split_paths(&path)
            .map(|dir| dir.join(name))
            .find(|candidate| candidate.is_file())
            .unwrap_or_else(|| {
                panic!(
                    "this test needs `{}` on PATH, {}, and PATH ({}) holds none",
                    name,
                    why,
                    PathBuf::from(&path).display()
                )
            })
    }

    /// The version needs of the ELF program at `path`, as `readelf` reads them: each version of a
    /// library the program needs, and whether that need is weak.
    #[cfg(target_os = "linux")]
    fn version_needs(readelf: &Path, path: &Path) -> Vec<(String, String, bool)> {
        let out = run(Command::new(readelf)
            .args(["--version-info", "--wide"])
            .arg(path))
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        let section = text
            .split("Version needs section")
            .nth(1)
            .unwrap_or_else(|| panic!("{} has no version needs:\n{}", path.display(), text));
        let mut file = String::new();
        let mut needs = Vec::new();
        for line in section.lines().skip(1) {
            if line.trim().is_empty() {
                break;
            }
            let field = |name: &str| {
                line.split(name)
                    .nth(1)
                    .and_then(|rest| rest.split_whitespace().next())
                    .map(str::to_owned)
            };
            if let Some(f) = field("File: ") {
                file = f;
            } else if let (Some(name), Some(flags)) = (field("Name: "), field("Flags: ")) {
                needs.push((
                    file.clone(),
                    name,
                    flags.split('|').any(|f| f.trim() == "WEAK"),
                ));
            }
        }
        needs
    }

    /// A Linux release's program needs a library's newer symbol version weakly where it references
    /// it weakly, and starts on an older copy of the library without it, linked as rustc links on
    /// an arm64 build machine.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_linux_release_needs_weakly_referenced_symbol_versions_weakly() {
        let cc = needed(
            "cc",
            "to build a library with two symbol versions and an object that references them",
        );
        let readelf = needed(
            "readelf",
            "to read which symbol versions the probe needs, and how",
        );
        let here =
            boxmux_lib::upgrade::release::platform().expect("the tests run on a released platform");
        let platform = crate::platform::named(here).unwrap();
        let sysroot = PathBuf::from(
            String::from_utf8_lossy(
                &run(Command::new("rustc").args(["--print", "sysroot"])).unwrap(),
            )
            .trim(),
        );
        let dir = tempfile::tempdir().unwrap();
        let write = |name: &str, text: &str| {
            let path = dir.path().join(name);
            std::fs::write(&path, text).unwrap();
            path
        };

        // std references glibc's pidfd_spawnp and pidfd_getpid (2.39) weakly, newer than the glibc
        // a release starts on. A library of the test's own stands for glibc, so the test holds on
        // any machine whatever its glibc: the newer copy defines probe_old at PROBE_1 and probe_new
        // at PROBE_2, the older copy probe_old alone, as an older glibc lacks 2.39's symbols.
        let library = |name: &str, source: &str, script: &str| {
            let folder = dir.path().join(name);
            std::fs::create_dir(&folder).unwrap();
            let source = write(&format!("{}.c", name), source);
            let script = write(&format!("{}.map", name), script);
            run(Command::new(&cc)
                .args(["-shared", "-fPIC", "-Wl,-soname,libprobe.so", "-o"])
                .arg(folder.join("libprobe.so"))
                .arg(&source)
                .arg(format!("-Wl,--version-script={}", script.display())))
            .unwrap();
            folder
        };
        let newer = library(
            "newer",
            "int probe_old(void) { return 1; }\nint probe_new(void) { return 2; }\n",
            "PROBE_1 { global: probe_old; local: *; };\nPROBE_2 { global: probe_new; } PROBE_1;\n",
        );
        let older = library(
            "older",
            "int probe_old(void) { return 1; }\n",
            "PROBE_1 { global: probe_old; local: *; };\n",
        );
        // As std references glibc: one symbol outright, the newer one weakly, used only when there.
        let caller = write(
            "caller.c",
            "extern int probe_old(void);\nextern int probe_new(void) __attribute__((weak));\n\
             int probe_call(void) { return probe_old() * 10 + (probe_new ? probe_new() : 0); }\n",
        );
        let object = dir.path().join("caller.o");
        run(Command::new(&cc)
            .args(["-c", "-fPIC", "-o"])
            .arg(&object)
            .arg(&caller))
        .unwrap();

        let source = write(
            "probe.rs",
            "extern \"C\" {\n    fn probe_call() -> i32;\n}\n\
             fn main() {\n    println!(\"{}\", unsafe { probe_call() });\n}\n",
        );
        let probe = dir.path().join("probe");
        let mut rustc = Command::new("rustc");
        rustc
            .args(["--edition", "2021", "-O", "--target", platform.target])
            .arg(&source)
            .arg("-o")
            .arg(&probe);
        // How rustc links an arm64 Linux program unless told otherwise, on any machine: through cc
        // and GNU ld. rustc for x86_64 Linux links with rust-lld by default.
        rustc.args(["-C", "linker-features=-lld"]);
        rustc.args(link_flags(platform, &sysroot).unwrap());
        rustc
            .arg(format!("-Clink-arg={}", object.display()))
            .arg(format!("-Clink-arg=-L{}", newer.display()))
            .arg("-Clink-arg=-lprobe");
        run(&mut rustc).unwrap();

        let needs = version_needs(&readelf, &probe);
        let need = |version: &str| {
            needs
                .iter()
                .find(|(file, name, _)| file == "libprobe.so" && name == version)
                .unwrap_or_else(|| {
                    panic!("the probe needs no {} of libprobe.so: {:?}", version, needs)
                })
        };
        assert!(
            !need("PROBE_1").2,
            "the probe needs PROBE_1, which it references outright, only weakly: {:?}",
            needs
        );
        assert!(
            need("PROBE_2").2,
            "the probe needs PROBE_2 outright, which an older library refuses to start, though it references that version weakly alone: {:?}",
            needs
        );

        let started = |library: &Path| {
            let out = Command::new(&probe)
                .env("LD_LIBRARY_PATH", library)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "the probe did not start with {}: {}\n{}",
                library.display(),
                out.status,
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8(out.stdout).unwrap()
        };
        assert_eq!(
            started(&newer),
            "12\n",
            "with the newer library, the probe calls the newer symbol"
        );
        assert_eq!(
            started(&older),
            "10\n",
            "with the older library, the probe starts and finds the newer symbol absent"
        );

        let bare = dir.path().join("sysroot");
        let lld = bare
            .join("lib")
            .join("rustlib")
            .join(platform.target)
            .join("bin")
            .join("gcc-ld")
            .join("ld.lld");
        let e = link_flags(platform, &bare).unwrap_err();
        assert!(e.contains(&lld.display().to_string()), "{}", e);
    }
}
