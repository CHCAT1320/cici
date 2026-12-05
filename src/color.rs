#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const TRANSPARENT: Color = Color::new(0.0, 0.0, 0.0, 0.0);
    pub const BLACK: Color = Color::new(0.0, 0.0, 0.0, 1.0);
    pub const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);
    pub const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
    pub const GREEN: Color = Color::new(0.0, 1.0, 0.0, 1.0);
    pub const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);
    pub const YELLOW: Color = Color::new(1.0, 1.0, 0.0, 1.0);
    pub const ORANGE: Color = Color::new(1.0, 0.6, 0.0, 1.0);
    pub const PURPLE: Color = Color::new(0.5, 0.0, 0.5, 1.0);
    pub const PINK: Color = Color::new(1.0, 0.4, 0.7, 1.0);
    pub const GRAY: Color = Color::new(0.5, 0.5, 0.5, 1.0);
    pub const DARKGRAY: Color = Color::new(0.25, 0.25, 0.25, 1.0);
    pub const LIGHTGRAY: Color = Color::new(0.75, 0.75, 0.75, 1.0);
    pub const BROWN: Color = Color::new(0.6, 0.3, 0.1, 1.0);
    pub const CYAN: Color = Color::new(0.0, 1.0, 1.0, 1.0);
    pub const MAGENTA: Color = Color::new(1.0, 0.0, 1.0, 1.0);
    pub const LIME: Color = Color::new(0.5, 1.0, 0.0, 1.0);
    pub const MAROON: Color = Color::new(0.5, 0.0, 0.0, 1.0);
    pub const NAVY: Color = Color::new(0.0, 0.0, 0.5, 1.0);
    pub const TEAL: Color = Color::new(0.0, 0.5, 0.5, 1.0);
    pub const OLIVE: Color = Color::new(0.5, 0.5, 0.0, 1.0);
    pub const SILVER: Color = Color::new(0.75, 0.75, 0.78, 1.0);
    pub const GOLD: Color = Color::new(1.0, 0.84, 0.0, 1.0);
    pub const SKYBLUE: Color = Color::new(0.42, 0.72, 1.0, 1.0);
    pub const VIOLET: Color = Color::new(0.55, 0.2, 0.9, 1.0);
    pub const DARKGREEN: Color = Color::new(0.0, 0.35, 0.0, 1.0);
    pub const DARKBLUE: Color = Color::new(0.0, 0.0, 0.35, 1.0);
    pub const DARKRED: Color = Color::new(0.35, 0.0, 0.0, 1.0);
    pub const BEIGE: Color = Color::new(0.96, 0.96, 0.86, 1.0);

    #[inline]
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    #[inline]
    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self::new(r, g, b, 1.0)
    }

    #[inline]
    pub fn from_rgba8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self::new(
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            a as f32 / 255.0,
        )
    }

    #[inline]
    pub fn from_rgb8(r: u8, g: u8, b: u8) -> Self {
        Self::from_rgba8(r, g, b, 255)
    }

    #[inline]
    pub fn from_hex(hex: u32) -> Self {
        Self::from_rgb8(
            ((hex >> 16) & 0xff) as u8,
            ((hex >> 8) & 0xff) as u8,
            (hex & 0xff) as u8,
        )
    }

    #[inline]
    pub fn from_hexa(hex: u32) -> Self {
        Self::from_rgba8(
            ((hex >> 24) & 0xff) as u8,
            ((hex >> 16) & 0xff) as u8,
            ((hex >> 8) & 0xff) as u8,
            (hex & 0xff) as u8,
        )
    }

    #[inline]
    pub fn with_alpha(self, a: f32) -> Self {
        Self::new(self.r, self.g, self.b, a)
    }

    #[inline]
    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    #[inline]
    pub fn to_rgba8(self) -> [u8; 4] {
        [
            (self.r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.b.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.a.clamp(0.0, 1.0) * 255.0).round() as u8,
        ]
    }

    #[inline]
    pub fn lerp(self, other: Color, t: f32) -> Self {
        Self::new(
            self.r + (other.r - self.r) * t,
            self.g + (other.g - self.g) * t,
            self.b + (other.b - self.b) * t,
            self.a + (other.a - self.a) * t,
        )
    }
}

impl From<[f32; 4]> for Color {
    #[inline]
    fn from(v: [f32; 4]) -> Self {
        Self::new(v[0], v[1], v[2], v[3])
    }
}

impl From<[f32; 3]> for Color {
    #[inline]
    fn from(v: [f32; 3]) -> Self {
        Self::new(v[0], v[1], v[2], 1.0)
    }
}

macro_rules! color_consts {
    ($($name:ident),* $(,)?) => {
        $(pub const $name: Color = Color::$name;)*
    };
}

color_consts!(
    TRANSPARENT,
    BLACK,
    WHITE,
    RED,
    GREEN,
    BLUE,
    YELLOW,
    ORANGE,
    PURPLE,
    PINK,
    GRAY,
    DARKGRAY,
    LIGHTGRAY,
    BROWN,
    CYAN,
    MAGENTA,
    LIME,
    MAROON,
    NAVY,
    TEAL,
    OLIVE,
    SILVER,
    GOLD,
    SKYBLUE,
    VIOLET,
    DARKGREEN,
    DARKBLUE,
    DARKRED,
    BEIGE
);

#[inline]
pub fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::rgb(r, g, b)
}

#[inline]
pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::new(r, g, b, a)
}

#[inline]
pub fn rgb8(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb8(r, g, b)
}

#[inline]
pub fn rgba8(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba8(r, g, b, a)
}

#[inline]
pub fn hex(value: u32) -> Color {
    Color::from_hex(value)
}

#[inline]
pub fn hexa(value: u32) -> Color {
    Color::from_hexa(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_colors() {
        assert_eq!(Color::from_hex(0xff0000), Color::RED);
        assert_eq!(Color::from_hex(0xffffff), Color::WHITE);
        assert_eq!(
            Color::from_hexa(0x00ff0080),
            Color::from_rgba8(0, 255, 0, 128)
        );
    }

    #[test]
    fn round_trip_rgba8() {
        let color = Color::from_rgba8(12, 34, 56, 78);
        assert_eq!(color.to_rgba8(), [12, 34, 56, 78]);
    }

    #[test]
    fn lerp_endpoints() {
        assert_eq!(Color::BLACK.lerp(Color::WHITE, 0.0), Color::BLACK);
        assert_eq!(Color::BLACK.lerp(Color::WHITE, 1.0), Color::WHITE);
    }
}
