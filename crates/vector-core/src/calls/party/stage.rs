//! How a game describes its space, as its script says it: every number is clamped where the
//! sound is made, so this only reads names and shapes.

use std::collections::HashMap;

use nostr_sdk::prelude::{FromBech32, PublicKey};
use serde::Deserialize;

use crate::calls::effects::{Block, Effects, FilterKind, Reverb, MAX_BLOCKS};
use crate::calls::spatial::{Curve, Listener, Scene, Spot};

/// Players one party places.
const MAX_PLAYERS: usize = 64;

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Change {
    /// What holds for the whole space. Anything left out keeps what it was.
    Space { space: Space },
    /// Where we hear from.
    Listener { listener: Ears },
    /// Where everyone is and how they sound, replacing what was said before, by address.
    Players { players: HashMap<String, Player> },
    /// How far our own voice carries: 1 speaking, more shouting.
    Reach { reach: f32 },
}

#[derive(Debug, Default, Deserialize)]
pub struct Space {
    /// `[distance, loudness]` pairs, or `near` and `far`.
    curve: Option<Vec<(f32, f32)>>,
    near: Option<f32>,
    far: Option<f32>,
    width: Option<f32>,
    behind: Option<f32>,
    air: Option<f32>,
    room: Option<Room>,
}

#[derive(Debug, Default, Deserialize)]
pub struct Room {
    size: Option<f32>,
    decay: Option<f32>,
    damping: Option<f32>,
    mix: Option<f32>,
}

impl Room {
    fn reverb(&self) -> Reverb {
        let plain = Reverb::default();
        Reverb { size: self.size.unwrap_or(plain.size), decay_s: self.decay.unwrap_or(plain.decay_s), damping: self.damping.unwrap_or(plain.damping), mix: self.mix.unwrap_or(plain.mix) }.clamped()
    }
}

#[derive(Debug, Deserialize)]
pub struct Ears {
    position: [f32; 3],
    forward: Option<[f32; 3]>,
    up: Option<[f32; 3]>,
}

#[derive(Debug, Default, Deserialize)]
pub struct Player {
    /// Without one they are heard the same wherever anyone stands: a radio.
    position: Option<[f32; 3]>,
    reach: Option<f32>,
    /// `false` and nothing is sent either way.
    heard: Option<bool>,
    gain: Option<f32>,
    room: Option<f32>,
    /// Milliseconds a change to this voice takes to settle.
    fade: Option<f32>,
    #[serde(default)]
    chain: Vec<Step>,
}

/// One block of a chain.
#[derive(Debug, Deserialize)]
pub struct Step {
    #[serde(rename = "type")]
    kind: String,
    db: Option<f32>,
    hz: Option<f32>,
    q: Option<f32>,
    gain: Option<f32>,
    amount: Option<f32>,
    hiss: Option<f32>,
    crackle: Option<f32>,
    ratio: Option<f32>,
    rate: Option<f32>,
    depth: Option<f32>,
    mix: Option<f32>,
    time: Option<f32>,
    feedback: Option<f32>,
    size: Option<f32>,
    decay: Option<f32>,
    damping: Option<f32>,
}

impl Step {
    fn block(&self) -> Result<Block, String> {
        let filter = |kind| Block::Filter { kind, hz: self.hz.unwrap_or(1_000.0), q: self.q.unwrap_or(0.707), gain_db: self.gain.unwrap_or(0.0) };
        Ok(match self.kind.as_str() {
            "gain" => Block::Gain { db: self.db.unwrap_or(0.0) },
            "lowpass" => filter(FilterKind::LowPass),
            "highpass" => filter(FilterKind::HighPass),
            "bandpass" => filter(FilterKind::BandPass),
            "notch" => filter(FilterKind::Notch),
            "peak" => filter(FilterKind::Peak),
            "lowshelf" => filter(FilterKind::LowShelf),
            "highshelf" => filter(FilterKind::HighShelf),
            "distortion" => Block::Distortion { amount: self.amount.unwrap_or(0.5) },
            "noise" => Block::Noise { hiss: self.hiss.unwrap_or(0.0), crackle: self.crackle.unwrap_or(0.0) },
            "pitch" => Block::Pitch { ratio: self.ratio.unwrap_or(1.0) },
            "modulation" => Block::Modulation { rate_hz: self.rate.unwrap_or(1.5), depth_ms: self.depth.unwrap_or(2.0), mix: self.mix.unwrap_or(0.5) },
            "delay" => Block::Delay { time_ms: self.time.unwrap_or(200.0), feedback: self.feedback.unwrap_or(0.3), mix: self.mix.unwrap_or(0.3) },
            "reverb" => Block::Reverb(Room { size: self.size, decay: self.decay, damping: self.damping, mix: self.mix }.reverb()),
            other => return Err(format!("unknown effect block: {}", other.chars().take(24).collect::<String>())),
        }
        .clamped())
    }
}

/// The space as the game has described it so far.
pub struct Stage {
    scene: Scene,
    hear_unplaced: bool,
    /// Whether the game has said anything that the engine must follow.
    described: bool,
}

/// Until the game says otherwise: full within 1 of the listener, gone by 20.
const NEAR: f32 = 1.0;
const FAR: f32 = 20.0;

impl Stage {
    pub fn new(hear_unplaced: bool) -> Self {
        let mut scene = Scene::new(NEAR, FAR);
        if !hear_unplaced {
            scene.unplaced = Spot::Nowhere;
        }
        Stage { scene, hear_unplaced, described: !hear_unplaced }
    }

    pub fn hear_unplaced(&self) -> bool {
        self.hear_unplaced
    }

    /// `None` while everyone is heard and sent to as in any call.
    pub fn scene(&self) -> Option<&Scene> {
        self.described.then_some(&self.scene)
    }

    pub fn apply(&mut self, change: Change) -> Result<(), String> {
        match change {
            Change::Space { space } => {
                if let Some(curve) = &space.curve {
                    self.scene.curve = Curve::new(curve);
                } else if space.near.is_some() || space.far.is_some() {
                    self.scene.curve = Curve::between(space.near.unwrap_or(NEAR), space.far.unwrap_or(FAR));
                }
                self.scene.width = space.width.map_or(self.scene.width, |w| w.clamp(0.0, 1.0));
                self.scene.behind = space.behind.map_or(self.scene.behind, |b| b.clamp(0.0, 1.0));
                self.scene.air = space.air.map_or(self.scene.air, |a| a.clamp(0.0, 1.0));
                if let Some(room) = &space.room {
                    self.scene.room = room.reverb();
                }
            }
            Change::Listener { listener } => {
                let plain = Listener::default();
                self.scene.listener = Listener { position: listener.position, forward: listener.forward.unwrap_or(plain.forward), up: listener.up.unwrap_or(plain.up) };
            }
            Change::Players { players } => {
                if players.len() > MAX_PLAYERS {
                    return Err("too many players".into());
                }
                let (mut spots, mut effects) = (HashMap::new(), HashMap::new());
                for (address, player) in players {
                    let key = PublicKey::from_bech32(&address).map_err(|_| "players are named by their webxdc address".to_string())?.to_bytes();
                    let spot = match (player.heard, player.position) {
                        (Some(false), _) => Spot::Nowhere,
                        (_, Some(position)) => Spot::At { position, reach: player.reach.unwrap_or(1.0) },
                        (_, None) => Spot::Everywhere,
                    };
                    spots.insert(key, spot);
                    if player.chain.len() > MAX_BLOCKS {
                        return Err(format!("a voice takes at most {MAX_BLOCKS} blocks"));
                    }
                    let blocks = player.chain.iter().map(Step::block).collect::<Result<Vec<_>, _>>()?;
                    let mut fx = Effects::chain(&blocks);
                    fx.gain = player.gain.unwrap_or(fx.gain);
                    fx.room = player.room.unwrap_or(fx.room);
                    fx.glide_ms = player.fade.unwrap_or(fx.glide_ms);
                    if fx != Effects::NONE {
                        effects.insert(key, fx.clamped());
                    }
                }
                self.scene.spots = spots;
                self.scene.effects = effects;
            }
            Change::Reach { reach } => self.scene.my_reach = reach.clamp(0.1, 10.0),
        }
        self.described = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nostr_sdk::prelude::{Keys, ToBech32};

    fn change(json: serde_json::Value) -> Change {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn a_games_words_become_the_scene() {
        let (near, radio, gone) = (Keys::generate().public_key(), Keys::generate().public_key(), Keys::generate().public_key());
        let mut stage = Stage::new(true);
        assert!(stage.scene().is_none(), "nothing described, so the party sounds like any call");
        stage.apply(change(serde_json::json!({ "op": "space", "space": { "curve": [[2, 1], [20, 0]], "room": { "mix": 0.8 } } }))).unwrap();
        stage.apply(change(serde_json::json!({ "op": "listener", "listener": { "position": [1, 0, 2] } }))).unwrap();
        let players = serde_json::json!({
            near.to_bech32().unwrap(): { "position": [3, 0, 2], "reach": 2, "chain": [{ "type": "lowpass", "hz": 700 }, { "type": "distortion", "amount": 9 }] },
            radio.to_bech32().unwrap(): { "gain": 0.5 },
            gone.to_bech32().unwrap(): { "heard": false, "position": [0, 0, 0] },
        });
        stage.apply(change(serde_json::json!({ "op": "players", "players": players }))).unwrap();
        stage.apply(change(serde_json::json!({ "op": "reach", "reach": 400 }))).unwrap();
        let scene = stage.scene().unwrap();
        assert_eq!(scene.listener.position, [1.0, 0.0, 2.0]);
        assert_eq!(scene.spots[&near.to_bytes()], Spot::At { position: [3.0, 0.0, 2.0], reach: 2.0 });
        assert_eq!(scene.spots[&radio.to_bytes()], Spot::Everywhere);
        assert_eq!(scene.spots[&gone.to_bytes()], Spot::Nowhere);
        let chain = scene.effects[&near.to_bytes()].chain;
        assert!(matches!(chain[0], Some(Block::Filter { kind: FilterKind::LowPass, hz, .. }) if hz == 700.0), "in the order given");
        assert!(matches!(chain[1], Some(Block::Distortion { amount }) if amount == 1.0), "clamped");
        assert_eq!(scene.effects[&radio.to_bytes()].gain, 0.5);
        assert_eq!((scene.my_reach, scene.room.mix, scene.curve.end()), (10.0, 0.8, 20.0));
    }

    #[test]
    fn a_game_can_leave_the_unplaced_unheard() {
        let stage = Stage::new(false);
        assert_eq!(stage.scene().unwrap().unplaced, Spot::Nowhere);
    }

    #[test]
    fn mistakes_are_said_and_change_nothing() {
        let mut stage = Stage::new(true);
        let who = Keys::generate().public_key().to_bech32().unwrap();
        for players in [serde_json::json!({ "not-an-address": {} }), serde_json::json!({ who.clone(): { "chain": [{ "type": "helium" }] } })] {
            assert!(stage.apply(change(serde_json::json!({ "op": "players", "players": players }))).is_err());
        }
        assert!(stage.scene().is_none());
    }
}
