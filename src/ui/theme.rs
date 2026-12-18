use macroquad::prelude::*;

#[derive(Copy, Clone)]
pub struct Theme {
    pub name: &'static str,
    pub background: Color,
    pub cars: [Color; 4],
    pub ink: Color,
    pub light: f32,
}

pub(super) fn mix(from: Color, to: Color, amount: f32) -> Color {
    from.to_vec().lerp(to.to_vec(), amount).to_array().into()
}

impl Theme {
    pub fn new(index: usize) -> Self {
        let (name, bg, left, right) = match index {
            1 => ("Paper", 0xF4F6FA, 0xE23D47, 0x1767D6),
            2 => ("Mint", 0x102521, 0x54E6B1, 0xFFCE73),
            3 => ("Monochrome", 0x111111, 0xFFFFFF, 0xB9B9B9),
            4 => ("Sunset", 0x251828, 0xFF9068, 0xD6A0FF),
            5 => ("Ocean", 0x081D32, 0x40E0D0, 0xFFDB70),
            _ => ("Midnight", 0x10131C, 0xFF665E, 0x55C8FF),
        };
        let (third, fourth) = match index {
            1 => (0x23835B, 0x9450B6),
            2 | 5 => (0xFF86AC, 0x8CAEFF),
            3 => (0x888888, 0x676767),
            4 => (0x6CD9AD, 0x7ACFFF),
            _ => (0x85DE91, 0xE1A0FF),
        };
        Self {
            name,
            background: Color::from_hex(bg),
            cars: [left, right, third, fourth].map(Color::from_hex),
            ink: Color::from_hex(if index == 1 { 0x131E31 } else { 0xF7F9FF }),
            light: if index == 1 { 1. } else { 0. },
        }
    }
    pub fn tone(self, fraction: f32) -> Color {
        mix(self.background, self.ink, fraction)
    }
    pub fn surface(self) -> Color {
        let base = mix(self.tone(0.075), WHITE, self.light);
        Color {
            a: 0.53 - 0.16 * self.light,
            ..base
        }
    }
    pub fn accent_ink(self) -> Color {
        mix(Color::from_hex(0x0B1422), WHITE, self.light)
    }
}
