use crate::game::{DEFAULT_SPEED, SPEEDS};
use std::{fs, io, path::Path};

const RECORD_COUNT: usize = SPEEDS.len() * 2;

#[derive(Debug, PartialEq)]
pub struct Preferences {
    pub level: usize,
    pub rising: bool,
    pub theme: usize,
    pub sound: bool,
    pub haptics: bool,
    pub reduced_motion: bool,
    pub toured: bool,
    pub(crate) four_best: [u32; RECORD_COUNT],
    pub(crate) best: [u32; RECORD_COUNT],
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            level: DEFAULT_SPEED,
            rising: false,
            theme: 0,
            sound: false,
            haptics: true,
            reduced_motion: false,
            toured: false,
            four_best: [0; RECORD_COUNT],
            best: [0; RECORD_COUNT],
        }
    }
}

impl Preferences {
    pub(crate) fn index(&self, level: usize) -> usize {
        level + SPEEDS.len() * self.rising as usize
    }

    pub fn best(&self) -> u32 {
        self.best_at(self.level)
    }

    pub fn best_at(&self, level: usize) -> u32 {
        self.best[self.index(level)]
    }

    pub fn record(&mut self, score: u32, practice: bool) -> bool {
        if practice || score <= self.best() {
            return false;
        }
        self.best[self.index(self.level)] = score;
        true
    }

    fn encode(&self) -> String {
        let mut values = vec![
            6,
            self.level as u32,
            self.rising as u32,
            self.theme as u32,
            self.sound as u32,
            self.haptics as u32,
            self.reduced_motion as u32,
        ];
        values.push(self.toured as u32);
        values.extend(self.best);
        values.extend(self.four_best);
        values
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn decode(raw: &str) -> Option<Self> {
        let v = raw
            .split_whitespace()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        if v.len() < 7 || v[3] >= 6 || [2, 4, 5, 6].iter().any(|&i| v[i] > 1) {
            return None;
        }
        let mut best = [0; RECORD_COUNT];
        let mut four_best = best;
        let (level, toured) = if v[0] == 6
            && v.len() == 8 + 2 * RECORD_COUNT
            && v[1] < SPEEDS.len() as u32
            && v[7] <= 1
        {
            best.copy_from_slice(&v[8..8 + RECORD_COUNT]);
            four_best.copy_from_slice(&v[8 + RECORD_COUNT..]);
            (v[1] as usize, v[7] == 1)
        } else {
            let (choices, matching): (&[usize], &[(usize, usize)]) = match (v[0], v.len()) {
                (5, 24) if v[7] <= 1 => (
                    &[0, 1, 3, 4, 5, 6, 7, 8],
                    &[
                        (0, 0),
                        (1, 1),
                        (2, 3),
                        (3, 4),
                        (4, 5),
                        (5, 6),
                        (6, 7),
                        (7, 8),
                    ],
                ),
                (4, 28) if v[7] <= 1 => (
                    &[0, 1, 2, 3, 3, 4, 4, 5, 5, 6],
                    &[(0, 0), (1, 1), (2, 2), (3, 3), (5, 4), (7, 5), (9, 6)],
                ),
                (3, 23) => (&[0, 1, 1, 1, 2, 3, 3, 3], &[(0, 0), (1, 1), (5, 3)]),
                (2, 23) => (
                    &[0, 1, 2, 3, 4, 5, 6, 8],
                    &[
                        (0, 0),
                        (1, 1),
                        (2, 2),
                        (3, 3),
                        (4, 4),
                        (5, 5),
                        (6, 6),
                        (7, 8),
                    ],
                ),
                (1, 27) => (&[0, 0, 1, 1, 1, 1, 1, 1, 3, 3], &[(0, 0), (4, 1), (9, 3)]),
                _ => return None,
            };
            for mode in 0..2 {
                for &(old, new) in matching {
                    best[mode * SPEEDS.len() + new] =
                        v[7 + usize::from(v[0] >= 4) + mode * choices.len() + old];
                }
            }
            (*choices.get(v[1] as usize)?, v[0] < 4 || v[7] == 1)
        };
        Some(Self {
            level,
            toured,
            rising: v[2] == 1,
            theme: v[3] as usize,
            sound: v[4] == 1,
            haptics: v[5] == 1,
            reduced_motion: v[6] == 1,
            four_best,
            best,
        })
    }

    pub fn read(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| Self::decode(&s))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        if let Ok(raw) = fs::read_to_string(path) {
            if let Some(version @ ("1" | "2" | "3" | "4" | "5")) = raw.split_whitespace().next() {
                let backup = path.with_extension(format!("v{version}.bak"));
                if !backup.exists() {
                    fs::copy(path, backup)?;
                }
            }
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, self.encode())?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolated_records() {
        let mut p = Preferences::default();
        assert!(p.record(42, false));
        assert!(!p.record(43, true));
        assert!(!p.record(30, false));
        p.rising = true;
        assert_eq!(p.best(), 0);
        p.rising = false;
        p.level += 1;
        assert_eq!(p.best(), 0);
        p.level -= 1;
        assert_eq!(p.best(), 42);
        assert_eq!(Preferences::decode(&p.encode()), Some(p));
    }

    #[test]
    fn corrupt_or_newer_format() {
        let raw = Preferences::default().encode();
        for s in [
            "bad".into(),
            raw.replacen("6 1", "6 9", 1),
            raw.replacen("6", "7", 1),
        ] {
            assert!(Preferences::decode(&s).is_none());
        }
    }

    #[test]
    fn migrates_existing_scores_and_backs_up_retired_speeds() {
        let path = std::env::temp_dir().join(format!("steady-upgrade-{}.txt", std::process::id()));
        let raw = "1 4 1 2 1 0 1 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29";
        std::fs::write(&path, raw).unwrap();
        let p = Preferences::read(&path);
        assert_eq!(p.level, DEFAULT_SPEED);
        assert!(p.sound && p.rising && p.reduced_motion && !p.haptics);
        assert_eq!(p.best(), 24);
        assert_eq!(
            p.best,
            [10, 14, 0, 19, 0, 0, 0, 0, 0, 20, 24, 0, 29, 0, 0, 0, 0, 0]
        );
        p.save(&path).unwrap();
        assert_eq!(p, Preferences::read(&path));
        let backup = path.with_extension("v1.bak");
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), raw);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(backup).unwrap();
    }

    #[test]
    fn migrate_v2_without_reassigning_retired_bests() {
        let path = std::env::temp_dir().join(format!("steady-v2-{}.txt", std::process::id()));
        let raw = "2 6 1 4 0 1 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16";
        fs::write(&path, raw).unwrap();
        let p = Preferences::read(&path);
        assert_eq!(p.level, 6);
        assert_eq!(p.best(), 15);
        assert_eq!(
            p.best,
            [1, 2, 3, 4, 5, 6, 7, 0, 8, 9, 10, 11, 12, 13, 14, 15, 0, 16]
        );
        p.save(&path).unwrap();
        assert_eq!(Preferences::read(&path), p);
        let backup = path.with_extension("v2.bak");
        assert_eq!(fs::read_to_string(&backup).unwrap(), raw);
        fs::remove_file(path).unwrap();
        fs::remove_file(backup).unwrap();
    }

    #[test]
    fn migrates_last_release_in_both_modes() {
        let p =
            Preferences::decode("3 6 1 4 0 1 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16").unwrap();
        assert_eq!(p.level, 3);
        assert!(p.toured);
        assert_eq!(
            p.best,
            [1, 2, 0, 6, 0, 0, 0, 0, 0, 9, 10, 0, 14, 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn restores_v5_scores_by_multiplier() {
        let prefs =
            Preferences::decode("5 7 1 0 0 1 0 1 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16").unwrap();
        assert_eq!(prefs.level, SPEEDS.len() - 1);
        assert_eq!(prefs.best(), 16);
        assert_eq!(
            prefs.best,
            [1, 2, 0, 3, 4, 5, 6, 7, 8, 9, 10, 0, 11, 12, 13, 14, 15, 16]
        );
    }

    #[test]
    fn preserves_v4_scores_and_tour_progress() {
        let raw = "4 8 1 3 0 1 0 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20";
        let p = Preferences::decode(raw).unwrap();
        assert_eq!(p.level, 5);
        assert!(!p.toured);
        assert_eq!(
            p.best,
            [1, 2, 3, 4, 6, 8, 10, 0, 0, 11, 12, 13, 14, 16, 18, 20, 0, 0]
        );
    }
}
