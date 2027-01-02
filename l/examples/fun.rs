use std::sync::Arc;

use geo::{Vec3, v3};
use sketch_utils::opener;

use l::*;

pub fn main() -> opener::Result<()> {
    let fun = Grid::from_fn((-3.0, -3.0), (3.0, 3.0), 100, |x, y| {
        let x2 = x * x;
        let y2 = y * y;

        2.0 * (x2 + y2).sin() / (x2 + y2 + 0.0001)
    });

    let scene = Scene::new(vec![Arc::new(fun) as Arc<dyn Object>]);

    let camera = Camera::look_at(v3(8, 8, 10), Vec3::zero(), v3(0, 0, 1))
        .with_perspective_projection(30.0, 1.0, 0.01, 100.0);

    let cfg = Settings {
        width: 1024.0,
        height: 1024.0,
        chop_eps: 0.01,
        simplify_eps: 0.5,
    };
    let paths = render(&camera, &scene, &cfg);
    dump_svg("fun.svg", &paths, SvgSettings::new(&cfg)).expect("cannot save fun.svg");

    opener::open("fun.svg")
}
