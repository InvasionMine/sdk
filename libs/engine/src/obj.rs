//! Wavefront OBJ models, read as faces of four corners;
//! whoever asked puts them into its own space and gives the materials their textures.

/// Bytes of one file, and faces it may have.
pub const MAX_FILE: usize = 1 << 20;
pub const MAX_FACES: usize = 8192;
/// How far from the origin a corner may be.
const FAR: f32 = 4096.0;

/// A flat face. The last corner of a triangle is there twice.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    /// Counter-clockwise seen from the front, y up, in the units of the file.
    pub corners: [[f32; 3]; 4],
    /// 0 to 1 inside the texture, v down.
    pub uvs: [[f32; 2]; 4],
    /// Out of the front, of length 1.
    pub normal: [f32; 3],
    /// `usemtl`; empty before the first.
    pub material: String,
    /// `o` or `g`; empty before the first.
    pub group: String,
}

fn numbers<const N: usize>(words: &[&str]) -> Option<[f32; N]> {
    let mut out = [0.0; N];
    for (value, word) in out.iter_mut().zip(words) {
        *value = word.parse().ok().filter(|v: &f32| v.abs() <= FAR)?;
    }
    (words.len() >= N).then_some(out)
}

/// The place of an index, which counts from 1, or back from the last one when it is negative.
fn place(word: &str, count: usize) -> Option<usize> {
    let index: i64 = word.parse().ok()?;
    let at = match index {
        0 => return None,
        1.. => index - 1,
        _ => count as i64 + index,
    };
    usize::try_from(at).ok().filter(|at| *at < count)
}

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// The way a face looks, from its diagonals; nothing for one without an area.
fn normal(c: &[[f32; 3]; 4]) -> Option<[f32; 3]> {
    let (a, b) = (minus(c[2], c[0]), minus(c[3], c[1]));
    let n = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let length = n.iter().map(|v| v * v).sum::<f32>().sqrt();
    (length > 1e-12).then(|| n.map(|v| v / length))
}

/// The faces of a file, or what is wrong with it and where.
pub fn parse(text: &str) -> Result<Vec<Face>, String> {
    if text.len() > MAX_FILE {
        return Err(format!("larger than {} KiB", MAX_FILE >> 10));
    }
    let (mut corners, mut textures) = (Vec::new(), Vec::new());
    let (mut material, mut group) = (String::new(), String::new());
    let mut faces = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((&word, rest)) = words.split_first() else {
            continue;
        };
        let bad = |why: &str| format!("line {}: {why}", n + 1);
        match word {
            "v" => corners.push(numbers::<3>(rest).ok_or_else(|| bad("three numbers"))?),
            "vt" => {
                let [u, v] = numbers::<2>(rest).ok_or_else(|| bad("two numbers"))?;
                textures.push([u, 1.0 - v]);
            }
            "usemtl" => material = rest.first().copied().unwrap_or_default().to_owned(),
            "o" | "g" => group = rest.first().copied().unwrap_or_default().to_owned(),
            "f" => {
                let mut around = Vec::with_capacity(rest.len());
                for corner in rest {
                    let mut parts = corner.split('/');
                    let at = parts.next().and_then(|w| place(w, corners.len()));
                    let at = at.ok_or_else(|| bad("a corner that is not there"))?;
                    let uv = match parts.next().filter(|w| !w.is_empty()) {
                        Some(w) => place(w, textures.len())
                            .map(|at| textures[at])
                            .ok_or_else(|| bad("a texture corner that is not there"))?,
                        None => [0.0; 2],
                    };
                    around.push((corners[at], uv));
                }
                if around.len() < 3 {
                    return Err(bad("a face has at least three corners"));
                }
                // Four corners stay one face; more become a fan.
                let pieces: Vec<[usize; 4]> = match around.len() {
                    4 => vec![[0, 1, 2, 3]],
                    many => (2..many).map(|i| [0, i - 1, i, i]).collect(),
                };
                for piece in pieces {
                    let corners = piece.map(|i| around[i].0);
                    let Some(normal) = normal(&corners) else {
                        continue;
                    };
                    faces.push(Face {
                        corners,
                        uvs: piece.map(|i| around[i].1),
                        normal,
                        material: material.clone(),
                        group: group.clone(),
                    });
                }
                if faces.len() > MAX_FACES {
                    return Err(format!("more than {MAX_FACES} faces"));
                }
            }
            _ => {}
        }
    }
    match faces.is_empty() {
        true => Err("it has no faces".into()),
        false => Ok(faces),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PYRAMID: &str = "# a roof\nmtllib a.mtl\no roof\nv 0 0 0\nv 1 0 0\nv 1 0 1\nv 0 0 1\n\
        v 0.5 1 0.5\nvt 0 0\nvt 1 0\nvt 0.5 1\nusemtl tiles\nf 4/1 3/2 5/3\nf 3/1 2/2 5/3\n\
        usemtl floor\ng base\nf -5 -4 -3 -2\n";

    #[test]
    fn faces_have_materials_groups_and_normals() {
        let faces = parse(PYRAMID).unwrap();
        assert_eq!(faces.len(), 3);
        let side = &faces[0];
        assert_eq!(
            (side.material.as_str(), side.group.as_str()),
            ("tiles", "roof")
        );
        assert_eq!(side.corners[2], side.corners[3], "a triangle");
        assert_eq!(side.uvs[0], [0.0, 1.0], "v goes down");
        assert!(
            side.normal[1] > 0.4 && side.normal[2] > 0.8,
            "{:?}",
            side.normal
        );
        let floor = &faces[2];
        assert_eq!(
            (floor.material.as_str(), floor.group.as_str()),
            ("floor", "base")
        );
        assert_eq!(floor.normal, [0.0, -1.0, 0.0]);
    }

    #[test]
    fn many_corners_become_a_fan_and_bad_files_are_refused() {
        let six = "v 0 0 0\nv 1 0 0\nv 2 1 0\nv 1 2 0\nv 0 2 0\nv -1 1 0\nf 1 2 3 4 5 6\n";
        assert_eq!(parse(six).unwrap().len(), 4);
        for bad in [
            "",
            "v 0 0 0\nf 1 1 1\n",
            "v 0 0 0\nf 1 2 3\n",
            "v a b c\n",
            "v 0 0\n",
            "v 0 0 0\nv 1 0 0\nf 1 2\n",
            "v 1e30 0 0\n",
        ] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
    }
}
