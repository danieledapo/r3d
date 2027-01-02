use std::f64::consts::PI;

use crate::{Vec3, ray::Ray};

/// Projection mode used by [`Camera`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Projection {
    /// Perspective projection parameterized by vertical field of view in degrees.
    Perspective { fovy: f64 },
    /// Orthographic projection parameterized by visible world height.
    Orthographic { height: f64 },
}

/// A camera supporting both ray casting (for raymarching) and world-to-screen
/// projection (for projecting 3D tangents and surface-space paths).
///
/// Screen coordinates place `(0, 0)` at the top-left and `(width, height)` at
/// the bottom-right, matching SVG conventions.
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    position: Vec3,
    target: Vec3,
    /// Unit right axis.
    u: Vec3,
    /// Unit up axis.
    v: Vec3,
    /// Unit forward axis.
    w: Vec3,
    projection: Projection,
}

impl Camera {
    /// Create a perspective camera at `position` looking toward `target`.
    pub fn look_at(position: Vec3, target: Vec3, vup: Vec3, fovy: f64) -> Self {
        Self::with_projection(position, target, vup, Projection::Perspective { fovy })
    }

    /// Create an orthographic camera at `position` looking toward `target`.
    pub fn look_at_ortho(position: Vec3, target: Vec3, vup: Vec3, height: f64) -> Self {
        Self::with_projection(position, target, vup, Projection::Orthographic { height })
    }

    /// Create a camera with an explicit [`Projection`].
    pub fn with_projection(
        position: Vec3,
        target: Vec3,
        vup: Vec3,
        projection: Projection,
    ) -> Self {
        let w = (target - position).normalized();
        let u = w.cross(vup).normalized();
        let v = u.cross(w).normalized();

        Self {
            position,
            target,
            u,
            v,
            w,
            projection,
        }
    }

    pub fn position(&self) -> Vec3 {
        self.position
    }

    pub fn target(&self) -> Vec3 {
        self.target
    }

    pub fn right(&self) -> Vec3 {
        self.u
    }

    pub fn up(&self) -> Vec3 {
        self.v
    }

    pub fn forward(&self) -> Vec3 {
        self.w
    }

    pub fn projection(&self) -> Projection {
        self.projection
    }

    /// Cast a ray through screen coordinates `(x, y)` in a viewport of
    /// `(width, height)`.
    pub fn cast_ray(&self, x: f64, y: f64, width: f64, height: f64) -> Ray {
        let aspect = width / height;
        let ndcx = (x / width) * 2.0 - 1.0;
        let ndcy = 1.0 - (y / height) * 2.0;

        match self.projection {
            Projection::Perspective { fovy } => {
                let m = 1.0 / (fovy * PI / 360.0).tan();
                let dir = (self.u * (ndcx * aspect) + self.v * ndcy + self.w * m).normalized();
                Ray::new(self.position, dir)
            }
            Projection::Orthographic { height: world_h } => {
                let half_h = world_h * 0.5;
                let half_w = half_h * aspect;
                let origin = self.position + self.u * (ndcx * half_w) + self.v * (ndcy * half_h);
                Ray::new(origin, self.w)
            }
        }
    }

    /// Project a 3D world-space point into screen coordinates `(x, y)`.
    /// Returns `None` if the point lies behind the camera plane.
    pub fn project(&self, p: Vec3, width: f64, height: f64) -> Option<[f64; 2]> {
        let aspect = width / height;
        let rel = p - self.position;
        let depth = rel.dot(self.w);

        let (ndcx, ndcy) = match self.projection {
            Projection::Perspective { fovy } => {
                if depth <= 1e-9 {
                    return None;
                }
                let m = 1.0 / (fovy * PI / 360.0).tan();
                (
                    (rel.dot(self.u) / depth) * m / aspect,
                    (rel.dot(self.v) / depth) * m,
                )
            }
            Projection::Orthographic { height: world_h } => {
                if depth < 0.0 {
                    return None;
                }
                let half_h = world_h * 0.5;
                let half_w = half_h * aspect;
                (rel.dot(self.u) / half_w, rel.dot(self.v) / half_h)
            }
        };

        Some([(ndcx + 1.0) * 0.5 * width, (1.0 - ndcy) * 0.5 * height])
    }

    /// Analytically project a 3D [`Ray`] (direction anchored at `ray.origin`)
    /// into screen space. The returned vector is **not** normalized.
    pub fn project_ray(&self, ray: &Ray, width: f64, height: f64) -> Option<[f64; 2]> {
        let aspect = width / height;
        let half_px_w = 0.5 * width;
        let half_px_h = 0.5 * height;

        match self.projection {
            Projection::Perspective { fovy } => {
                let rel = ray.origin - self.position;
                let z = rel.dot(self.w);
                if z <= 1e-9 {
                    return None;
                }
                let m = 1.0 / (fovy * PI / 360.0).tan();
                let dz = ray.dir.dot(self.w);
                let inv_z2 = 1.0 / (z * z);
                let dndcx = (ray.dir.dot(self.u) * z - rel.dot(self.u) * dz) * inv_z2 * m / aspect;
                let dndcy = (ray.dir.dot(self.v) * z - rel.dot(self.v) * dz) * inv_z2 * m;
                Some([dndcx * half_px_w, -dndcy * half_px_h])
            }
            Projection::Orthographic { height: world_h } => {
                let half_h = world_h * 0.5;
                let half_w = half_h * aspect;
                let dndcx = ray.dir.dot(self.u) / half_w;
                let dndcy = ray.dir.dot(self.v) / half_h;
                Some([dndcx * half_px_w, -dndcy * half_px_h])
            }
        }
    }

    /// Approximate angular size of half a pixel, useful as a distance-scaled
    /// raymarching epsilon.
    pub fn pixel_cone_eps(&self, height: f64) -> f64 {
        match self.projection {
            Projection::Perspective { fovy } => (fovy * PI / 360.0).tan() / (height.max(1.0) * 0.5),
            Projection::Orthographic { .. } => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::v3;

    use super::*;

    #[test]
    fn perspective_cast_and_project_roundtrip() {
        let cam = Camera::look_at(v3(0, -10, 4), v3(0, 0, 0), v3(0, 0, 1), 45.0);
        let (w, h) = (800.0, 600.0);

        for (px, py) in [(400.0, 300.0), (123.5, 456.25), (750.0, 50.0)] {
            let ray = cam.cast_ray(px, py, w, h);
            let p = ray.point_at(12.0);
            let proj = cam.project(p, w, h).unwrap();
            assert!(
                (proj[0] - px).abs() < 1e-6 && (proj[1] - py).abs() < 1e-6,
                "expected ({px}, {py}), got {proj:?}"
            );
        }
    }

    #[test]
    fn ortho_cast_and_project_roundtrip() {
        let cam = Camera::look_at_ortho(v3(5, -5, 5), v3(0, 0, 0), v3(0, 0, 1), 10.0);
        let (w, h) = (400.0, 200.0);

        for (px, py) in [(200.0, 100.0), (50.0, 175.0), (380.0, 20.0)] {
            let ray = cam.cast_ray(px, py, w, h);
            let p = ray.point_at(8.0);
            let proj = cam.project(p, w, h).unwrap();
            assert!(
                (proj[0] - px).abs() < 1e-6 && (proj[1] - py).abs() < 1e-6,
                "expected ({px}, {py}), got {proj:?}"
            );
        }
    }

    #[test]
    fn project_ray_matches_finite_difference() {
        let cam = Camera::look_at(v3(3, -8, 4), v3(0, 0, 0), v3(0, 0, 1), 50.0);
        let (w, h) = (640.0, 480.0);
        let origin = v3(1.2, -0.5, 0.7);
        let dir = v3(0.3, 0.7, -0.2).normalized();
        let eps = 1e-5;

        let p0 = cam.project(origin, w, h).unwrap();
        let p1 = cam.project(origin + dir * eps, w, h).unwrap();
        let fd = [(p1[0] - p0[0]) / eps, (p1[1] - p0[1]) / eps];
        let analytic = cam.project_ray(&Ray::new(origin, dir), w, h).unwrap();

        assert!((fd[0] - analytic[0]).abs() < 1e-3);
        assert!((fd[1] - analytic[1]).abs() < 1e-3);
    }

    #[test]
    fn points_behind_camera_return_none() {
        let cam = Camera::look_at(v3(0, -10, 0), v3(0, 0, 0), v3(0, 0, 1), 45.0);
        assert!(cam.project(v3(0, -15, 0), 100.0, 100.0).is_none());
    }
}
