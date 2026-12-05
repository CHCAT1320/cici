#[cfg(not(target_family = "wasm"))]
use std::path::Path;

use crate::math::Vec3;
use crate::{msg, Result};

#[derive(Clone, Debug, Default)]
pub struct Model {
    pub vertices: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
}

impl Model {
    pub fn from_obj(text: &str) -> Result<Self> {
        let mut vertices = Vec::new();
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
                Some("f") => {
                    let mut face = Vec::new();
                    for part in parts {
                        let index = part.split('/').next().unwrap_or(part);
                        let index = index
                            .parse::<i64>()
                            .map_err(|_| msg(format!("bad OBJ face index on line {}", line_no + 1)))?;
                        let index = if index < 0 {
                            vertices.len() as i64 + index
                        } else {
                            index - 1
                        };
                        if index < 0 || index as usize >= vertices.len() {
                            return Err(msg(format!(
                                "OBJ face index out of range on line {}",
                                line_no + 1
                            )));
                        }
                        face.push(index as u32);
                    }
                    for i in 1..face.len().saturating_sub(1) {
                        triangles.push([face[0], face[i], face[i + 1]]);
                    }
                }
                _ => {}
            }
        }
        Ok(Self { vertices, triangles })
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
