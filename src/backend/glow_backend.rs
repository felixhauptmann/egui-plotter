use eframe::glow;
use eframe::glow::HasContext;
use std::num::NonZeroU32;

pub(crate) struct PolygonRenderer {
    program: glow::Program,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    color_uniform: Option<glow::UniformLocation>,
}

impl PolygonRenderer {
    fn create_shader_program(gl: &glow::Context) -> glow::Program {
        unsafe {
            let vertex_source = r#"
            #version 330 core
            layout (location = 0) in vec2 a_position;

            void main() {
                gl_Position = vec4(a_position, 0.0, 1.0);
            }
        "#;

            let fragment_source = r#"
            #version 330 core
            uniform vec4 u_color;
            out vec4 FragColor;

            void main() {
                FragColor = u_color;
            }
        "#;

            let program = gl.create_program().unwrap();

            let vs = gl.create_shader(glow::VERTEX_SHADER).unwrap();
            gl.shader_source(vs, vertex_source);
            gl.compile_shader(vs);

            if !gl.get_shader_compile_status(vs) {
                eprintln!("Vertex shader error: {}", gl.get_shader_info_log(vs));
            }

            let fs = gl.create_shader(glow::FRAGMENT_SHADER).unwrap();
            gl.shader_source(fs, fragment_source);
            gl.compile_shader(fs);

            if !gl.get_shader_compile_status(fs) {
                eprintln!("Fragment shader error: {}", gl.get_shader_info_log(fs));
            }

            gl.attach_shader(program, vs);
            gl.attach_shader(program, fs);
            gl.link_program(program);

            if !gl.get_program_link_status(program) {
                eprintln!("Program link error: {}", gl.get_program_info_log(program));
            }

            gl.delete_shader(vs);
            gl.delete_shader(fs);

            program
        }
    }

    pub(crate) fn new(gl: &glow::Context) -> Self {
        unsafe {
            let program = Self::create_shader_program(gl);
            let vao = gl.create_vertex_array().unwrap();
            let vbo = gl.create_buffer().unwrap();

            // Get uniform location once
            let color_uniform = gl.get_uniform_location(program, "u_color");

            Self {
                program,
                vao,
                vbo,
                color_uniform,
            }
        }
    }

    pub(crate) fn render(&self, gl: &glow::Context, vertices: &[f32], color: [f32; 4]) {
        unsafe {
            // Save current OpenGL state
            let current_program = gl.get_parameter_i32(glow::CURRENT_PROGRAM);
            let current_vao = gl.get_parameter_i32(glow::VERTEX_ARRAY_BINDING);
            let current_array_buffer = gl.get_parameter_i32(glow::ARRAY_BUFFER_BINDING);

            // Use cached resources
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo));

            fn f32_to_u8(v: &[f32]) -> &[u8] {
                unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 4) }
            }

            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, f32_to_u8(vertices), glow::DYNAMIC_DRAW);

            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
            gl.enable_vertex_attrib_array(0);

            gl.use_program(Some(self.program));
            gl.uniform_4_f32(
                self.color_uniform.as_ref(),
                color[0],
                color[1],
                color[2],
                color[3],
            );

            gl.draw_arrays(glow::TRIANGLE_FAN, 0, vertices.len() as i32 / 2);

            // Restore OpenGL state
            gl.use_program(
                NonZeroU32::try_from(current_program as u32)
                    .ok()
                    .map(glow::NativeProgram),
            );
            gl.bind_vertex_array(
                NonZeroU32::try_from(current_vao as u32)
                    .ok()
                    .map(glow::NativeVertexArray),
            );
            gl.bind_buffer(
                glow::ARRAY_BUFFER,
                NonZeroU32::try_from(current_array_buffer as u32)
                    .ok()
                    .map(glow::NativeBuffer),
            );
        }
    }
}
