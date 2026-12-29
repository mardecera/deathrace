use crate::{HEIGHT, WIDTH};

/// Las llamadas se superponen en orden de dibujo, sin ordenar por textura.
#[derive(Default)]
pub struct Frame {
    pub(super) vertices: Vec<Vertex>,
    camera: [i32; 2],
    ticks: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Vertex {
    position: [f32; 2],
    uv: [f32; 2],
    // RGB de 8 bits y un indicador: 0 = sólido, 1 = usar el atlas.
    tint: [u8; 4],
}

impl Frame {
    pub(super) fn begin(&mut self, ticks: u64) {
        self.vertices.clear();
        self.camera = [0, 0];
        self.ticks = ticks;
    }

    /// Fija la coordenada del mundo en la esquina superior izquierda.
    /// Vuelve a (0, 0) al empezar cada dibujo.
    pub fn camera(&mut self, x: i32, y: i32) {
        self.camera = [x, y];
    }

    /// Rellena un rectángulo opaco con el color 0xRRGGBB.
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.quad([x, y, w, h], None, color);
    }

    /// Copia una región [x, y, ancho, alto] del atlas, sin filtrar.
    pub fn sprite(&mut self, x: i32, y: i32, src: [i32; 4]) {
        self.quad([x, y, src[2], src[3]], Some(src), 0xffffff);
    }

    /// Repite una tira horizontal a partir de `first`, al ritmo del reloj fijo.
    pub fn animated(
        &mut self,
        x: i32,
        y: i32,
        mut first: [i32; 4],
        frames: u32,
        ticks_per_frame: u32,
    ) {
        if frames == 0 || ticks_per_frame == 0 {
            return;
        }
        let index = self.ticks / u64::from(ticks_per_frame) % u64::from(frames);
        first[0] += first[2] * index as i32;
        self.sprite(x, y, first);
    }

    /// Celdas de 6 × 9, indexadas por punto de código (U+0000 a U+00FF).
    pub fn text(&mut self, mut x: i32, y: i32, text: &str, color: u32, scale: i32) {
        if scale <= 0 {
            return;
        }
        for c in text.chars() {
            let code = i32::from(u8::try_from(c).unwrap_or(b'?'));
            let src = [code % 32 * 6, 384 + code / 32 * 9, 6, 9];
            self.quad([x, y, 6 * scale, 9 * scale], Some(src), color);
            x += 6 * scale;
        }
    }

    fn quad(&mut self, dest: [i32; 4], src: Option<[i32; 4]>, color: u32) {
        let [x, y, w, h] = dest;
        let x = x - self.camera[0];
        let y = y - self.camera[1];
        if w <= 0 || h <= 0 || x >= WIDTH || y >= HEIGHT || x + w <= 0 || y + h <= 0 {
            return;
        }
        let [_, r, g, b] = color.to_be_bytes();
        let tint = [r, g, b, u8::from(src.is_some())];
        let [u, v, du, dv] = src.unwrap_or_default();
        let vertex = |x: i32, y: i32, u: i32, v: i32| Vertex {
            position: [x as f32, y as f32],
            uv: [u as f32, v as f32],
            tint,
        };
        self.vertices.extend([
            vertex(x, y, u, v),
            vertex(x + w, y, u + du, v),
            vertex(x + w, y + h, u + du, v + dv),
            vertex(x, y + h, u, v + dv),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_keep_order_and_camera_resets() {
        let mut frame = Frame::default();
        frame.camera(10, 20);
        frame.rect(10, 20, 4, 5, 0x123456);
        frame.sprite(9, 19, [5, 7, 8, 9]);
        frame.rect(490, 20, 1, 1, 0);
        assert_eq!(frame.vertices.len(), 8);
        assert_eq!(frame.vertices[0].tint, [0x12, 0x34, 0x56, 0]);
        assert_eq!(frame.vertices[2].position, [4.0, 5.0]);
        assert_eq!(frame.vertices[4].position, [-1.0, -1.0]);
        assert_eq!(frame.vertices[6].uv, [13.0, 16.0]);
        frame.begin(1);
        frame.rect(0, 0, 1, 1, 0);
        assert_eq!(frame.vertices.len(), 4);
        assert_eq!(frame.vertices[0].position, [0.0, 0.0]);
    }

    #[test]
    fn font_uses_unicode_not_utf8_bytes() {
        let mut frame = Frame::default();
        frame.text(10, 20, "Aáñÿ", 0x0080ff, 2);
        assert_eq!(frame.vertices.len(), 16);
        assert_eq!(frame.vertices[0].uv, [6.0, 402.0]);
        assert_eq!(frame.vertices[4].uv, [6.0, 447.0]);
        assert_eq!(frame.vertices[8].uv, [102.0, 447.0]);
        assert_eq!(frame.vertices[12].uv, [186.0, 447.0]);
        assert_eq!(frame.vertices[14].position, [58.0, 38.0]);
        assert_eq!(frame.vertices[14].tint, [0, 128, 255, 1]);
    }

    #[test]
    fn animation_uses_ticks_not_draw_calls() {
        let mut frame = Frame::default();
        for (tick, u) in [(0, 10.), (4, 10.), (5, 18.), (5, 18.), (14, 26.), (15, 10.)] {
            frame.begin(tick);
            frame.animated(0, 0, [10, 20, 8, 8], 3, 5);
            assert_eq!(frame.vertices[0].uv, [u, 20.]);
        }
    }
}
