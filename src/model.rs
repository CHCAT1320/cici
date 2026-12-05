#[cfg(not(target_family = "wasm"))]
use std::path::Path;

use crate::math::{Vec2, Vec3};
use crate::{msg, Result};

#[derive(Clone, Debug)]
pub struct ModelTriangle {
    pub indices: [u32; 3],
    pub uvs: [Vec2; 3],
    pub normal: Vec3,
}

#[derive(Clone, Debug, Default)]
pub struct Model {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub triangles: Vec<ModelTriangle>,
}

impl Model {
    pub fn from_obj(text: &str) -> Result<Self> {
        let mut vertices = Vec::new();
        let mut normals = Vec::new();
        let mut uvs = Vec::new();
        let mut triangles = Vec::new();

        for (line_no, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            match parts.next() {
                Some("v") => {
                    let x = parse_float(parts.next(), line_no)?;
                    let y = parse_float(parts.next(), line_no)?;
                    let z = parse_float(parts.next(), line_no)?;
                    vertices.push(Vec3::new(x, y, z));
                }
                Some("vt") => {
                    let u = parse_float(parts.next(), line_no)?;
                    let v = parse_float(parts.next(), line_no)?;
                    uvs.push(Vec2::new(u, v));
                }
                Some("vn") => {
                    let x = parse_float(parts.next(), line_no)?;
                    let y = parse_float(parts.next(), line_no)?;
                    let z = parse_float(parts.next(), line_no)?;
                    normals.push(Vec3::new(x, y, z));
                }
                Some("f") => {
                    let mut face = Vec::new();
                    for part in parts {
                        let mut fields = part.split('/');
                        let vi = parse_index(fields.next(), vertices.len(), line_no)?;
                        let ti = fields
                            .next()
                            .filter(|s| !s.is_empty())
                            .map(|s| parse_index(Some(s), uvs.len(), line_no))
                            .transpose()?;
                        let ni = fields
                            .next()
                            .filter(|s| !s.is_empty())
                            .map(|s| parse_index(Some(s), normals.len(), line_no))
                            .transpose()?;
                        face.push((vi, ti, ni));
                    }
                    for i in 1..face.len().saturating_sub(1) {
                        let corners = [face[0], face[i], face[i + 1]];
                        let a = vertices[corners[0].0];
                        let b = vertices[corners[1].0];
                        let c = vertices[corners[2].0];
                        let normal = corners[2]
                            .2
                            .map(|index| normals[index])
                            .unwrap_or_else(|| (b - a).cross(c - a).normalize());
                        let uv = [
                            corners[0].1.map(|index| uvs[index]).unwrap_or(Vec2::ZERO),
                            corners[1].1.map(|index| uvs[index]).unwrap_or(Vec2::ZERO),
                            corners[2].1.map(|index| uvs[index]).unwrap_or(Vec2::ZERO),
                        ];
                        triangles.push(ModelTriangle {
                            indices: [corners[0].0 as u32, corners[1].0 as u32, corners[2].0 as u32],
                            uvs: uv,
                            normal,
                        });
                    }
                }
                _ => {}
            }
        }
        Ok(Self {
            vertices,
            normals,
            uvs,
            triangles,
        })
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let text = std::fs::read_to_string(crate::path::resolve(path))?;
        Self::from_obj(&text)
    }
}

fn parse_float(value: Option<&str>, line: usize) -> Result<f32> {
    value
        .ok_or_else(|| msg(format!("missing OBJ coordinate on line {}", line + 1)))?
        .parse()
        .map_err(|_| msg(format!("bad OBJ coordinate on line {}", line + 1)))
}

fn parse_index(value: Option<&str>, count: usize, line: usize) -> Result<usize> {
    let value = value.ok_or_else(|| msg(format!("missing OBJ index on line {}", line + 1)))?;
    let index = value
        .parse::<i64>()
        .map_err(|_| msg(format!("bad OBJ index on line {}", line + 1)))?;
    let index = if index < 0 {
        count as i64 + index
    } else {
        index - 1
    };
    if index < 0 || index as usize >= count {
        return Err(msg(format!(
            "OBJ index out of range on line {}",
            line + 1
        )));
    }
    Ok(index as usize)
}
