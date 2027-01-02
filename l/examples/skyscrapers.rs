use std::sync::Arc;

use rand::prelude::*;

use geo::{Aabb, Vec3, primitive::polyline::Polyline, spatial_index::Shape, v3};
use sketch_utils::opener;

use l::*;

#[derive(Debug, Clone)]
pub struct Building {
    cube: Cube,
    steps: u8,
}

impl Building {
    pub fn new(aabb: Aabb, steps: u8) -> Self {
        Self {
            cube: Cube::new(aabb),
            steps,
        }
    }
}

impl Shape for Building {
    type Intersection = f64;

    fn intersection(&self, ray: &geo::ray::Ray) -> Option<Self::Intersection> {
        self.cube.intersection(ray)
    }

    fn bbox(&self) -> Aabb {
        self.cube.bbox()
    }
}

impl Object for Building {
    fn paths(&self) -> Vec<Polyline> {
        let mut out = self.cube.paths();

        let Vec3 {
            x: x0,
            y: y0,
            z: z0,
        } = self.bbox().min();
        let Vec3 {
            x: x1,
            y: y1,
            z: z1,
        } = self.bbox().max();

        for i in 0..self.steps {
            let t = f64::from(i + 1) / f64::from(self.steps + 1);
            let dx = (x1 - x0) * t;
            let dy = (y1 - y0) * t;
            let dz = (z1 - z0) * t;

            out.push(vec![v3(x0 + dx, y0, z0), v3(x0 + dx, y0, z1)].into());
            out.push(vec![v3(x0 + dx, y1, z0), v3(x0 + dx, y1, z1)].into());

            out.push(vec![v3(x0, y0 + dy, z0), v3(x0, y0 + dy, z1)].into());
            out.push(vec![v3(x1, y0 + dy, z0), v3(x1, y0 + dy, z1)].into());

            out.push(
                vec![
                    v3(x0, y0, z0 + dz),
                    v3(x1, y0, z0 + dz),
                    v3(x1, y1, z0 + dz),
                    v3(x0, y1, z0 + dz),
                    v3(x0, y0, z0 + dz),
                ]
                .into(),
            );
        }

        out
    }
}

pub fn main() -> opener::Result<()> {
    let mut objects = vec![];

    let mut rng = rand::rng();
    for y in -10..=10 {
        for x in -10..=10 {
            if rng.random::<f64>() >= 0.8 {
                continue;
            }

            let height = rng.random_range(1..10_u8);

            let building = Building::new(
                Aabb::with_dimensions(
                    v3(f64::from(x) - 0.5, f64::from(y) - 0.5, 0.0),
                    v3(0.8, 0.8, height),
                ),
                height,
            );

            objects.push(Arc::new(building) as Arc<dyn Object>);
        }
    }

    let scene = Scene::new(objects);

    let camera = Camera::look_at(v3(5.0, -3.0, 20.0), Vec3::zero(), v3(0, 0, 1))
        .with_perspective_projection(45.0, 1.0, 0.01, 100.0);

    let cfg = Settings {
        width: 2048.0,
        height: 2048.0,
        chop_eps: 0.001,
        simplify_eps: 1.0,
    };
    let paths = render(&camera, &scene, &cfg);
    dump_svg("skyscrapers.svg", &paths, SvgSettings::new(&cfg))
        .expect("cannot save skyscrapers.svg");

    opener::open("skyscrapers.svg")
}
