//! A device-local career. Only round results pay out.
use serde::{Deserialize, Serialize};
use snowblower_sim::bots::Difficulty;
use snowblower_sim::config::TICK_HZ;

#[derive(Serialize)]
pub struct Skin {
    name: &'static str,
    pub(crate) color: &'static str,
    pub(crate) accent: &'static str,
    level: u32,
}

pub(crate) const SKINS: [Skin; 6] = [
    Skin { name: "Stock", color: "#ff692d", accent: "#ffffff", level: 1 },
    Skin { name: "Lifeguard", color: "#ff493d", accent: "#fff3cb", level: 1 },
    Skin { name: "Glacier", color: "#26d7ff", accent: "#163788", level: 2 },
    Skin { name: "Wasabi", color: "#bdf539", accent: "#133f48", level: 4 },
    Skin { name: "Supernova", color: "#9137ed", accent: "#ff72bc", level: 7 },
    Skin { name: "Black Gold", color: "#16243c", accent: "#ffc536", level: 11 },
];

/// The player can keep any unlocked style. Levelling up never changes the controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Strategy {
    Offense,
    Defense,
    Manual,
    #[default]
    #[serde(other)]
    Balanced,
}

#[derive(Serialize)]
struct Choice {
    id: Strategy,
    name: &'static str,
    detail: &'static str,
    level: u32,
}

const TACTICS: u32 = 2;
const MANUAL: u32 = 3;
const CHOICES: [Choice; 4] = [
    Choice {
        id: Strategy::Balanced,
        name: "Balanced",
        detail: "Feed fires, protect your tracks and jam rivals in range.",
        level: 1,
    },
    Choice {
        id: Strategy::Offense,
        name: "Zone Offense",
        detail: "Keep snow out of active zones so you can finish them faster.",
        level: TACTICS,
    },
    Choice {
        id: Strategy::Defense,
        name: "Aggressive Defense",
        detail: "Target rivals first, even when a bonfire is in reach.",
        level: TACTICS,
    },
    Choice {
        id: Strategy::Manual,
        name: "Manual",
        detail: "Set the chute yourself. It holds the angle as you turn.",
        level: MANUAL,
    },
];

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Career {
    xp: u32,
    rounds: u32,
    best: u32,
    wins: u32,
    skin: u8,
    strategy: Strategy,
    jobs: [Job; 3],
    bot_level: Option<u8>,
}

#[derive(Default, Serialize, Deserialize)]
struct Job {
    index: u8,
    value: u32,
}

#[derive(Default)]
pub struct Run {
    pub zones: u32,
    pub finishes: u32,
    pub jams: u32,
    pub tier: u8,
    chain: u32,
    expires: u32,
    chain_xp: u32,
}

/// The next scoring zone extends the chain. Use server ticks, so a pause in solo
/// freezes the window but dropping the connection in multiplayer does not.
#[derive(Serialize)]
pub struct Chain {
    count: u32,
    left: u32,
}

impl Run {
    pub fn chain(&self, tick: u32) -> Option<Chain> {
        (tick < self.expires).then(|| Chain { count: self.chain, left: (self.expires - tick).div_ceil(TICK_HZ) })
    }

    pub fn contribution(&mut self, tick: u32, finisher: bool) {
        self.zones += 1;
        self.finishes += u32::from(finisher);
        if tick < self.expires {
            self.chain += 1;
            self.chain_xp += 10;
        } else {
            self.chain = 1;
        }
        self.expires = tick + 20 * TICK_HZ;
    }
}

#[derive(Serialize)]
struct Mission {
    title: &'static str,
    value: u32,
    target: u32,
    xp: u32,
}

#[derive(Serialize)]
pub struct Profile {
    #[serde(flatten)]
    level: Level,
    xp: u32,
    rounds: u32,
    best: u32,
    wins: u32,
    skin: u8,
    #[serde(rename = "botLevel")]
    bot_level: u8,
    skins: &'static [Skin],
    strategy: Strategy,
    strategies: &'static [Choice],
    #[serde(rename = "nextStrategy")]
    next_strategy: Option<Strategy>,
    #[serde(rename = "manualReady")]
    manual_ready: bool,
    missions: [Mission; 3],
    save: String,
}

#[derive(Serialize)]
struct Level {
    level: u32,
    progress: u32,
    target: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reward {
    xp: u32,
    chain_xp: u32,
    missions: u32,
    record: bool,
    level_up: bool,
    unlocked: &'static str,
    controls: &'static str,
}

impl Career {
    pub fn difficulty(&self) -> Difficulty {
        self.bot_level.and_then(Difficulty::from_level).unwrap_or(Difficulty::OPENING)
    }

    pub fn set_difficulty(&mut self, level: Difficulty) {
        self.bot_level = Some(level.level());
    }

    fn level(&self) -> Level {
        let mut progress = self.xp;
        let (mut level, mut target) = (1, 100);
        while progress >= target && target < 300 {
            progress -= target;
            level += 1;
            target += 25;
        }
        Level { level: level + progress / target, progress: progress % target, target }
    }

    pub fn skin(&self) -> u8 {
        self.skin
    }

    pub fn equip(&mut self, id: u32) {
        if SKINS.get(id as usize).is_some_and(|s| s.level <= self.level().level) {
            self.skin = id as u8;
        }
    }

    pub fn strategy(&self) -> Strategy {
        self.strategy
    }

    /// Manual changes the steering layout, so only the Garage can equip it.
    pub fn next_strategy(&self) -> Option<Strategy> {
        if self.level().level < TACTICS {
            return None;
        }
        match self.strategy {
            Strategy::Balanced => Some(Strategy::Offense),
            Strategy::Offense => Some(Strategy::Defense),
            Strategy::Defense => Some(Strategy::Balanced),
            Strategy::Manual => None,
        }
    }

    pub fn cycle_strategy(&mut self) {
        if let Some(next) = self.next_strategy() {
            self.strategy = next;
        }
    }

    pub fn select(&mut self, index: u32) {
        if let Some(choice) = CHOICES.get(index as usize)
            && self.level().level >= choice.level
        {
            self.strategy = choice.id;
        }
    }

    pub fn restore(&mut self, bytes: &[u8]) {
        if let Ok(mut save) = serde_json::from_slice::<Self>(bytes) {
            let id = std::mem::take(&mut save.skin);
            save.equip(id.into());
            let strategy = std::mem::take(&mut save.strategy);
            if let Some(index) = CHOICES.iter().position(|c| c.id == strategy) {
                save.select(index as u32);
            }
            // Older careers have wins but no recent form. Start one step up per win.
            if save.bot_level.is_none() {
                let level = save.wins.saturating_add(1).min(Difficulty::STANDARD.level().into());
                save.bot_level = Some(level as u8);
            }
            *self = save;
        }
    }

    pub fn profile(&self) -> Profile {
        Profile {
            level: self.level(),
            xp: self.xp,
            rounds: self.rounds,
            best: self.best,
            wins: self.wins,
            skin: self.skin,
            bot_level: self.difficulty().level(),
            skins: &SKINS,
            strategy: self.strategy,
            strategies: &CHOICES,
            next_strategy: self.next_strategy(),
            manual_ready: self.level().level >= MANUAL,
            missions: std::array::from_fn(|i| self.jobs[i].mission(i, &Run::default(), 0, 0).0),
            save: serde_json::to_string(self).unwrap_or_default(),
        }
    }

    pub fn finish(&mut self, run: &Run, score: u32, place: usize) -> Reward {
        // Mark even a multiplayer win as recorded by a client with adaptive bots.
        self.bot_level.get_or_insert(Difficulty::OPENING.level());
        let old = self.level().level;
        let record = score > self.best;
        self.rounds = self.rounds.saturating_add(1);
        self.wins = self.wins.saturating_add(u32::from(place == 1));
        self.best = self.best.max(score);
        let mut xp = 50
            + run.chain_xp
            + (score / 60).min(80)
            + match place {
                1 => 40,
                2 | 3 => 20,
                _ => 0,
            };
        let mut missions = 0;
        for (i, job) in self.jobs.iter_mut().enumerate() {
            let (m, add) = job.mission(i, run, score, place);
            job.value = job.value.saturating_add(add);
            if job.value >= m.target {
                job.value = 0;
                job.index = (job.index % 3 + 1) % 3;
                xp += m.xp;
                missions += 1;
            }
        }
        self.xp = self.xp.saturating_add(xp);
        let level = self.level().level;
        let unlocked = SKINS.iter().find(|s| s.level > old && s.level <= level).map_or("", |s| s.name);
        let controls = match (old < TACTICS && level >= TACTICS, old < MANUAL && level >= MANUAL) {
            (true, true) => "Chute strategies + manual aim",
            (true, false) => "Chute strategies",
            (false, true) => "Manual aim",
            _ => "",
        };
        Reward { xp, chain_xp: run.chain_xp, record, level_up: level > old, missions, unlocked, controls }
    }
}

impl Job {
    // Three independent tracks. A difficult job never blocks progress in another.
    fn mission(&self, track: usize, run: &Run, score: u32, place: usize) -> (Mission, u32) {
        let (title, target, xp, add) = match (track, self.index % 3) {
            (0, 0) => ("Finish a round", 1, 50, 1),
            (0, 1) => ("Score 3,000 points", 3000, 40, score),
            (0, _) => ("Finish three rounds", 3, 65, 1),
            (1, 0) => ("Help clear two zones", 2, 35, run.zones),
            (1, 1) => ("Clear the last patch in a zone", 1, 50, run.finishes),
            (1, _) => ("Help clear five zones", 5, 60, run.zones),
            (_, 0) => ("Upgrade to a Rider", 1, 40, u32::from(run.tier >= 3)),
            (_, 1) => ("Jam a rival", 1, 60, run.jams),
            (_, _) => ("Place in the top three", 1, 70, u32::from(place <= 3)),
        };
        (Mission { title, target, xp, value: self.value.min(target) }, add)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controls_unlock_at_career_thresholds_and_never_switch_themselves() {
        let mut c = Career::default();
        c.restore(br#"{"xp":99,"strategy":"offense","rounds":1}"#);
        assert_eq!(c.strategy(), Strategy::Balanced);
        c.select(2);
        assert_eq!(c.strategy(), Strategy::Balanced);
        c.restore(br#"{"xp":100,"skin":2}"#);
        assert_eq!(c.skin(), 2);
        assert_eq!(c.strategy(), Strategy::Balanced);
        c.select(1);
        assert_eq!(c.strategy(), Strategy::Offense);
        c.select(2);
        c.select(3);
        assert_eq!(c.strategy(), Strategy::Defense);
        c.restore(br#"{"xp":224,"strategy":"manual"}"#);
        assert_eq!(c.strategy(), Strategy::Balanced);
        assert!(!c.profile().manual_ready);
        c.select(2);
        let r = c.finish(&Run::default(), 0, 5);
        assert_eq!(r.controls, "Manual aim");
        assert_eq!(c.strategy(), Strategy::Defense);
        c.restore(br#"{"xp":225,"strategy":"defense"}"#);
        assert!(c.profile().manual_ready);
        c.select(3);
        let mut loaded = Career::default();
        loaded.restore(c.profile().save.as_bytes());
        assert_eq!(loaded.strategy(), Strategy::Manual);
        loaded.select(0);
        assert_eq!(loaded.strategy(), Strategy::Balanced);
    }

    #[test]
    fn only_unlocked_automatic_strategies_cycle() {
        let mut c = Career::default();
        assert_eq!(c.profile().next_strategy, None);
        c.cycle_strategy();
        assert_eq!(c.strategy(), Strategy::Balanced);
        c.restore(br#"{"xp":100}"#);
        for next in [Strategy::Offense, Strategy::Defense, Strategy::Balanced] {
            assert_eq!(c.profile().next_strategy, Some(next));
            c.cycle_strategy();
            assert_eq!(c.strategy(), next);
        }
        c.restore(br#"{"xp":225,"strategy":"defense"}"#);
        c.cycle_strategy();
        assert_eq!(c.strategy(), Strategy::Balanced);
        c.select(3);
        assert_eq!(c.profile().next_strategy, None);
        c.cycle_strategy();
        assert_eq!(c.strategy(), Strategy::Manual);
    }

    #[test]
    fn a_big_first_round_announces_both_unlocks() {
        let mut c = Career::default();
        let r = c.finish(&Run { zones: 2, tier: 3, ..Run::default() }, 5000, 1);
        assert_eq!(r.controls, "Chute strategies + manual aim");
        assert_eq!(r.unlocked, "Glacier");
        assert_eq!(c.strategy(), Strategy::Balanced);
    }

    #[test]
    fn jobs_pay_once_then_rotate_and_survive_reload() {
        let mut c = Career::default();
        c.equip(2);
        assert_eq!(c.skin(), 0);
        let r = c.finish(&Run { zones: 1, ..Run::default() }, 600, 5);
        assert!(r.level_up && r.record);
        assert_eq!(r.controls, "Chute strategies");
        assert_eq!((r.missions, r.xp, r.unlocked), (1, 110, "Glacier"));
        c.equip(2);
        let mut loaded = Career::default();
        loaded.restore(c.profile().save.as_bytes());
        assert_eq!(loaded.skin(), 2);
        let r = loaded.finish(&Run { zones: 1, tier: 3, ..Run::default() }, 300, 1);
        assert!(!r.record);
        assert_eq!(r.missions, 2);
        assert_eq!(loaded.profile().missions[0].value, 300);
        assert_eq!((loaded.best, loaded.wins, loaded.rounds), (600, 1, 2));
    }

    #[test]
    fn zone_chains_refresh_until_the_deadline_and_bank_only_on_finish() {
        let mut run = Run::default();
        run.contribution(10, false);
        run.contribution(10 + 19 * TICK_HZ, true);
        assert_eq!(run.chain(10 + 30 * TICK_HZ).unwrap().left, 9);
        assert!(run.chain(10 + 39 * TICK_HZ).is_none());
        run.contribution(10 + 39 * TICK_HZ, true);
        assert_eq!((run.chain, run.zones, run.finishes), (1, 3, 2));
        let mut c = Career::default();
        let reward = c.finish(&run, 0, 5);
        assert_eq!((reward.chain_xp, reward.xp), (10, 145));
    }

    #[test]
    fn invalid_saves_cannot_equip_locked_skins() {
        let mut c = Career::default();
        c.restore(br#"{"xp":1,"skin":5}"#);
        c.restore(b"invalid");
        assert_eq!((c.skin(), c.xp), (0, 1));
    }
}
