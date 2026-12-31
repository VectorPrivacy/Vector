//! A positioned voice Channel's playout: what placing and colouring each voice adds to a frame.

use std::hint::black_box;
use std::time::Instant;
use vector_core::calls::effects::{Block, Effects, FilterKind, Reverb, Room};
use vector_core::calls::spatial::{Key, Renderer, Scene, Spot};
use vector_core::calls::FRAME;

const FRAMES: usize = 500;

fn filter(kind: FilterKind, hz: f32) -> Block {
    Block::Filter { kind, hz, q: 0.8, gain_db: 0.0 }
}

pub fn playout() {
    let speech: [i16; FRAME] = std::array::from_fn(|i| ((i as f32 * 0.023).sin() * 6000.0 + (i as f32 * 0.31).sin() * 2000.0) as i16);
    let radio = [
        filter(FilterKind::HighPass, 500.0),
        filter(FilterKind::LowPass, 3000.0),
        Block::Distortion { amount: 0.5 },
        Block::Noise { hiss: 0.2, crackle: 0.3 },
    ];
    // The dearest chain the budget allows.
    let dearest = [
        Block::Pitch { ratio: 0.8 },
        Block::Modulation { rate_hz: 3.0, depth_ms: 4.0, mix: 0.5 },
        Block::Modulation { rate_hz: 0.4, depth_ms: 6.0, mix: 0.5 },
        filter(FilterKind::LowPass, 3000.0),
        Block::Distortion { amount: 0.5 },
        Block::Delay { time_ms: 90.0, feedback: 0.5, mix: 0.4 },
        Block::Delay { time_ms: 410.0, feedback: 0.3, mix: 0.3 },
        Block::Reverb(Reverb::default()),
    ];
    println!("per 20 ms frame, decoding excluded");
    for (name, chain) in [("placed", &[][..]), ("radio", &radio[..]), ("dearest chain", &dearest[..])] {
        let fx = Effects { room: 0.3, ..Effects::chain(chain) };
        for voices in [1usize, 6, 15, 40] {
            let mut scene = Scene::new(2.0, 40.0);
            let keys: Vec<Key> = (0..voices).map(|i| [i as u8; 32]).collect();
            for (i, k) in keys.iter().enumerate() {
                let a = i as f32;
                scene.spots.insert(*k, Spot::At { position: [a.sin() * 8.0, 0.0, a.cos() * 8.0], reach: 1.0 });
                scene.effects.insert(*k, fx);
            }
            let mut renderers: Vec<Renderer> = (0..voices).map(|_| Renderer::default()).collect();
            let mut room = Room::default();
            let (mut mix, mut send) = ([0i32; FRAME * 2], [0f32; FRAME]);
            let start = Instant::now();
            for _ in 0..FRAMES {
                mix.fill(0);
                send.fill(0.0);
                for (r, k) in renderers.iter_mut().zip(&keys) {
                    r.mix(black_box(&speech), scene.cue(k), 1.0, &mut mix, &mut send);
                }
                room.mix(&send, scene.room, &mut mix);
                black_box(&mix);
            }
            let us = start.elapsed().as_secs_f64() * 1e6 / FRAMES as f64;
            println!("  {name:<13} {voices:>2} voices  {us:>7.1} µs  {:>5.2}% of a core", us / 200.0);
        }
    }
}
