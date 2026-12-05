use std::collections::HashMap;
use std::sync::Arc;

use fontdue::{Font as FdFont, FontSettings};

use crate::color::Color;
use crate::math::{Vec2, ViewTransform};
use crate::renderer::{GpuTexture, Instance, Renderer, SpriteInstance, KIND_TEXTURE};
use crate::{msg, Result};

const ATLAS_SIZE: u32 = 2048;
const EMBEDDED_FONT: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FontId(pub(crate) usize);

struct CachedGlyph {
    texture: Arc<GpuTexture>,
    uv0: [f32; 2],
    uv1: [f32; 2],
    width: f32,
    height: f32,
    xmin: f32,
    ymin: f32,
    advance: f32,
}

struct GlyphAtlas {
    texture: Arc<GpuTexture>,
    size: u32,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
}

impl GlyphAtlas {
    fn new(renderer: &mut Renderer) -> Self {
        let texture = renderer.new_texture(
            ATLAS_SIZE,
            ATLAS_SIZE,
            wgpu::TextureFormat::Rgba8Unorm,
            None,
            "cici font atlas",
        );
        Self {
            texture,
            size: ATLAS_SIZE,
            cursor_x: 0,
            cursor_y: 0,
            row_height: 0,
        }
    }

    fn alloc(&mut self, width: u32, height: u32) -> Option<(u32, u32)> {
        let padded_w = width + 2;
        let padded_h = height + 2;
        if padded_w > self.size {
            return None;
        }
        if self.cursor_x + padded_w > self.size {
            self.cursor_x = 0;
            self.cursor_y += self.row_height;
            self.row_height = 0;
        }
        if self.cursor_y + padded_h > self.size {
            return None;
        }
        let pos = (self.cursor_x, self.cursor_y);
        self.cursor_x += padded_w;
        self.row_height = self.row_height.max(padded_h);
        Some(pos)
    }
}

pub(crate) struct Font {
    data: FdFont,
    atlas: GlyphAtlas,
    glyphs: HashMap<(char, u32), CachedGlyph>,
    layouts: HashMap<TextKey, Arc<Vec<CachedPlacement>>>,
}

#[derive(Hash, PartialEq, Eq)]
struct TextKey {
    text: String,
    px: u32,
    aspect: u32,
    spacing: u32,
}

struct CachedPlacement {
    center: Vec2,
    size: Vec2,
    uv0: [f32; 2],
    uv1: [f32; 2],
    texture: Arc<GpuTexture>,
}

impl Font {
    pub(crate) fn from_bytes(renderer: &mut Renderer, bytes: Vec<u8>) -> Result<Font> {
        let data = FdFont::from_bytes(bytes, FontSettings::default())
            .map_err(|e| msg(format!("failed to parse font: {e}")))?;
        Ok(Font {
            data,
            atlas: GlyphAtlas::new(renderer),
            glyphs: HashMap::new(),
            layouts: HashMap::new(),
        })
    }

    pub(crate) fn load_default(renderer: &mut Renderer) -> Option<Font> {
        #[cfg(not(target_family = "wasm"))]
        {
            for path in default_font_paths() {
                if let Ok(bytes) = std::fs::read(path) {
                    if let Ok(font) = Self::from_bytes(renderer, bytes) {
                        return Some(font);
                    }
                }
            }
        }

        Self::from_bytes(renderer, EMBEDDED_FONT.to_vec()).ok()
    }

    fn advance(&self, c: char, px: f32) -> f32 {
        self.data.metrics(c, px).advance_width
    }

    fn glyph(&mut self, renderer: &mut Renderer, c: char, px: f32) -> Option<&CachedGlyph> {
        let key = (c, px as u32);
        if !self.glyphs.contains_key(&key) {
            let (metrics, bitmap) = self.data.rasterize(c, px);
            let width = metrics.width as u32;
            let height = metrics.height as u32;

            if width == 0 || height == 0 {
                self.glyphs.insert(
                    key,
                    CachedGlyph {
                        texture: self.atlas.texture.clone(),
                        uv0: [0.0, 0.0],
                        uv1: [0.0, 0.0],
                        width: 0.0,
                        height: 0.0,
                        xmin: metrics.xmin as f32,
                        ymin: metrics.ymin as f32,
                        advance: metrics.advance_width,
                    },
                );
                return self.glyphs.get(&key);
            }

            let mut placed = self.atlas.alloc(width, height);
            if placed.is_none() {
                self.atlas = GlyphAtlas::new(renderer);
                self.glyphs.clear();
                self.layouts.clear();
                placed = self.atlas.alloc(width, height);
            }

            if let Some((atlas_x, atlas_y)) = placed {
                let mut rgba = vec![0u8; (width * height * 4) as usize];
                for (i, coverage) in bitmap.iter().take((width * height) as usize).enumerate() {
                    rgba[i * 4] = 255;
                    rgba[i * 4 + 1] = 255;
                    rgba[i * 4 + 2] = 255;
                    rgba[i * 4 + 3] = *coverage;
                }

                let x = atlas_x + 1;
                let y = atlas_y + 1;
                renderer.upload_rgba(&self.atlas.texture, x, y, width, height, &rgba);

                let tex_w = self.atlas.texture.width as f32;
                let tex_h = self.atlas.texture.height as f32;
                self.glyphs.insert(
                    key,
                    CachedGlyph {
                        texture: self.atlas.texture.clone(),
                        uv0: [x as f32 / tex_w, y as f32 / tex_h],
                        uv1: [(x + width) as f32 / tex_w, (y + height) as f32 / tex_h],
                        width: width as f32,
                        height: height as f32,
                        xmin: metrics.xmin as f32,
                        ymin: metrics.ymin as f32,
                        advance: metrics.advance_width,
                    },
                );
            }
        }
        self.glyphs.get(&key)
    }

    fn layout(
        &mut self,
        renderer: &mut Renderer,
        text: &str,
        px: f32,
        aspect: f32,
        letter_spacing: f32,
    ) -> Option<Arc<Vec<CachedPlacement>>> {
        let key = TextKey {
            text: text.to_owned(),
            px: px as u32,
            aspect: aspect.to_bits(),
            spacing: letter_spacing.to_bits(),
        };
        if let Some(cached) = self.layouts.get(&key) {
            return Some(cached.clone());
        }
        if self.layouts.len() > 256 {
            self.layouts.clear();
        }
        let line_metrics = self.data.horizontal_line_metrics(px)?;
        let mut baseline = line_metrics.ascent;
        let mut placements = Vec::new();
        for line in text.split('\n') {
            let mut pen = 0.0;
            for ch in line.chars() {
                if ch == '\r' {
                    continue;
                }
                if ch == '\t' {
                    pen += self.advance(' ', px) * 4.0 * aspect + letter_spacing;
                    continue;
                }
                match self.glyph(renderer, ch, px) {
                    Some(g) => {
                        if g.width > 0.0 && g.height > 0.0 {
                            placements.push(CachedPlacement {
                                center: Vec2::new(
                                    pen + g.xmin * aspect + g.width * aspect * 0.5,
                                    baseline - g.ymin - g.height * 0.5,
                                ),
                                size: Vec2::new(g.width * aspect, g.height),
                                uv0: g.uv0,
                                uv1: g.uv1,
                                texture: g.texture.clone(),
                            });
                        }
                        pen += g.advance * aspect + letter_spacing;
                    }
                    None => pen += px * 0.5 * aspect + letter_spacing,
                }
            }
            baseline += line_metrics.new_line_size;
        }
        let placements = Arc::new(placements);
        self.layouts.insert(key, placements.clone());
        Some(placements)
    }

    pub(crate) fn draw(
        &mut self,
        renderer: &mut Renderer,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        aspect: f32,
        rotation: f32,
        letter_spacing: f32,
        color: Color,
        view: ViewTransform,
        clip: [f32; 4],
        depth: f32,
        sprite: bool,
        cull: Option<(f32, f32)>,
    ) {
        let px = size.max(1.0).round();
        let Some(placements) = self.layout(renderer, text, px, aspect, letter_spacing) else {
            return;
        };
        let color = color.to_array();

        for placement in placements.iter() {
            let local = placement.center;
            let center = if rotation == 0.0 {
                view.point(Vec2::new(x, y) + local)
            } else {
                let cs = rotation.cos();
                let sn = rotation.sin();
                let rotated = Vec2::new(
                    local.x * cs - local.y * sn,
                    local.x * sn + local.y * cs,
                );
                view.point(Vec2::new(x, y) + rotated)
            };
            let glyph_size = view.size(placement.size);
            if let Some((screen_w, screen_h)) = cull {
                let half = glyph_size * 0.5;
                if center.x + half.x < -1.0
                    || center.x - half.x > screen_w + 1.0
                    || center.y + half.y < -1.0
                    || center.y - half.y > screen_h + 1.0
                {
                    continue;
                }
            }
            if sprite {
                renderer.push_sprite(
                    &placement.texture,
                    SpriteInstance::new(
                        center.to_array(),
                        glyph_size.to_array(),
                        placement.uv0,
                        placement.uv1,
                        color,
                        rotation + view.rotation,
                        clip,
                    ),
                );
            } else {
                renderer.push(
                    &placement.texture,
                    Instance {
                        center: center.to_array(),
                        size: glyph_size.to_array(),
                        uv0: placement.uv0,
                        uv1: placement.uv1,
                        color,
                        radius: 0.0,
                        kind: KIND_TEXTURE,
                        border: 0.0,
                        rotation: rotation + view.rotation,
                        clip,
                        depth,
                        tri_uv0: [0.0, 0.0],
                        tri_uv1: [0.0, 0.0],
                        tri_uv2: [0.0, 0.0],
                    },
                );
            }
        }
    }

    pub(crate) fn measure(&self, text: &str, size: f32) -> (f32, f32) {
        let px = size.max(1.0).round();
        let line_metrics = match self.data.horizontal_line_metrics(px) {
            Some(m) => m,
            None => return (0.0, 0.0),
        };
        let mut max_width: f32 = 0.0;
        let mut lines = 0u32;
        for line in text.split('\n') {
            lines += 1;
            let mut width = 0.0;
            for ch in line.chars() {
                if ch == '\r' {
                    continue;
                }
                if ch == '\t' {
                    width += self.advance(' ', px) * 4.0;
                } else {
                    width += self.advance(ch, px);
                }
            }
            max_width = max_width.max(width);
        }
        (max_width, line_metrics.new_line_size * lines.max(1) as f32)
    }
}

#[cfg(not(target_family = "wasm"))]
fn default_font_paths() -> &'static [&'static str] {
    #[cfg(windows)]
    {
        &[
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "C:\\Windows\\Fonts\\arial.ttf",
            "C:\\Windows\\Fonts\\calibri.ttf",
            "C:\\Windows\\Fonts\\tahoma.ttf",
            "C:\\Windows\\Fonts\\consola.ttf",
        ]
    }
    #[cfg(target_os = "macos")]
    {
        &[
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
            "/System/Library/Fonts/SFNS.ttf",
        ]
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        ]
    }
    #[cfg(not(any(windows, unix, target_os = "macos")))]
    {
        &[]
    }
}
