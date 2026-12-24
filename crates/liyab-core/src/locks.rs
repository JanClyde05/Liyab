//! The versions of every crate under a sketch, as they were when every example was built.
//!
//! A sketch's `Cargo.toml` names the crates it stands on and pins the main ones
//! (`esp-hal = "=1.2.3"`). The crates under those are chosen by Cargo the first time a
//! project is built, from what crates.io has that day and what Cargo has cached. The runs of
//! 16 and 19 December 2026 chose different versions of twelve of them, `micromath` 2.1.0 and
//! 2.2.0 among them: a student would have built with a set nobody had tried.
//!
//! So each set of crates (`project::ESP_PACK` and the others) comes with a lock file of its
//! own, `locks/<pack>.lock`, merged by `liyab-check seed-locks` from the lock files of a
//! run in which every example, lesson and recipe of every board of the set was built.
//! Liyab puts it into a project as `Cargo.lock` before the project's first build. Cargo
//! keeps to the versions it finds there whenever they fit what the manifest asks, so the
//! student builds with the crates that were checked, and Cargo adds only what the file
//! does not have.
//!
//! One version of each line must fit every crate of the set that depends on it, or a sketch
//! with two such crates cannot be resolved. Where a crate asks for an older version than
//! the newest a build used, the set keeps the older one (`HELD`). `tools/check_locks.py`
//! checks every dependency in the lock files against what each crate asks for, and that the
//! Cargo cache has every version; the verifier runs it before it builds anything.

use serde::Deserialize;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

/// The lock file of each set of crates, by the name of the set.
const SEEDS: &[(&str, &str)] = &[
    (crate::project::ESP_PACK, include_str!("../locks/esp-2026-11.lock")),
    (crate::project::RP_PACK, include_str!("../locks/rp-2026-12.lock")),
    (crate::project::STM_PACK, include_str!("../locks/stm-2026-12.lock")),
];

/// What `.cargo/liyab-lock` says above the mark, for whoever opens the project.
const MARK_NOTE: &str = "# Cargo.lock in this folder began as the versions Liyab built every example with.\n# Liyab writes it again when its own versions change, and then this line changes too:\n";

/// Versions kept in a set's lock file in place of the newest one its builds used, because a
/// crate under some sketch asks for exactly that one, or for a narrow range around it.
///
/// A lock file holds one version of each line, and Cargo keeps a crate's dependency on the
/// version the lock file holds whenever that version fits what the crate asks for. With the
/// newest, a sketch with two crates that want different versions of one line cannot be
/// resolved at all, and Cargo does not choose again. The full verification of 19 December
/// 2026 found two, in the check sketch that holds the whole crate shelf (`libraries`):
/// - `ssd1306` 0.10.0 asks for `maybe-async-cfg` =0.2.4, while `bme280` 0.5.1 takes 0.2.3 or
///   later; with 0.2.5 in the ESP lock file, an OLED and a BME280 in one sketch failed.
/// - `embedded-graphics-core` 0.4.1 asks for `az` ~1.2, while `fixed` 1.31.0 (under
///   `embassy-rp`) asks for 1.3: the RP2040 lock file keeps `az` 1.2.1 and `fixed` 1.29.0,
///   which takes 1.2, as every RP2040 build did until 19 December.
///
/// The third is no fault. When `postcard` came to the shelf on 24 December, the crate under it
/// brought `thiserror` 2.0.24 along. The ESP set stays with 2.0.21, which it takes as well and
/// which every build for an ESP32 was checked with.
///
/// `liyab-check seed-locks` merges with these as it does with the versions the manifests pin.
pub const HELD: &[(&str, &str)] = &[
    ("az", "1.2.1"),
    ("fixed", "1.29.0"),
    ("maybe-async-cfg", "0.2.4"),
    ("thiserror", "2.0.21"),
    ("thiserror-impl", "2.0.21"),
];

/// The lock file of a set of crates.
pub fn seed(pack: &str) -> Option<&'static str> {
    SEEDS
        .iter()
        .find(|(name, _)| *name == pack)
        .map(|(_, text)| *text)
}

/// The set, and a short hash of its lock file: what a project's `.cargo/liyab-lock` holds
/// once its `Cargo.lock` began from that file.
pub fn mark(pack: &str, seed: &str) -> String {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(seed.as_bytes());
    let short: String = hash.iter().take(6).map(|byte| format!("{byte:02x}")).collect();
    format!("{pack} {short}")
}

/// Puts the lock file of the set into a project as its `Cargo.lock`, unless the project's
/// own lock file already began from that one. Says whether it wrote.
pub fn plant(dir: &Path, pack: &str) -> std::io::Result<bool> {
    let Some(seed) = seed(pack) else {
        return Ok(false);
    };
    let mark = mark(pack, seed);
    let mark_file = dir.join(".cargo").join("liyab-lock");
    let lock_file = dir.join("Cargo.lock");
    let planted = std::fs::read_to_string(&mark_file)
        .is_ok_and(|text| text.lines().any(|line| line == mark));
    if planted && lock_file.exists() {
        return Ok(false);
    }
    std::fs::create_dir_all(dir.join(".cargo"))?;
    std::fs::write(&lock_file, seed)?;
    std::fs::write(&mark_file, format!("{MARK_NOTE}{mark}\n"))?;
    Ok(true)
}

/// A version as Cargo writes it: numbers, perhaps a pre-release, perhaps build metadata,
/// which does not count when versions are compared.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    pre: String,
}

impl Version {
    fn parse(text: &str) -> Result<Version, String> {
        let core = text.split('+').next().unwrap_or(text);
        let (numbers, pre) = core.split_once('-').unwrap_or((core, ""));
        let mut parts = numbers.split('.').map(str::parse::<u64>);
        match (parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some(Ok(major)), Some(Ok(minor)), Some(Ok(patch)), None) => Ok(Version {
                major,
                minor,
                patch,
                pre: pre.to_string(),
            }),
            _ => Err(format!("{text} is not a version")),
        }
    }

    /// The versions Cargo treats as one: the same first number that is not zero.
    fn line(&self) -> String {
        if self.major > 0 {
            format!("{}", self.major)
        } else if self.minor > 0 {
            format!("0.{}", self.minor)
        } else {
            format!("0.0.{}", self.patch)
        }
    }
}

/// Pre-releases compare part by part: numbers by value, below words; words by letter.
fn compare_pre(left: &str, right: &str) -> Ordering {
    let mut left_parts = left.split('.');
    let mut right_parts = right.split('.');
    loop {
        match (left_parts.next(), right_parts.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(a), Some(b)) => {
                let order = match (a.parse::<u64>(), b.parse::<u64>()) {
                    (Ok(a), Ok(b)) => a.cmp(&b),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => a.cmp(b),
                };
                if order != Ordering::Equal {
                    return order;
                }
            }
        }
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => compare_pre(&self.pre, &other.pre),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn compare_versions(left: &str, right: &str) -> Ordering {
    match (Version::parse(left), Version::parse(right)) {
        (Ok(a), Ok(b)) => a.cmp(&b),
        _ => left.cmp(right),
    }
}

#[derive(Deserialize)]
struct LockFile {
    #[serde(default)]
    package: Vec<Locked>,
}

#[derive(Deserialize)]
struct Locked {
    name: String,
    version: String,
    source: Option<String>,
    checksum: Option<String>,
    #[serde(default)]
    dependencies: Vec<String>,
}

/// One crate at one version from one place.
type Id = (String, String, String);

/// What a dependency in a lock file names, "name", "name version" or "name version (source)",
/// found among the crates of that same file.
fn resolve<'a>(reference: &str, by_name: &HashMap<&str, Vec<&'a Locked>>) -> Option<&'a Locked> {
    let (head, source) = match reference.split_once(" (") {
        Some((head, rest)) => (head, Some(rest.strip_suffix(')')?)),
        None => (reference, None),
    };
    let mut words = head.split(' ');
    let name = words.next()?;
    let version = words.next();
    let mut options = by_name.get(name)?.iter().copied().filter(|package| {
        version.is_none_or(|version| package.version == version)
            && source.is_none_or(|source| package.source.as_deref() == Some(source))
    });
    let first = options.next()?;
    if options.next().is_some() {
        return None;
    }
    Some(first)
}

/// The lock files of a set merged into one.
pub struct Merged {
    pub text: String,
    pub packages: usize,
    /// Crates found at more than one version of one line: the name, the versions left out
    /// and the version kept.
    pub left_out: Vec<(String, Vec<String>, String)>,
}

/// Merges lock files into one that holds every crate any of them used, one version of each
/// line. A version that `pinned` names is kept, because a manifest asks for exactly that
/// one or a crate under a sketch needs it (`HELD`); otherwise the newest. Crates of the
/// project itself (with no source) are left out.
pub fn merge(texts: &[String], pinned: &[(&str, &str)]) -> Result<Merged, String> {
    // (name, line, source) -> version -> (checksum, what it depends on)
    type Found = BTreeMap<String, (Option<String>, BTreeSet<Id>)>;
    let mut candidates: BTreeMap<(String, String, String), Found> = BTreeMap::new();
    for (index, text) in texts.iter().enumerate() {
        let file: LockFile =
            toml::from_str(text).map_err(|error| format!("lock file {}: {error}", index + 1))?;
        let mut by_name: HashMap<&str, Vec<&Locked>> = HashMap::new();
        for package in &file.package {
            by_name.entry(package.name.as_str()).or_default().push(package);
        }
        for package in &file.package {
            let Some(source) = &package.source else {
                continue;
            };
            let mut dependencies = BTreeSet::new();
            for reference in &package.dependencies {
                let target = resolve(reference, &by_name).ok_or_else(|| {
                    format!(
                        "lock file {}: {} {} depends on \"{reference}\", which it does not name once",
                        index + 1,
                        package.name,
                        package.version
                    )
                })?;
                if let Some(target_source) = &target.source {
                    dependencies.insert((
                        target.name.clone(),
                        target.version.clone(),
                        target_source.clone(),
                    ));
                }
            }
            let line = Version::parse(&package.version)?.line();
            let entry = candidates
                .entry((package.name.clone(), line, source.clone()))
                .or_default()
                .entry(package.version.clone())
                .or_insert_with(|| (package.checksum.clone(), BTreeSet::new()));
            if entry.0 != package.checksum {
                return Err(format!(
                    "{} {} has two different checksums",
                    package.name, package.version
                ));
            }
            entry.1.extend(dependencies);
        }
    }

    let mut chosen: HashMap<(String, String, String), String> = HashMap::new();
    let mut left_out = Vec::new();
    for (key, versions) in &candidates {
        let mut ordered: Vec<&String> = versions.keys().collect();
        ordered.sort_by(|a, b| compare_versions(a, b));
        let newest = ordered.last().copied().cloned().unwrap_or_default();
        let kept = pinned
            .iter()
            .find(|(name, version)| *name == key.0 && versions.contains_key(*version))
            .map_or(newest, |(_, version)| version.to_string());
        if ordered.len() > 1 {
            let others = ordered
                .iter()
                .filter(|version| ***version != kept)
                .map(|version| version.to_string())
                .collect();
            left_out.push((key.0.clone(), others, kept.clone()));
        }
        chosen.insert(key.clone(), kept);
    }
    let chosen_for = |name: &str, version: &str, source: &str| -> Result<String, String> {
        let line = Version::parse(version)?.line();
        chosen
            .get(&(name.to_string(), line, source.to_string()))
            .cloned()
            .ok_or_else(|| format!("{name} {version} is named but not locked"))
    };

    let mut rows: Vec<(Id, Option<String>, BTreeSet<Id>)> = Vec::new();
    for ((name, line, source), version) in &chosen {
        let (checksum, dependencies) = &candidates[&(name.clone(), line.clone(), source.clone())][version];
        let mut kept = BTreeSet::new();
        for (dep_name, dep_version, dep_source) in dependencies {
            let dep_version = chosen_for(dep_name, dep_version, dep_source)?;
            kept.insert((dep_name.clone(), dep_version, dep_source.clone()));
        }
        rows.push(((name.clone(), version.clone(), source.clone()), checksum.clone(), kept));
    }
    let order = |a: &Id, b: &Id| {
        a.0.cmp(&b.0)
            .then_with(|| compare_versions(&a.1, &b.1))
            .then_with(|| a.2.cmp(&b.2))
    };
    rows.sort_by(|a, b| order(&a.0, &b.0));

    let mut versions_of_name: HashMap<&str, Vec<(&str, &str)>> = HashMap::new();
    for ((name, version, source), _, _) in &rows {
        versions_of_name
            .entry(name.as_str())
            .or_default()
            .push((version.as_str(), source.as_str()));
    }
    // As Cargo writes it: the name alone when the file has one of that name.
    let reference = |(name, version, source): &Id| -> String {
        let all = &versions_of_name[name.as_str()];
        if all.len() == 1 {
            name.clone()
        } else if all.iter().filter(|(other, _)| other == version).count() == 1 {
            format!("{name} {version}")
        } else {
            format!("{name} {version} ({source})")
        }
    };

    let mut lines = vec![
        "# This file is automatically @generated by Cargo.".to_string(),
        "# It is not intended for manual editing.".to_string(),
        "version = 4".to_string(),
    ];
    for ((name, version, source), checksum, dependencies) in &rows {
        lines.push(String::new());
        lines.push("[[package]]".to_string());
        lines.push(format!("name = \"{name}\""));
        lines.push(format!("version = \"{version}\""));
        lines.push(format!("source = \"{source}\""));
        if let Some(checksum) = checksum {
            lines.push(format!("checksum = \"{checksum}\""));
        }
        if !dependencies.is_empty() {
            let mut sorted: Vec<&Id> = dependencies.iter().collect();
            sorted.sort_by(|a, b| order(a, b));
            lines.push("dependencies = [".to_string());
            for dependency in sorted {
                lines.push(format!(" \"{}\",", reference(dependency)));
            }
            lines.push("]".to_string());
        }
    }
    left_out.sort();
    Ok(Merged {
        text: lines.join("\n") + "\n",
        packages: rows.len(),
        left_out,
    })
}

/// The crates of a lock file, as (name, version).
pub fn crates_in(text: &str) -> Result<Vec<(String, String)>, String> {
    let file: LockFile = toml::from_str(text).map_err(|error| error.to_string())?;
    Ok(file
        .package
        .into_iter()
        .map(|package| (package.name, package.version))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "registry+https://github.com/rust-lang/crates.io-index";

    fn lock(packages: &[(&str, &str, &[&str])]) -> String {
        let mut text = String::from("version = 4\n");
        for (name, version, dependencies) in packages {
            text += &format!("\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n");
            if *name != "sketch" {
                text += &format!("source = \"{SOURCE}\"\nchecksum = \"{name}-{version}\"\n");
            }
            if !dependencies.is_empty() {
                text += "dependencies = [\n";
                for dependency in *dependencies {
                    text += &format!(" \"{dependency}\",\n");
                }
                text += "]\n";
            }
        }
        text
    }

    #[test]
    fn versions_compare_as_cargo_compares_them() {
        let order = |a: &str, b: &str| compare_versions(a, b);
        assert_eq!(order("0.1.45", "0.1.44"), Ordering::Greater);
        assert_eq!(order("0.10.0", "0.9.9"), Ordering::Greater);
        assert_eq!(order("1.0.0-beta.1", "1.0.0"), Ordering::Less);
        assert_eq!(order("1.0.0-beta.2", "1.0.0-beta.10"), Ordering::Less);
        assert_eq!(order("1.0.0-alpha", "1.0.0-alpha.1"), Ordering::Less);
        assert_eq!(order("0.25.22+spec-1.1.0", "0.25.21+spec-1.1.0"), Ordering::Greater);
        assert_eq!(Version::parse("0.25.22+spec-1.1.0").unwrap().line(), "0.25");
        assert_eq!(Version::parse("2.2.0").unwrap().line(), "2");
        assert_eq!(Version::parse("0.0.3").unwrap().line(), "0.0.3");
    }

    #[test]
    fn a_merge_keeps_one_version_of_a_line_the_pinned_one_or_the_newest() {
        let older = lock(&[
            ("sketch", "0.1.0", &["graphics", "micromath", "tracing"]),
            ("graphics", "0.8.1", &["micromath"]),
            ("micromath", "2.1.0", &[]),
            ("tracing", "0.1.44", &[]),
        ]);
        let newer = lock(&[
            ("sketch", "0.1.0", &["graphics", "tracing"]),
            ("graphics", "0.8.1", &["micromath"]),
            ("micromath", "2.2.0", &[]),
            ("tracing", "0.1.45", &["syn 3.0.10"]),
            ("syn", "2.0.119", &[]),
            ("syn", "3.0.10", &[]),
        ]);
        let merged = merge(&[older, newer], &[("micromath", "2.1.0")]).unwrap();
        let crates = crates_in(&merged.text).unwrap();
        let has = |name: &str, version: &str| {
            crates.contains(&(name.to_string(), version.to_string()))
        };
        assert!(has("micromath", "2.1.0"), "{}", merged.text);
        assert!(!has("micromath", "2.2.0"));
        assert!(has("tracing", "0.1.45"));
        assert!(!has("tracing", "0.1.44"));
        assert!(has("syn", "2.0.119") && has("syn", "3.0.10"));
        assert!(!crates.iter().any(|(name, _)| name == "sketch"), "the project is not a crate to lock");
        assert_eq!(merged.packages, 5);
        // A name that is there twice is named with its version, as Cargo does.
        assert!(merged.text.contains(" \"syn 3.0.10\",\n"), "{}", merged.text);
        assert!(merged.text.contains("name = \"graphics\"\nversion = \"0.8.1\"\nsource = \""));
        assert!(merged.text.contains("dependencies = [\n \"micromath\",\n]"));
        assert_eq!(
            merged.left_out,
            vec![
                ("micromath".to_string(), vec!["2.2.0".to_string()], "2.1.0".to_string()),
                ("tracing".to_string(), vec!["0.1.44".to_string()], "0.1.45".to_string()),
            ]
        );
        // What it writes reads back as a lock file of the same crates.
        let again = merge(&[merged.text.clone()], &[]).unwrap();
        assert_eq!(again.text, merged.text);
    }

    #[test]
    fn a_name_that_two_crates_share_without_a_version_is_refused() {
        let unclear = lock(&[
            ("a", "1.0.0", &["syn"]),
            ("syn", "2.0.119", &[]),
            ("syn", "3.0.10", &[]),
        ]);
        assert!(merge(&[unclear], &[]).is_err());
    }

    #[test]
    fn every_set_has_a_lock_file_with_one_version_of_each_line_and_no_project_in_it() {
        for (pack, text) in SEEDS {
            let file: LockFile = toml::from_str(text).unwrap_or_else(|error| panic!("{pack}: {error}"));
            assert!(file.package.len() > 50, "{pack} has {} crates", file.package.len());
            let mut lines = BTreeSet::new();
            for package in &file.package {
                assert!(package.source.is_some(), "{pack}: {} has no source", package.name);
                assert!(package.checksum.is_some(), "{pack}: {} has no checksum", package.name);
                let line = Version::parse(&package.version).unwrap().line();
                assert!(
                    lines.insert((package.name.clone(), line)),
                    "{pack}: two versions of one line of {}",
                    package.name
                );
            }
            // Merging it alone changes nothing: every name it uses, it names once.
            let again = merge(&[text.to_string()], &[]).unwrap_or_else(|error| panic!("{pack}: {error}"));
            assert_eq!(again.text, *text, "{pack} is not written as the merge writes it");
        }
    }

    #[test]
    fn the_lock_files_hold_the_versions_the_manifests_ask_for() {
        use crate::project;
        let pins = |manifest: &str| -> Vec<(String, String)> {
            manifest
                .lines()
                .filter_map(|line| {
                    let (name, rest) = line.split_once(" = ")?;
                    let start = rest.find("\"=")? + 2;
                    let end = rest[start..].find('"')? + start;
                    Some((name.trim().to_string(), rest[start..end].to_string()))
                })
                .collect()
        };
        let everything: String = project::LIBRARIES
            .iter()
            .map(|library| format!("use {} as _;\n", library.symbol()))
            .collect::<String>()
            + "use esp_radio::wifi; use esp_radio::esp_now; use esp_radio::ble; use embassy_net as _;\nfn main() {}\n";
        let manifests = [
            (project::ESP_PACK, project::esp_manifest("check", "esp32c3", &everything)),
            (project::RP_PACK, project::rp_manifest("check", &everything)),
            (project::STM_PACK, project::stm_manifest("check", "stm32f411ce", &everything)),
        ];
        for (pack, manifest) in manifests {
            let crates = crates_in(seed(pack).unwrap()).unwrap();
            for (name, version) in pins(&manifest) {
                let line = Version::parse(&version).unwrap().line();
                let in_seed: Vec<&String> = crates
                    .iter()
                    .filter(|(other, other_version)| {
                        *other == name && Version::parse(other_version).unwrap().line() == line
                    })
                    .map(|(_, other_version)| other_version)
                    .collect();
                // A pinned crate the set never built is fetched as pinned; one it did build
                // must be the pinned version, or the two would disagree.
                assert!(
                    in_seed.iter().all(|other| **other == version),
                    "{pack}: the manifest pins {name} {version}, the lock file has {in_seed:?}"
                );
            }
        }
        // The crates every program of a set stands on are in its lock file.
        for (pack, name, version) in [
            (project::ESP_PACK, "esp-hal", "1.2.3"),
            (project::ESP_PACK, "esp-radio", "1.0.0-beta.1"),
            (project::ESP_PACK, "micromath", "2.1.0"),
            (project::RP_PACK, "embassy-rp", "0.10.0"),
            (project::STM_PACK, "embassy-stm32", "0.6.0"),
        ] {
            let crates = crates_in(seed(pack).unwrap()).unwrap();
            assert!(
                crates.contains(&(name.to_string(), version.to_string())),
                "{pack} lacks {name} {version}"
            );
        }
    }

    #[test]
    fn the_lock_files_keep_the_versions_a_crate_under_a_sketch_needs() {
        // Every held version is the only one of its line in each set that has that line.
        for (pack, text) in SEEDS {
            let crates = crates_in(text).unwrap();
            for (name, version) in HELD {
                let line = Version::parse(version).unwrap().line();
                for (other, other_version) in &crates {
                    if other == name && Version::parse(other_version).unwrap().line() == line {
                        assert_eq!(other_version, version, "{pack}: {name} should be held at {version}");
                    }
                }
            }
        }
        // The two sketches that could not be resolved on 19 December 2026.
        let has = |pack: &str, name: &str, version: &str| {
            crates_in(seed(pack).unwrap())
                .unwrap()
                .contains(&(name.to_string(), version.to_string()))
        };
        assert!(has(crate::project::ESP_PACK, "maybe-async-cfg", "0.2.4"));
        assert!(has(crate::project::ESP_PACK, "ssd1306", "0.10.0"));
        assert!(has(crate::project::RP_PACK, "az", "1.2.1"));
        assert!(has(crate::project::RP_PACK, "fixed", "1.29.0"));
        assert!(has(crate::project::RP_PACK, "embedded-graphics-core", "0.4.1"));
    }

    #[test]
    fn a_lock_file_is_planted_once_and_again_when_the_set_changes() {
        let dir = crate::test_folder("plant");
        let pack = crate::project::RP_PACK;
        assert!(plant(&dir, pack).unwrap(), "a new project gets the lock file");
        let lock_file = dir.join("Cargo.lock");
        assert_eq!(std::fs::read_to_string(&lock_file).unwrap(), seed(pack).unwrap());
        // Cargo rewrites it to what the sketch uses; Liyab leaves that alone.
        std::fs::write(&lock_file, "version = 4\n").unwrap();
        assert!(!plant(&dir, pack).unwrap());
        assert_eq!(std::fs::read_to_string(&lock_file).unwrap(), "version = 4\n");
        // A Liyab with other versions writes its own.
        std::fs::write(dir.join(".cargo").join("liyab-lock"), "rp-2026-01 000000000000\n").unwrap();
        assert!(plant(&dir, pack).unwrap());
        assert_eq!(std::fs::read_to_string(&lock_file).unwrap(), seed(pack).unwrap());
        // And so does a project whose lock file is gone.
        std::fs::remove_file(&lock_file).unwrap();
        assert!(plant(&dir, pack).unwrap());
        assert!(!plant(&dir, "no-such-set").unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
