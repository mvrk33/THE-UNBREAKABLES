//! The six superheroes, and which move belongs to which picture.

use super::*;
use super::moves::*;
use super::rig::Suited;

/// "walk:3/16", "run:2/10", "down:0.5", "sit:YAW,PITCH,OPEN,WAG,MOUTH", "wave:" the same,
/// "power:0.4" (on the way up) and "hold:3/8" (the power itself, a loop).
pub fn pose(who: &str, what: &str, v: &[f32]) -> Box<dyn Animal> {
    macro_rules! hero { ($h:ident, $t:ident) => { Box::new(Suited::new($h::$t::new(&moving(what, v, $h::rest, $h::power, $h::going)))) } }
    match who {
        "jetstride" => hero!(jetstride, Stride),
        "farglow" => hero!(farglow, Night),
        "skyline" => hero!(skyline, Sky),
        "stormwell" => hero!(stormwell, Storm),
        "daybreak" => hero!(daybreak, Day),
        "timeout" => hero!(timeout, Timeout),
        _ => panic!("no hero called {who}"),
    }
}

/// Looks at the viewer when `yaw` is 0.75, as the animals do.
fn facing(yaw: f32) -> f32 { std::f32::consts::FRAC_PI_2 - FRONT + 0.85 * (yaw - 0.75) }

fn moving(what: &str, v: &[f32], rest: fn(f32) -> Move, power: fn(f32) -> Move, going: fn(f32, bool) -> Move) -> Move {
    let calm = facing(0.75);
    match what {
        "walk" | "run" => going(v[0], what == "run"),
        "down" => going(0.0, false).to(&rest(calm), step(0.0, 1.0, v[0])),
        "power" => {
            let mut m = rest(calm).to(&power(0.0), step(0.0, 1.0, v[0]));
            m.on = step(0.45, 1.0, v[0]);
            m
        }
        "hold" => power(v[0]),
        _ => {
            let mut m = rest(facing(v[0]));
            m.nod = 0.75 * v[1] - 0.06;
            m.open = v[2];
            m.mouth = v[4];
            if what == "wave" { wave(&mut m, 0, v[3]); m.tip = 0.35 * v[3]; }
            m
        }
    }
}
