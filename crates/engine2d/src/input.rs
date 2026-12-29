use miniquad::KeyCode;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    W,
    A,
    S,
    D,
    Enter,
    Escape,
    Space,
    F11,
}

#[derive(Default)]
pub struct Input {
    held: u16,
    edges: u16,
}

impl Input {
    pub fn down(&self, k: Key) -> bool {
        self.held & (1 << k as u8) != 0
    }

    /// Flanco de bajada disponible durante un único paso de simulación,
    /// incluso si se soltó la tecla antes de ese paso.
    pub fn pressed(&self, k: Key) -> bool {
        self.edges & (1 << k as u8) != 0
    }

    pub(super) fn set(&mut self, code: KeyCode, down: bool) {
        let key = match code {
            KeyCode::Up => Key::Up,
            KeyCode::Down => Key::Down,
            KeyCode::Left => Key::Left,
            KeyCode::Right => Key::Right,
            KeyCode::W => Key::W,
            KeyCode::A => Key::A,
            KeyCode::S => Key::S,
            KeyCode::D => Key::D,
            KeyCode::Enter => Key::Enter,
            KeyCode::Escape => Key::Escape,
            KeyCode::Space => Key::Space,
            KeyCode::F11 => Key::F11,
            _ => return,
        };
        let bit = 1 << key as u8;
        if down {
            self.edges |= bit & !self.held;
            self.held |= bit;
        } else {
            self.held &= !bit;
        }
    }

    pub(super) fn end_tick(&mut self) {
        self.edges = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_survive_short_taps_but_not_repeats_or_catch_up() {
        let mut input = Input::default();
        input.set(KeyCode::Space, true);
        input.set(KeyCode::W, true);
        input.set(KeyCode::Space, false);
        assert!(input.pressed(Key::Space));
        assert!(!input.down(Key::Space));
        assert!(input.pressed(Key::W));
        input.end_tick();
        input.set(KeyCode::W, true);
        assert!(input.down(Key::W));
        assert!(!input.pressed(Key::W));
        assert!(!input.pressed(Key::Space));
        input.set(KeyCode::W, false);
        input.set(KeyCode::W, true);
        assert!(input.pressed(Key::W));
    }
}
