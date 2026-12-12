//! The platforms BoxMux is released for, under the release registry's names, which are the
//! updater's own (`boxmux_lib::upgrade::release`).

use crate::Result;
use boxmux_lib::upgrade::release;

#[derive(Debug)]
pub struct Platform {
    /// The release registry's name for it.
    pub id: &'static str,
    /// The Rust target the program is built for, on a machine of that target.
    pub target: &'static str,
    /// The oldest macOS the program runs on.
    pub macos_deployment_target: Option<&'static str>,
    /// The oldest glibc the program runs on, on Linux: it is linked for that glibc, and needs no
    /// newer version of it (`glibc`).
    pub glibc: Option<&'static str>,
}

impl Platform {
    /// The program's name in the archive.
    pub fn program(&self) -> &'static str {
        release::program_name(self.id)
    }
}

pub const PLATFORMS: &[Platform] = &[
    Platform {
        id: "linux-x86_64",
        target: "x86_64-unknown-linux-gnu",
        macos_deployment_target: None,
        glibc: Some("2.34"),
    },
    Platform {
        id: "darwin-arm64",
        target: "aarch64-apple-darwin",
        macos_deployment_target: Some("12.0"),
        glibc: None,
    },
    Platform {
        id: "windows-x86_64",
        target: "x86_64-pc-windows-msvc",
        macos_deployment_target: None,
        glibc: None,
    },
];

pub fn named(id: &str) -> Result<&'static Platform> {
    PLATFORMS.iter().find(|p| p.id == id).ok_or_else(|| {
        let known: Vec<&str> = PLATFORMS.iter().map(|p| p.id).collect();
        format!(
            "{} is not a platform BoxMux is released for (platforms: {})",
            id,
            known.join(", ")
        )
    })
}

/// Refuses a platform this machine is not: each is built natively, on the platform the
/// updater it carries will run on.
pub fn built_here(platform: &Platform) -> Result<()> {
    match release::platform() {
        Some(here) if here == platform.id => Ok(()),
        Some(here) => Err(format!(
            "{} is built on a {} machine, and this one is {}",
            platform.id, platform.id, here
        )),
        None => Err(format!(
            "{} is built on a {} machine, and this one ({} {}) is no platform BoxMux is released for",
            platform.id,
            platform.id,
            std::env::consts::OS,
            std::env::consts::ARCH
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The platforms built are exactly those the updater looks for, each by its Rust target.
    #[test]
    fn the_platforms_built_are_the_ones_the_updater_installs() {
        for p in PLATFORMS {
            let (arch, os) = match p.target.split('-').collect::<Vec<_>>()[..] {
                [arch, _, os, ..] => (arch, os),
                _ => panic!("{} is not a target", p.target),
            };
            let os = match os {
                "darwin" => "macos",
                other => other,
            };
            assert_eq!(release::platform_of(os, arch), Some(p.id), "{}", p.target);
            // Only Linux is linked for a glibc, and its floor is a glibc release.
            assert_eq!(p.glibc.is_some(), os == "linux", "{}", p.id);
            assert!(
                p.glibc
                    .is_none_or(|floor| crate::glibc::Release::parse(floor).is_some()),
                "{}",
                p.id
            );
        }
        assert_eq!(PLATFORMS.len(), 3);
        // Linux on arm64 is not released: a machine there builds BoxMux from source.
        assert_eq!(release::platform_of("linux", "aarch64"), None);
        assert!(named("linux-arm64").is_err());
    }

    /// The machine running the tests builds its own platform's release and no other.
    #[test]
    fn another_platform_is_refused_naming_both() {
        let here =
            named(release::platform().expect("the tests run on a released platform")).unwrap();
        assert!(built_here(here).is_ok());
        for other in PLATFORMS.iter().filter(|p| p.id != here.id) {
            let e = built_here(other).unwrap_err();
            assert!(e.contains(other.id) && e.contains(here.id), "{}", e);
        }
        let e = named("freebsd-x86_64").unwrap_err();
        assert!(
            e.contains("(platforms: linux-x86_64, darwin-arm64, windows-x86_64)"),
            "{}",
            e
        );
    }
}
