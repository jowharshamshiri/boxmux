//! The oldest glibc a Linux release runs on: linking the program for it, and checking that it
//! asks for no newer one.
//!
//! A Linux program asks for the glibc it was linked against, not the one it was meant for: each
//! symbol it takes from the C library is bound, as it is linked, to the newest version of that
//! symbol the linked library defines, and the program needs that version. A symbol it references
//! weakly is bound so too: std references `pidfd_spawnp` and `pidfd_getpid` (glibc 2.39) weakly,
//! and uses them only where the running glibc has them, yet linked against glibc 2.39 or newer the
//! program needs `GLIBC_2.39`, weakly. The dynamic loader of an older glibc refuses to start a
//! program that needs a version it lacks, and starts one whose need of it is weak, but writes on
//! standard error, each time it starts it, that the version was not found
//! (`weak version 'GLIBC_2.39' not found`): a line in the output of every run, which a program
//! reading BoxMux's output reads as BoxMux's.
//!
//! So a Linux release is linked by zig for the glibc of its floor (`x86_64-linux-gnu.2.34`),
//! against stand-ins of glibc's libraries that define only the symbol versions that glibc has: a
//! symbol it has is bound to a version no newer than the floor, a weak reference to one it has not
//! is left unversioned, which the loader binds to the running glibc's own when it has one, and any
//! other reference to one it has not fails the link, naming the symbol. zig links its own unwinder
//! in place of `libgcc_s`. The C BoxMux builds from source (ring's) is compiled by the machine's
//! own compiler, as before, and linked so.
//!
//! What the loader checks is the version needs of the program (`.gnu.version_r`): for each
//! library, the versions the program asks for. Every `GLIBC_*` need, weak or not, must be no newer
//! than the floor; a `GLIBC_*` name that is not a release of glibc (`GLIBC_PRIVATE`) is refused,
//! as a need no floor covers.

use crate::Result;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A glibc release, as `2.34` or `2.2.5`, compared number by number.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Release(Vec<u32>);

impl Release {
    pub fn parse(text: &str) -> Option<Release> {
        let numbers: Option<Vec<u32>> = text
            .split('.')
            .map(|n| {
                (!n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                    .then(|| n.parse().ok())
                    .flatten()
            })
            .collect();
        numbers.filter(|n| (2..=3).contains(&n.len())).map(Release)
    }
}

impl std::fmt::Display for Release {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let parts: Vec<String> = self.0.iter().map(u32::to_string).collect();
        f.write_str(&parts.join("."))
    }
}

/// The glibc release a `GLIBC_*` version name stands for: its number, or for the ABI marker
/// glibc names as a version, the release that introduced it. None for any other name.
fn release_of(name: &str) -> Option<Release> {
    match name.strip_prefix("GLIBC_")? {
        "ABI_DT_RELR" => Release::parse("2.36"),
        number => Release::parse(number),
    }
}

/// One version of a library that a program needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Need {
    pub library: String,
    pub version: String,
    /// Marked weak by the linker: the loader starts the program without it, and says so.
    pub weak: bool,
}

/// The version needs of the ELF program at `path`, as `readelf` reads them.
pub fn needs(path: &Path) -> Result<Vec<Need>> {
    let out = Command::new("readelf")
        .args(["--version-info", "--wide"])
        .arg(path)
        .output()
        .map_err(|e| {
            format!(
                "cannot run readelf, which reads the glibc versions {} needs: {}",
                path.display(),
                e
            )
        })?;
    if !out.status.success() {
        return Err(format!(
            "readelf --version-info {} failed ({}): {}",
            path.display(),
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(parse_needs(&String::from_utf8_lossy(&out.stdout)))
}

/// The needs in `readelf --version-info --wide`'s output: none when it has no version needs
/// section.
fn parse_needs(text: &str) -> Vec<Need> {
    let Some(section) = text.split("Version needs section").nth(1) else {
        return Vec::new();
    };
    let mut library = String::new();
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
        if let Some(file) = field("File: ") {
            library = file;
        } else if let (Some(version), Some(flags)) = (field("Name: "), field("Flags: ")) {
            needs.push(Need {
                library: library.clone(),
                version,
                weak: flags.split('|').any(|f| f.trim() == "WEAK"),
            });
        }
    }
    needs
}

/// The needs a machine with glibc `floor` does not meet: each `GLIBC_*` need newer than the floor,
/// weak or not, or that is no glibc release at all. Its loader refuses to start a program with a
/// hard one, and writes a line on standard error each time it starts one with a weak one.
pub fn above(needs: &[Need], floor: &Release) -> Vec<Need> {
    needs
        .iter()
        .filter(|n| n.version.starts_with("GLIBC_"))
        .filter(|n| release_of(&n.version).is_none_or(|r| r > *floor))
        .cloned()
        .collect()
}

/// Holds the program `name` at `path` to `floor`, naming every need above it.
pub fn check(name: &str, path: &Path, floor: &Release) -> Result<()> {
    let above = above(&needs(path)?, floor);
    if above.is_empty() {
        return Ok(());
    }
    let listed: Vec<String> = above
        .iter()
        .map(|n| {
            format!(
                "{} {}{}",
                n.library,
                n.version,
                if n.weak { " (weak)" } else { "" }
            )
        })
        .collect();
    Err(format!(
        "{} ({}) needs more than glibc {}, the oldest glibc a release runs on: {}; the dynamic \
         loader of a machine with glibc {} would refuse to start it for a need that is not weak, \
         and says on standard error, each time it starts it, that a weak one is not found",
        name,
        path.display(),
        floor,
        listed.join(", "),
        floor
    ))
}

/// The name of the linker zig is run as, which the build is given and finds on PATH, by a name
/// rustc infers no linker flavor from, so it calls it as it calls cc.
pub const LINKER: &str = "zig-glibc-linker";

/// The zig target of the Rust target `target` with glibc `floor`: `x86_64-linux-gnu.2.34` for
/// `x86_64-unknown-linux-gnu`.
pub fn zig_target(target: &str, floor: &Release) -> Result<String> {
    let arch = target
        .strip_suffix("-unknown-linux-gnu")
        .filter(|a| !a.is_empty() && !a.contains('-'))
        .ok_or_else(|| {
            format!(
                "{} is not a glibc Linux target, which zig links for a glibc floor",
                target
            )
        })?;
    Ok(format!("{}-linux-gnu.{}", arch, floor))
}

/// The zig on `path`, the value of PATH.
pub fn find_zig(path: &std::ffi::OsStr) -> Result<PathBuf> {
    std::env::split_paths(path)
        .map(|dir| dir.join("zig"))
        .find(|candidate| candidate.is_file())
        .ok_or_else(|| {
            format!(
                "a Linux release is linked by zig, for the glibc it runs on, and PATH ({}) holds \
                 no zig",
                PathBuf::from(path).display()
            )
        })
}

/// A shell word that is `text` exactly.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// Makes the file at `path` a program its owner and everyone else may run.
#[cfg(unix)]
fn executable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
        .map_err(|e| format!("cannot make {} executable: {}", path.display(), e))
}

/// A glibc floor is linked for on Linux alone: no other machine runs zig's linker as a shell
/// script.
#[cfg(not(unix))]
fn executable(path: &Path) -> Result<()> {
    Err(format!(
        "{} cannot be run as a program here: a release is linked for a glibc on Linux alone",
        path.display()
    ))
}

/// zig, set up to link for one glibc: the program the build runs as its linker.
///
/// It and zig's cache are made in a temporary folder of their own, outside the build folder, which
/// is removed when this is dropped: zig keeps, beside each library it links and caches (the
/// stand-ins of glibc's libraries), a symbolic link named `lld.id`, and a release machine's build
/// folder is kept in a cache that takes no link. zig builds its stand-ins again for each release.
pub struct Zig {
    /// The folder zig is in, which holds its libraries.
    pub home: PathBuf,
    /// The folder of the linker, which the build finds on PATH by its name ([`LINKER`]).
    pub bin: PathBuf,
    /// Where zig keeps what it builds for itself (the stand-in libraries, its unwinder).
    pub cache: PathBuf,
    /// The temporary folder `bin` and `cache` are in, removed with this.
    folder: tempfile::TempDir,
}

impl Zig {
    /// Writes the linker into the `bin` of a temporary folder of its own, in the system's folder
    /// for temporary files (`TMPDIR`), for the zig at `zig` and the zig target `target`. It runs
    /// `zig cc` for the target with the arguments rustc gives it, less `-Wl,-O1`, an optimization
    /// level zig's linker warns that it ignores.
    pub fn prepare(zig: &Path, target: &str) -> Result<Zig> {
        let home = zig
            .canonicalize()
            .map_err(|e| format!("cannot resolve {}: {}", zig.display(), e))?
            .parent()
            .ok_or_else(|| format!("{} is in no folder", zig.display()))?
            .to_path_buf();
        let folder = tempfile::Builder::new()
            .prefix("boxmux-dist-zig-")
            .tempdir()
            .map_err(|e| {
                format!(
                    "cannot make a temporary folder in {} for zig's linker and cache: {}",
                    std::env::temp_dir().display(),
                    e
                )
            })?;
        let cache = folder.path().join("cache");
        let bin = folder.path().join("bin");
        std::fs::create_dir_all(&bin)
            .map_err(|e| format!("cannot create {}: {}", bin.display(), e))?;
        let linker = bin.join(LINKER);
        let script = format!(
            "#!/bin/sh\n\
             # Written by boxmux-dist: zig cc for {target}, as the linker.\n\
             for arg do\n\
             \x20   shift\n\
             \x20   case $arg in\n\
             \x20       -Wl,-O1) continue ;;\n\
             \x20   esac\n\
             \x20   set -- \"$@\" \"$arg\"\n\
             done\n\
             exec {zig} cc -target {target} \"$@\"\n",
            target = target,
            zig = quoted(&home.join("zig").display().to_string()),
        );
        std::fs::write(&linker, script)
            .map_err(|e| format!("cannot write {}: {}", linker.display(), e))?;
        executable(&linker)?;
        Ok(Zig {
            home,
            bin,
            cache,
            folder,
        })
    }

    /// The temporary folder the linker and zig's cache are in, which no program may carry the
    /// path of: it is gone once the build ends.
    pub fn folder(&self) -> &Path {
        self.folder.path()
    }

    /// The flags rustc links with through this linker: none of its own linker's (`-fuse-ld=lld`
    /// and the folder rustc ships it in), which rustc gives cc for x86_64 Linux unless told not
    /// to, as zig links with its own.
    pub fn rustflags(&self) -> Vec<String> {
        vec!["-Clinker-features=-lld".to_owned()]
    }

    /// Has `cmd`, a cargo build for the Rust target `target` run with `path` as its PATH, link
    /// with this linker, found on PATH by name. A library a build script finds with pkg-config,
    /// as the system's own, is named with the folder pkg-config found it in: zig's linker, linking
    /// for a glibc other than the machine's, searches none of the machine's folders it is not
    /// given.
    pub fn apply(&self, cmd: &mut Command, target: &str, path: &std::ffi::OsStr) -> Result<()> {
        let path = std::env::join_paths(
            std::iter::once(self.bin.clone()).chain(std::env::split_paths(path)),
        )
        .map_err(|e| format!("cannot put {} on PATH: {}", self.bin.display(), e))?;
        cmd.env("PATH", path)
            .env(
                format!(
                    "CARGO_TARGET_{}_LINKER",
                    target.replace('-', "_").to_uppercase()
                ),
                LINKER,
            )
            .env("PKG_CONFIG_ALLOW_SYSTEM_LIBS", "1")
            .env("ZIG_GLOBAL_CACHE_DIR", &self.cache)
            .env("ZIG_LOCAL_CACHE_DIR", &self.cache);
        Ok(())
    }

    /// What `zig version` says.
    pub fn version(&self) -> Result<String> {
        let zig = self.home.join("zig");
        let out = Command::new(&zig)
            .arg("version")
            .output()
            .map_err(|e| format!("cannot run {}: {}", zig.display(), e))?;
        if !out.status.success() {
            return Err(format!("{} version failed ({})", zig.display(), out.status));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn need(library: &str, version: &str, weak: bool) -> Need {
        Need {
            library: library.into(),
            version: version.into(),
            weak,
        }
    }

    #[test]
    fn glibc_releases_compare_number_by_number() {
        let r = |t: &str| Release::parse(t).unwrap();
        assert!(r("2.4") < r("2.34"));
        assert!(r("2.2.5") < r("2.3"));
        assert!(r("2.35") > r("2.34"));
        assert_eq!(r("2.34").to_string(), "2.34");
        for bad in ["2", "2.", "2.x", "2.3.4.5", "", "v2.34"] {
            assert_eq!(Release::parse(bad), None, "{:?}", bad);
        }
    }

    #[test]
    fn readelfs_version_needs_are_read_with_their_library_and_weakness() {
        let text = "\
Version symbols section '.gnu.version' contains 3 entries:
 Addr: 0x0000000000000500  Offset: 0x000500  Link: 6 (.dynsym)
  000:   0 (*local*)       2 (GLIBC_2.2.5)   3 (GLIBC_2.34)

Version needs section '.gnu.version_r' contains 2 entries:
 Addr: 0x0000000000000520  Offset: 0x000520  Link: 7 (.dynstr)
  000000: Version: 1  File: libm.so.6  Cnt: 1
  0x0010:   Name: GLIBC_2.43  Flags: none  Version: 4
  0x0020: Version: 1  File: libc.so.6  Cnt: 2
  0x0030:   Name: GLIBC_2.39  Flags: WEAK  Version: 5
  0x0040:   Name: GLIBC_2.2.5  Flags: none  Version: 2
";
        assert_eq!(
            parse_needs(text),
            vec![
                need("libm.so.6", "GLIBC_2.43", false),
                need("libc.so.6", "GLIBC_2.39", true),
                need("libc.so.6", "GLIBC_2.2.5", false),
            ]
        );
        assert_eq!(
            parse_needs("There are no version information sections.\n"),
            vec![]
        );
    }

    /// The needs of boxmux 0.315.1264's Linux release, linked with rust-lld against the release
    /// guest's glibc 2.43: a weak need of GLIBC_2.39, for std's weak references to `pidfd_spawnp`
    /// and `pidfd_getpid`, which glibc 2.34's loader wrote a line on standard error about each time
    /// it started the program. Every need newer than the floor is refused, weak or not, as is a
    /// `GLIBC_*` name that is no release.
    #[test]
    fn every_glibc_need_newer_than_the_floor_weak_or_not_stops_a_release() {
        let floor = Release::parse("2.34").unwrap();
        let needs = [
            need("libgcc_s.so.1", "GCC_3.0", false),
            need("libc.so.6", "GLIBC_2.2.5", false),
            need("libc.so.6", "GLIBC_2.18", true),
            need("libc.so.6", "GLIBC_2.30", true),
            need("libc.so.6", "GLIBC_2.34", false),
            need("libc.so.6", "GLIBC_2.39", true),
            need("libm.so.6", "GLIBC_2.35", false),
            need("libxkbcommon.so.0", "V_0.5.0", false),
            need("libc.so.6", "GLIBC_PRIVATE", false),
            need("libc.so.6", "GLIBC_ABI_DT_RELR", false),
        ];
        assert_eq!(
            above(&needs, &floor),
            vec![
                need("libc.so.6", "GLIBC_2.39", true),
                need("libm.so.6", "GLIBC_2.35", false),
                need("libc.so.6", "GLIBC_PRIVATE", false),
                need("libc.so.6", "GLIBC_ABI_DT_RELR", false),
            ]
        );
        assert_eq!(
            above(&needs, &Release::parse("2.39").unwrap()),
            vec![need("libc.so.6", "GLIBC_PRIVATE", false)]
        );
    }

    #[test]
    fn zig_targets_name_the_glibc() {
        let floor = Release::parse("2.34").unwrap();
        assert_eq!(
            zig_target("x86_64-unknown-linux-gnu", &floor).unwrap(),
            "x86_64-linux-gnu.2.34"
        );
        assert!(zig_target("x86_64-unknown-linux-musl", &floor).is_err());
        assert!(zig_target("aarch64-apple-darwin", &floor).is_err());
    }

    #[test]
    fn a_missing_zig_is_named_with_the_path_searched() {
        let dir = tempfile::tempdir().unwrap();
        let e = find_zig(dir.path().as_os_str()).unwrap_err();
        assert!(
            e.contains("holds no zig") && e.contains(&dir.path().display().to_string()),
            "{}",
            e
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

    #[cfg(target_os = "linux")]
    fn run(cmd: &mut Command) -> String {
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "{:?} failed ({}): {}",
            cmd,
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    /// The check names each need of a newer glibc in a real program, weak or not. A library of
    /// the test's own stands for glibc, so the test holds on any machine whatever its glibc: it
    /// defines one symbol at GLIBC_2.30 and one at GLIBC_2.40.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_program_needing_a_newer_glibc_even_weakly_is_refused_naming_the_version() {
        let cc = needed("cc", "to build a stand-in glibc and programs that need it");
        needed("readelf", "to read which versions the programs need");
        let dir = tempfile::tempdir().unwrap();
        let write = |name: &str, text: &str| {
            let path = dir.path().join(name);
            std::fs::write(&path, text).unwrap();
            path
        };
        let source = write(
            "lib.c",
            "int old_one(void) { return 1; }\nint new_one(void) { return 2; }\n",
        );
        let script = write(
            "lib.map",
            "GLIBC_2.30 { global: old_one; local: *; };\n\
             GLIBC_2.40 { global: new_one; } GLIBC_2.30;\n",
        );
        let library = dir.path().join("libstandin.so");
        run(Command::new(&cc)
            .args(["-shared", "-fPIC", "-Wl,-soname,libstandin.so", "-o"])
            .arg(&library)
            .arg(&source)
            .arg(format!("-Wl,--version-script={}", script.display())));
        let program = |name: &str, calls: &str| {
            let source = write(&format!("{}.c", name), calls);
            let program = dir.path().join(name);
            run(Command::new(&cc)
                .arg("-o")
                .arg(&program)
                .arg(&source)
                .arg(format!("-L{}", dir.path().display()))
                .arg("-lstandin"));
            program
        };
        let floor = Release::parse("2.34").unwrap();

        let newer = program(
            "newer",
            "int old_one(void); int new_one(void);\n\
             int main(void) { return old_one() + new_one(); }\n",
        );
        let e = check("newer", &newer, &floor).unwrap_err();
        assert!(e.contains("libstandin.so GLIBC_2.40;"), "{}", e);
        assert!(
            !e.contains("GLIBC_2.30") && e.contains("needs more than glibc 2.34"),
            "{}",
            e
        );

        // As std references pidfd_spawnp: weakly, used only where the library has it. The linker
        // marks the need it makes weak (rust-lld) or not (GNU ld), and either is refused.
        let weakly = program(
            "weakly",
            "int old_one(void); int new_one(void) __attribute__((weak));\n\
             int main(void) { return old_one() + (new_one ? new_one() : 0); }\n",
        );
        let e = check("weakly", &weakly, &floor).unwrap_err();
        assert!(e.contains("libstandin.so GLIBC_2.40"), "{}", e);

        let older = program(
            "older",
            "int old_one(void);\nint main(void) { return old_one(); }\n",
        );
        check("older", &older, &floor).unwrap();
        assert!(needs(&older)
            .unwrap()
            .iter()
            .any(|n| n.version == "GLIBC_2.30"));
    }
}
