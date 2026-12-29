use crate::{Frame, HEIGHT, WIDTH, frame::Vertex};
use miniquad::{
    Bindings, BlendFactor, BlendState, BlendValue, BufferLayout, BufferSource, BufferType,
    BufferUsage, Equation, FilterMode, MipmapFilterMode, PassAction, Pipeline, PipelineParams,
    RenderingBackend, ShaderMeta, ShaderSource, UniformBlockLayout, UniformDesc, UniformType,
    UniformsSource, VertexAttribute, VertexFormat, window,
};
use std::io::Cursor;

const ATLAS: u16 = 512;
const BATCH: usize = 4096;

const VERTEX: &str = r#"
attribute vec2 position;
attribute vec2 texcoord;
attribute vec4 tint;
uniform vec3 scale;
varying vec2 uv;
varying vec4 color;
void main() {
    gl_Position = vec4(position * scale.xy + vec2(-1.0, 1.0), 0.0, 1.0);
    uv = texcoord * scale.z;
    color = vec4(tint.rgb / 255.0, tint.a);
}
"#;

const FRAGMENT: &str = r#"
#ifdef GL_ES
precision mediump float;
#endif
uniform sampler2D atlas;
varying vec2 uv;
varying vec4 color;
void main() {
    vec4 ink = color.a > 0.5 ? texture2D(atlas, uv) : vec4(1.0);
    gl_FragColor = ink * vec4(color.rgb, 1.0);
}
"#;

pub(super) struct Renderer {
    gpu: Box<dyn RenderingBackend>,
    pipeline: Pipeline,
    bindings: Bindings,
}

impl Renderer {
    pub(super) fn new(bytes: &[u8]) -> Self {
        let mut gpu = window::new_rendering_backend();
        let atlas = gpu.new_texture_from_rgba8(ATLAS, ATLAS, &decode_atlas(bytes));
        gpu.texture_set_filter(atlas, FilterMode::Nearest, MipmapFilterMode::None);

        let shader = gpu
            .new_shader(
                ShaderSource::Glsl {
                    vertex: VERTEX,
                    fragment: FRAGMENT,
                },
                ShaderMeta {
                    images: vec!["atlas".into()],
                    uniforms: UniformBlockLayout {
                        uniforms: vec![UniformDesc::new("scale", UniformType::Float3)],
                    },
                },
            )
            .expect("No se pudo compilar el shader 2D");
        let pipeline = gpu.new_pipeline(
            &[BufferLayout::default()],
            &[
                VertexAttribute::new("position", VertexFormat::Float2),
                VertexAttribute::new("texcoord", VertexFormat::Float2),
                VertexAttribute::new("tint", VertexFormat::Byte4),
            ],
            shader,
            PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
        );
        // Solo cambian los vértices. Cada grupo de cuatro usa los mismos dos triángulos.
        let indices: Vec<u16> = (0..BATCH as u16)
            .flat_map(|i| {
                let v = i * 4;
                [v, v + 1, v + 2, v, v + 2, v + 3]
            })
            .collect();
        let bindings = Bindings {
            vertex_buffers: vec![gpu.new_buffer(
                BufferType::VertexBuffer,
                BufferUsage::Stream,
                BufferSource::empty::<Vertex>(BATCH * 4),
            )],
            index_buffer: gpu.new_buffer(
                BufferType::IndexBuffer,
                BufferUsage::Immutable,
                BufferSource::slice(&indices),
            ),
            images: vec![atlas],
        };
        Self {
            gpu,
            pipeline,
            bindings,
        }
    }

    pub(super) fn present(&mut self, frame: &Frame) {
        let (width, height) = window::screen_size();
        let [x, y, w, h] = viewport(width as i32, height as i32);
        let scale = [2.0 / WIDTH as f32, -2.0 / HEIGHT as f32, 1.0 / ATLAS as f32];
        let gpu = &mut self.gpu;
        gpu.begin_default_pass(PassAction::clear_color(0.0, 0.0, 0.0, 1.0));
        gpu.apply_viewport(x, y, w, h);
        gpu.apply_scissor_rect(x, y, w, h);
        gpu.apply_pipeline(&self.pipeline);
        gpu.apply_bindings(&self.bindings);
        gpu.apply_uniforms(UniformsSource::table(&scale));
        for vertices in frame.vertices.chunks(BATCH * 4) {
            gpu.buffer_update(
                self.bindings.vertex_buffers[0],
                BufferSource::slice(vertices),
            );
            gpu.draw(0, (vertices.len() / 4 * 6) as i32, 1);
        }
        gpu.end_render_pass();
        gpu.commit_frame();
    }
}

fn viewport(width: i32, height: i32) -> [i32; 4] {
    let zoom = (width / WIDTH).min(height / HEIGHT).max(1);
    let (w, h) = (WIDTH * zoom, HEIGHT * zoom);
    [(width - w) / 2, (height - h) / 2, w, h]
}

fn decode_atlas(bytes: &[u8]) -> Vec<u8> {
    let mut reader = png::Decoder::new(Cursor::new(bytes))
        .read_info()
        .expect("Atlas PNG no válido");
    let side = u32::from(ATLAS);
    assert_eq!(
        reader.info().size(),
        (side, side),
        "Se requiere un atlas de 512 × 512"
    );
    assert_eq!(
        reader.output_color_type(),
        (png::ColorType::Rgba, png::BitDepth::Eight),
        "Se requiere un atlas RGBA8"
    );
    let mut rgba = vec![0; usize::from(ATLAS).pow(2) * 4];
    reader.next_frame(&mut rgba).expect("Atlas PNG incompleto");
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_is_centered_with_whole_pixels() {
        assert_eq!(viewport(1920, 1080), [0, 0, 1920, 1080]);
        assert_eq!(viewport(1366, 768), [203, 114, 960, 540]);
        assert_eq!(viewport(320, 200), [-80, -35, 480, 270]);
    }

    #[test]
    fn atlas_preserves_rgba_and_row_order() {
        let mut bytes = Vec::new();
        let mut pixels = vec![0; 512 * 512 * 4];
        pixels[..4].copy_from_slice(&[42, 64, 255, 128]);
        let mut encoder = png::Encoder::new(&mut bytes, 512, 512);
        encoder.set_color(png::ColorType::Rgba);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&pixels)
            .unwrap();
        assert_eq!(decode_atlas(&bytes), pixels);
    }
}
