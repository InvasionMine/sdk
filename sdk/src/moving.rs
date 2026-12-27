//! Turns and places of bodies (`api::moving`): what a mod counts with before `moving::set_places`.

use crate::api::moving::{Place, Turn};
use crate::api::types::Vec3;

impl Turn {
    /// No turn.
    pub const NONE: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// By `degrees` about an axis, which need not be of length 1, against the clock when it points at
    /// whoever looks.
    pub fn about(axis: Vec3, degrees: f64) -> Self {
        let length = (axis.x * axis.x + axis.y * axis.y + axis.z * axis.z).sqrt();
        if length == 0.0 {
            return Self::NONE;
        }
        let (sin, cos) = (degrees.to_radians() / 2.0).sin_cos();
        Self {
            x: axis.x / length * sin,
            y: axis.y / length * sin,
            z: axis.z / length * sin,
            w: cos,
        }
    }

    pub fn about_x(degrees: f64) -> Self {
        Self::about(vec3(1.0, 0.0, 0.0), degrees)
    }

    pub fn about_y(degrees: f64) -> Self {
        Self::about(vec3(0.0, 1.0, 0.0), degrees)
    }

    pub fn about_z(degrees: f64) -> Self {
        Self::about(vec3(0.0, 0.0, 1.0), degrees)
    }

    /// This turn and then another one.
    pub fn then(self, next: Self) -> Self {
        let (a, b) = (next, self);
        Self {
            x: a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
            y: a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
            z: a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
            w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
        }
    }

    /// The turn back.
    pub fn back(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }

    pub fn apply(self, v: Vec3) -> Vec3 {
        let q = vec3(self.x, self.y, self.z);
        let t = cross(&q, &v);
        let t = vec3(t.x * 2.0, t.y * 2.0, t.z * 2.0);
        let u = cross(&q, &t);
        vec3(
            v.x + self.w * t.x + u.x,
            v.y + self.w * t.y + u.y,
            v.z + self.w * t.z + u.z,
        )
    }
}

impl Place {
    /// Of a body whose block `0 0 0` has its lower corner at `corner` while it is not turned, turned about
    /// the middle of that block.
    pub fn around(corner: Vec3, rotation: Turn) -> Self {
        Self {
            position: vec3(corner.x + 0.5, corner.y + 0.5, corner.z + 0.5),
            rotation,
            pivot: vec3(0.5, 0.5, 0.5),
            scale: vec3(1.0, 1.0, 1.0),
        }
    }

    /// Where a point of the body is in the world.
    pub fn to_world(&self, point: Vec3) -> Vec3 {
        let (p, c, s) = (&self.position, &self.pivot, &self.scale);
        let turned = self.rotation.apply(vec3(
            (point.x - c.x) * s.x,
            (point.y - c.y) * s.y,
            (point.z - c.z) * s.z,
        ));
        vec3(p.x + turned.x, p.y + turned.y, p.z + turned.z)
    }

    /// The point of the body that is at a point of the world.
    pub fn to_body(&self, point: Vec3) -> Vec3 {
        let (p, c, s) = (&self.position, &self.pivot, &self.scale);
        let from = vec3(point.x - p.x, point.y - p.y, point.z - p.z);
        let turned = self.rotation.back().apply(from);
        vec3(
            c.x + turned.x / s.x,
            c.y + turned.y / s.y,
            c.z + turned.z / s.z,
        )
    }
}

fn vec3(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3 { x, y, z }
}

fn cross(a: &Vec3, b: &Vec3) -> Vec3 {
    vec3(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: [f64; 3]) {
        let far = (a.x - b[0]).abs() + (a.y - b[1]).abs() + (a.z - b[2]).abs();
        assert!(far < 1.0e-12, "{a:?} is not {b:?}");
    }

    #[test]
    fn a_quarter_turn_about_y_takes_east_to_north() {
        close(
            Turn::about_y(90.0).apply(vec3(1.0, 0.0, 0.0)),
            [0.0, 0.0, -1.0],
        );
        let both = Turn::about_y(90.0).then(Turn::about_x(90.0));
        close(both.apply(vec3(1.0, 0.0, 0.0)), [0.0, 1.0, 0.0]);
    }

    #[test]
    fn a_place_goes_there_and_back() {
        let place = Place::around(vec3(10.0, 64.0, -3.0), Turn::about_y(90.0));
        let there = place.to_world(vec3(2.5, 0.5, 0.5));
        close(there, [10.5, 64.5, -4.5]);
        close(place.to_body(there), [2.5, 0.5, 0.5]);
    }
}
