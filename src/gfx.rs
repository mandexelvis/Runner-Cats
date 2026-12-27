//! Zeichnet die Szene mit Instanzen direkt über miniquad.
//!
//! Ablauf je Bild: Schattenkarte, Spiegelbild der Straße, Hauptbild mit hohem
//! Helligkeitsumfang und Kantenglättung, Überstrahlen, Abstimmung auf den Schirm.
//! Die Welt liegt relativ zum Rudel: Kamera nahe dem Ursprung, vorn ist -Z.

use crate::pace::Pace;
use crate::mesh::{Geometry, Vertex};
use crate::shaders::*;
use macroquad::math::{Mat4, Vec2, Vec3, vec2, vec3};
use macroquad::miniquad::*;
use macroquad::window::get_internal_gl;
use std::collections::BTreeMap;

pub type MeshId = usize;

const SHADOW_SIZE: u32 = 2048;
pub const MAX_LIGHTS: usize = 16;
const BLOOM_STEPS: usize = 6;

/// Materialart, steuert den Fragment-Shader.
pub const GROUND: f32 = 1.0;
pub const GLOW: f32 = 3.0;
pub const SKY: f32 = 4.0;
/// Unbeleuchtet leuchtend, Stärke über `glow`.
pub const LAMP: f32 = 5.0;
pub const HOLO: f32 = 6.0;
pub const SMOKE: f32 = 7.0;
pub const ZONE: f32 = 8.0;
pub const BUBBLE: f32 = 9.0;
pub const STREAK: f32 = 10.0;
pub const CONE: f32 = 11.0;
pub const RING: f32 = 12.0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instance {
    rows: [[f32; 4]; 3],
    tint: [f32; 4],
    /// Auflösung, Eigenleuchten, Materialart, Aufblitzen.
    extra: [f32; 4],
}

impl Instance {
    pub fn new(matrix: Mat4) -> Instance {
        let t = matrix.transpose();
        Instance { rows: [t.x_axis.into(), t.y_axis.into(), t.z_axis.into()], tint: [1.0; 4], extra: [0.0; 4] }
    }

    pub fn tint(mut self, color: [f32; 3]) -> Instance {
        self.tint = [color[0], color[1], color[2], self.tint[3]];
        self
    }

    pub fn alpha(mut self, alpha: f32) -> Instance {
        self.tint[3] = alpha;
        self
    }

    /// 0 ganz, 1 vollständig zu Funken zerfallen; bei Zonen die Form.
    pub fn dissolve(mut self, amount: f32) -> Instance {
        self.extra[0] = amount;
        self
    }

    pub fn glow(mut self, amount: f32) -> Instance {
        self.extra[1] = amount;
        self
    }

    pub fn material(mut self, material: f32) -> Instance {
        self.extra[2] = material;
        self
    }

    pub fn flash(mut self, amount: f32) -> Instance {
        self.extra[3] = amount;
        self
    }
}

pub struct Light {
    pub pos: Vec3,
    pub radius: f32,
    pub color: [f32; 3],
}

#[derive(Clone, Copy)]
pub struct Environment {
    pub sun_dir: Vec3,
    pub sun: [f32; 3],
    pub sky: [f32; 3],
    pub ground: [f32; 3],
    pub fog: [f32; 3],
    pub fog_start: f32,
    pub fog_end: f32,
    /// Leitfarben der Welt.
    pub accent: [f32; 3],
    pub accent2: [f32; 3],
    pub area: f32,
    pub time: f32,
    /// Zurückgelegte Strecke, verschiebt das Bodenmuster.
    pub scroll: f32,
    /// Krümmung der Strecke: seitlich und nach unten.
    pub bend: Vec2,
    /// Nässe der Straße, 0 bis 1.
    pub wet: f32,
    pub hurt: f32,
    pub rage: f32,
    pub flash: f32,
}

#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
    pub fov: f32,
    pub roll: f32,
}

impl Camera {
    pub fn matrix(&self, aspect: f32) -> Mat4 {
        let up = vec3(self.roll.sin(), self.roll.cos(), 0.0);
        Mat4::perspective_rh_gl(self.fov.to_radians(), aspect, 0.3, 420.0) * Mat4::look_at_rh(self.eye, self.target, up)
    }

    /// Rechts und oben im Bild, zum Ausrichten von Funken und Rauch.
    pub fn axes(&self) -> (Vec3, Vec3) {
        let forward = (self.target - self.eye).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        (right, right.cross(forward))
    }
}

/// Dieselbe Krümmung wie im Vertex-Shader.
pub fn bent(p: Vec3, bend: Vec2) -> Vec3 {
    let d = (-p.z).max(0.0);
    vec3(p.x + bend.x * d * d, p.y - bend.y * d * d, p.z)
}

#[derive(Default)]
pub struct Scene {
    solid: BTreeMap<MeshId, Vec<Instance>>,
    /// Wirft keinen Schatten: Boden, Himmel, Kulisse.
    far: BTreeMap<MeshId, Vec<Instance>>,
    ground: BTreeMap<MeshId, Vec<Instance>>,
    blend: BTreeMap<(u8, MeshId), Vec<Instance>>,
    additive: BTreeMap<MeshId, Vec<Instance>>,
    pub lights: Vec<Light>,
}

impl Scene {
    /// Leert die Listen und behält den Speicher.
    pub fn clear(&mut self) {
        for list in [&mut self.solid, &mut self.far, &mut self.ground, &mut self.additive] {
            list.values_mut().for_each(Vec::clear);
        }
        self.blend.values_mut().for_each(Vec::clear);
        self.lights.clear();
    }

    pub fn add(&mut self, mesh: MeshId, instance: Instance) {
        self.solid.entry(mesh).or_default().push(instance);
    }

    pub fn add_far(&mut self, mesh: MeshId, instance: Instance) {
        self.far.entry(mesh).or_default().push(instance);
    }

    pub fn add_ground(&mut self, mesh: MeshId, instance: Instance) {
        self.ground.entry(mesh).or_default().push(instance.material(GROUND));
    }

    pub fn add_blend(&mut self, layer: u8, mesh: MeshId, instance: Instance) {
        self.blend.entry((layer, mesh)).or_default().push(instance);
    }

    pub fn add_glow(&mut self, mesh: MeshId, instance: Instance) {
        self.additive.entry(mesh).or_default().push(instance);
    }

    pub fn light(&mut self, pos: Vec3, radius: f32, color: [f32; 3], strength: f32) {
        self.lights.push(Light { pos, radius, color: color.map(|c| c * strength) });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Uniforms {
    view_proj: Mat4,
    light_proj: Mat4,
    sun_dir: [f32; 4],
    sun: [f32; 4],
    sky: [f32; 4],
    ground: [f32; 4],
    fog: [f32; 4],
    accent: [f32; 4],
    accent2: [f32; 4],
    /// Nebelanfang, Nebelende, Zeit, Strecke.
    misc: [f32; 4],
    /// Seitlich, abwärts, Spiegelbild (1), Nässe.
    bend: [f32; 4],
    eye: [f32; 4],
    /// Kehrwert der Bildgröße, Welt, Spiegelung vorhanden.
    screen: [f32; 4],
    light_pos: [[f32; 4]; MAX_LIGHTS],
    light_color: [[f32; 4]; MAX_LIGHTS],
}

#[repr(C)]
struct ShadowUniforms {
    light_proj: Mat4,
}

#[repr(C)]
struct PostUniforms {
    /// Kehrwert der Quellgröße, zwei freie Werte.
    texel: [f32; 4],
    /// Zeit, Schaden, Rausch, Blitz.
    mood: [f32; 4],
}

struct GpuMesh {
    vertices: BufferId,
    indices: BufferId,
    count: i32,
    instances: BufferId,
    capacity: usize,
}

struct Target {
    pass: RenderPass,
    texture: TextureId,
    size: (u32, u32),
}

/// Bildgrößenabhängige Zwischenbilder.
struct Targets {
    size: (u32, u32),
    main: RenderPass,
    color: TextureId,
    mirror: Target,
    bloom: Vec<Target>,
}

pub struct Renderer {
    meshes: Vec<GpuMesh>,
    solid: Pipeline,
    blend: Pipeline,
    additive: Pipeline,
    shadow: Pipeline,
    down: Pipeline,
    up: Pipeline,
    finish: Pipeline,
    screen: Bindings,
    shadow_pass: RenderPass,
    shadow_map: TextureId,
    dummy: TextureId,
    targets: Option<Targets>,
    pub shadows: bool,
    pub reflections: bool,
    /// Auflösung an die Leistung der Grafikkarte anpassen.
    pub adaptive: bool,
    pub pace: Pace,
    timer: Timer,
}

/// Misst, wie lange die Grafikkarte an der Szene arbeitet, ohne auf sie zu warten.
#[derive(Default)]
struct Timer {
    query: gl::GLuint,
    waiting: bool,
}

impl Timer {
    /// Ergebnis der letzten Messung in ms, sobald es vorliegt.
    fn result(&mut self) -> Option<f32> {
        if !self.waiting {
            return None;
        }
        let mut ready = 0;
        unsafe { gl::glGetQueryObjectiv(self.query, gl::GL_QUERY_RESULT_AVAILABLE, &mut ready) };
        if ready == 0 {
            return None;
        }
        let mut nanoseconds = 0;
        unsafe { gl::glGetQueryObjectui64v(self.query, gl::GL_QUERY_RESULT, &mut nanoseconds) };
        self.waiting = false;
        Some(nanoseconds as f32 / 1.0e6)
    }

    /// Beginnt eine Messung, sofern keine mehr aussteht.
    fn begin(&mut self) -> bool {
        if self.waiting {
            return false;
        }
        if self.query == 0 {
            unsafe { gl::glGenQueries(1, &mut self.query) };
        }
        unsafe { gl::glBeginQuery(gl::GL_TIME_ELAPSED, self.query) };
        true
    }

    fn end(&mut self) {
        unsafe { gl::glEndQuery(gl::GL_TIME_ELAPSED) };
        self.waiting = true;
    }
}

fn uniform_layout() -> UniformBlockLayout {
    let four = |name| UniformDesc::new(name, UniformType::Float4);
    let mut uniforms = vec![UniformDesc::new("view_proj", UniformType::Mat4), UniformDesc::new("light_proj", UniformType::Mat4)];
    uniforms.extend(["sun_dir", "sun", "sky", "ground", "fog", "accent", "accent2", "misc", "bend", "eye", "screen"].map(four));
    uniforms.push(four("light_pos").array(MAX_LIGHTS));
    uniforms.push(four("light_color").array(MAX_LIGHTS));
    UniformBlockLayout { uniforms }
}

fn hdr(ctx: &mut dyn RenderingBackend, size: (u32, u32), samples: i32) -> TextureId {
    ctx.new_render_texture(TextureParams { width: size.0, height: size.1, format: TextureFormat::RGBA16F, sample_count: samples, ..Default::default() })
}

fn depth(ctx: &mut dyn RenderingBackend, size: (u32, u32), samples: i32) -> TextureId {
    ctx.new_render_texture(TextureParams {
        width: size.0,
        height: size.1,
        format: TextureFormat::Depth,
        min_filter: FilterMode::Nearest,
        mag_filter: FilterMode::Nearest,
        sample_count: samples,
        ..Default::default()
    })
}

impl Targets {
    fn new(ctx: &mut dyn RenderingBackend, size: (u32, u32)) -> Targets {
        let color = hdr(ctx, size, 1);
        let samples = 4;
        let main = if ctx.info().features.resolve_attachments {
            let (many, deep) = (hdr(ctx, size, samples), depth(ctx, size, samples));
            ctx.new_render_pass_mrt(&[many], Some(&[color]), Some(deep))
        } else {
            let deep = depth(ctx, size, 1);
            ctx.new_render_pass(color, Some(deep))
        };
        let half = ((size.0 / 2).max(1), (size.1 / 2).max(1));
        let mirror = {
            let (texture, deep) = (hdr(ctx, half, 1), depth(ctx, half, 1));
            Target { pass: ctx.new_render_pass(texture, Some(deep)), texture, size: half }
        };
        let mut bloom = Vec::new();
        let mut step = half;
        for _ in 0..BLOOM_STEPS {
            let texture = hdr(ctx, step, 1);
            bloom.push(Target { pass: ctx.new_render_pass(texture, None), texture, size: step });
            step = ((step.0 / 2).max(1), (step.1 / 2).max(1));
        }
        Targets { size, main, color, mirror, bloom }
    }

    /// Die Durchläufe geben ihre Texturen selbst frei, auch das geglättete Bild.
    fn delete(self, ctx: &mut dyn RenderingBackend) {
        ctx.delete_render_pass(self.main);
        ctx.delete_render_pass(self.mirror.pass);
        for b in self.bloom {
            ctx.delete_render_pass(b.pass);
        }
    }
}

impl Renderer {
    pub fn new() -> Renderer {
        let gl = unsafe { get_internal_gl() };
        let ctx = gl.quad_context;
        let mut shader = |name: &str, vertex: &str, fragment: &str, images: &[&str], uniforms: UniformBlockLayout| {
            ctx.new_shader(ShaderSource::Glsl { vertex, fragment }, ShaderMeta { images: images.iter().map(|i| i.to_string()).collect(), uniforms })
                .unwrap_or_else(|e| panic!("Shader {name}: {e}"))
        };
        let fragment = format!("{FRAGMENT_HEAD}{FRAGMENT_GROUND}{FRAGMENT_MAIN}");
        let main_shader = shader("Szene", VERTEX, &fragment, &["shadow_map", "mirror_map"], uniform_layout());
        let shadow_shader = shader(
            "Schatten",
            SHADOW_VERTEX,
            SHADOW_FRAGMENT,
            &[],
            UniformBlockLayout { uniforms: vec![UniformDesc::new("light_proj", UniformType::Mat4)] },
        );
        let post = || UniformBlockLayout { uniforms: vec![UniformDesc::new("texel", UniformType::Float4), UniformDesc::new("mood", UniformType::Float4)] };
        let down_shader = shader("Verkleinern", POST_VERTEX, DOWN_FRAGMENT, &["source"], post());
        let up_shader = shader("Vergrößern", POST_VERTEX, UP_FRAGMENT, &["source"], post());
        let finish_shader = shader("Abschluss", POST_VERTEX, FINISH_FRAGMENT, &["source", "bloom"], post());

        let layouts = [BufferLayout::default(), BufferLayout { step_func: VertexStep::PerInstance, ..Default::default() }];
        let attributes = [
            VertexAttribute::with_buffer("in_pos", VertexFormat::Float3, 0),
            VertexAttribute::with_buffer("in_normal", VertexFormat::Float3, 0),
            VertexAttribute::with_buffer("in_color", VertexFormat::Float4, 0),
            VertexAttribute::with_buffer("in_row0", VertexFormat::Float4, 1),
            VertexAttribute::with_buffer("in_row1", VertexFormat::Float4, 1),
            VertexAttribute::with_buffer("in_row2", VertexFormat::Float4, 1),
            VertexAttribute::with_buffer("in_tint", VertexFormat::Float4, 1),
            VertexAttribute::with_buffer("in_extra", VertexFormat::Float4, 1),
        ];
        let base = || PipelineParams { depth_test: Comparison::LessOrEqual, depth_write: true, ..Default::default() };
        let solid = ctx.new_pipeline(&layouts, &attributes, main_shader, base());
        let alpha = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
        let keep = BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One);
        let sum = BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::One);
        // Miniquad prüft die Tiefe nur zusammen mit `depth_write`; das Schreiben schaltet `draw` ab.
        let blend = ctx.new_pipeline(&layouts, &attributes, main_shader, PipelineParams { color_blend: Some(alpha), alpha_blend: Some(keep), ..base() });
        let additive = ctx.new_pipeline(&layouts, &attributes, main_shader, PipelineParams { color_blend: Some(sum), alpha_blend: Some(keep), ..base() });
        let shadow = ctx.new_pipeline(&layouts, &attributes, shadow_shader, base());

        let flat = [BufferLayout::default()];
        let corner = [VertexAttribute::new("in_pos", VertexFormat::Float2)];
        let down = ctx.new_pipeline(&flat, &corner, down_shader, PipelineParams::default());
        let up = ctx.new_pipeline(&flat, &corner, up_shader, PipelineParams { color_blend: Some(sum), ..Default::default() });
        let finish = ctx.new_pipeline(&flat, &corner, finish_shader, PipelineParams::default());
        let corners = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0];
        let screen = Bindings {
            vertex_buffers: vec![ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&corners))],
            index_buffer: ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&[0u16, 1, 2])),
            images: vec![],
        };

        let shadow_map = ctx.new_render_texture(TextureParams {
            width: SHADOW_SIZE,
            height: SHADOW_SIZE,
            format: TextureFormat::RGBA8,
            min_filter: FilterMode::Nearest,
            mag_filter: FilterMode::Nearest,
            ..Default::default()
        });
        let shadow_depth = depth(ctx, (SHADOW_SIZE, SHADOW_SIZE), 1);
        let shadow_pass = ctx.new_render_pass(shadow_map, Some(shadow_depth));
        let dummy = ctx.new_texture_from_rgba8(1, 1, &[0, 0, 0, 255]);
        Renderer {
            meshes: Vec::new(),
            solid,
            blend,
            additive,
            shadow,
            down,
            up,
            finish,
            screen,
            shadow_pass,
            shadow_map,
            dummy,
            targets: None,
            shadows: true,
            reflections: true,
            adaptive: false,
            pace: Pace::new(),
            timer: Timer::default(),
        }
    }

    pub fn add_mesh(&mut self, geometry: &Geometry) -> MeshId {
        assert!(!geometry.indices.is_empty(), "leeres Netz");
        let gl = unsafe { get_internal_gl() };
        let ctx = gl.quad_context;
        let capacity = 4;
        self.meshes.push(GpuMesh {
            vertices: ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice::<Vertex>(&geometry.vertices)),
            indices: ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&geometry.indices)),
            count: geometry.indices.len() as i32,
            instances: ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::empty::<Instance>(capacity)),
            capacity,
        });
        self.meshes.len() - 1
    }

    fn upload(&mut self, ctx: &mut dyn RenderingBackend, id: MeshId, instances: &[Instance]) {
        let mesh = &mut self.meshes[id];
        if instances.len() > mesh.capacity {
            ctx.delete_buffer(mesh.instances);
            mesh.capacity = instances.len().next_power_of_two();
            mesh.instances = ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::empty::<Instance>(mesh.capacity));
        }
        ctx.buffer_update(mesh.instances, BufferSource::slice(instances));
    }

    fn draw_mesh(&self, ctx: &mut dyn RenderingBackend, id: MeshId, count: usize, uniforms: &Uniforms, mirror: TextureId) {
        let mesh = &self.meshes[id];
        ctx.apply_bindings_from_slice(&[mesh.vertices, mesh.instances], mesh.indices, &[self.shadow_map, mirror]);
        ctx.apply_uniforms(UniformsSource::table(uniforms));
        ctx.draw(0, mesh.count, count as i32);
    }

    /// Zeichnet eine Fassung der Szene in den gerade geöffneten Durchlauf.
    fn draw_layers(&mut self, ctx: &mut dyn RenderingBackend, scene: &Scene, uniforms: &Uniforms, mirror: Option<TextureId>) {
        let map = mirror.unwrap_or(self.dummy);
        ctx.apply_pipeline(&self.solid);
        for list in [&scene.solid, &scene.far] {
            for (id, instances) in list.iter().filter(|(_, i)| !i.is_empty()) {
                self.upload(ctx, *id, instances);
                self.draw_mesh(ctx, *id, instances.len(), uniforms, map);
            }
        }
        if mirror.is_some() {
            for (id, instances) in scene.ground.iter().filter(|(_, i)| !i.is_empty()) {
                self.upload(ctx, *id, instances);
                self.draw_mesh(ctx, *id, instances.len(), uniforms, map);
            }
            ctx.apply_pipeline(&self.blend);
            unsafe { gl::glDepthMask(0) };
            for ((_, id), instances) in scene.blend.iter().filter(|(_, i)| !i.is_empty()) {
                self.upload(ctx, *id, instances);
                self.draw_mesh(ctx, *id, instances.len(), uniforms, map);
            }
            unsafe { gl::glDepthMask(1) };
        }
        ctx.apply_pipeline(&self.additive);
        unsafe { gl::glDepthMask(0) };
        for (id, instances) in scene.additive.iter().filter(|(_, i)| !i.is_empty()) {
            self.upload(ctx, *id, instances);
            self.draw_mesh(ctx, *id, instances.len(), uniforms, map);
        }
        unsafe { gl::glDepthMask(1) };
    }

    /// Zeichnet die Szene bildschirmfüllend. Danach kann macroquad 2D darüberlegen.
    pub fn draw(&mut self, scene: &mut Scene, camera: &Camera, env: &Environment) {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        let window = window::screen_size();
        let aspect = window.0 / window.1.max(1.0);
        // Sehr große Fenster kleiner rechnen, das Bild wird am Ende gestreckt.
        let gpu = self.timer.result();
        if self.adaptive {
            self.pace.frame(macroquad::time::get_frame_time() * 1000.0, gpu);
        }
        let scale = (1300.0 / window.1).min(1.0) * if self.adaptive { self.pace.scale() } else { 1.0 };
        let timing = self.timer.begin();
        let size = (((window.0 * scale) as u32).max(16), ((window.1 * scale) as u32).max(16));
        if self.targets.as_ref().is_none_or(|t| t.size != size) {
            if let Some(old) = self.targets.take() {
                old.delete(ctx);
            }
            self.targets = Some(Targets::new(ctx, size));
        }
        let Some(targets) = self.targets.take() else { return };

        // Schattenkarte vor dem Rudel; die Welt ist hier noch ungekrümmt.
        let extent = 23.0;
        let center = vec3(0.0, 0.0, -13.0);
        let light_view = Mat4::look_at_rh(center + env.sun_dir * 45.0, center, Vec3::Y);
        let light_proj = Mat4::orthographic_rh_gl(-extent, extent, -extent, extent, 1.0, 90.0) * light_view;
        if self.shadows {
            ctx.begin_pass(Some(self.shadow_pass), PassAction::clear_color(1.0, 1.0, 1.0, 1.0));
            ctx.apply_pipeline(&self.shadow);
            let uniforms = ShadowUniforms { light_proj };
            for (id, instances) in scene.solid.iter().filter(|(_, i)| !i.is_empty()) {
                self.upload(ctx, *id, instances);
                let mesh = &self.meshes[*id];
                ctx.apply_bindings_from_slice(&[mesh.vertices, mesh.instances], mesh.indices, &[]);
                ctx.apply_uniforms(UniformsSource::table(&uniforms));
                ctx.draw(0, mesh.count, instances.len() as i32);
            }
            ctx.end_render_pass();
        }

        let focus = vec3(0.0, 0.0, -6.0);
        let weight = |l: &Light| l.pos.distance(focus) - l.radius * 1.5;
        scene.lights.sort_by(|a, b| weight(a).total_cmp(&weight(b)));
        let mut light_pos = [[0.0; 4]; MAX_LIGHTS];
        let mut light_color = [[0.0; 4]; MAX_LIGHTS];
        for (i, light) in scene.lights.iter().take(MAX_LIGHTS).enumerate() {
            light_pos[i] = [light.pos.x, light.pos.y, light.pos.z, light.radius];
            light_color[i] = [light.color[0], light.color[1], light.color[2], 0.0];
        }
        let rgb = |c: [f32; 3]| [c[0], c[1], c[2], 1.0];
        let mut uniforms = Uniforms {
            view_proj: camera.matrix(aspect),
            light_proj,
            sun_dir: [env.sun_dir.x, env.sun_dir.y, env.sun_dir.z, if self.shadows { 1.0 } else { 0.0 }],
            sun: rgb(env.sun),
            sky: rgb(env.sky),
            ground: rgb(env.ground),
            fog: rgb(env.fog),
            accent: rgb(env.accent),
            accent2: rgb(env.accent2),
            misc: [env.fog_start, env.fog_end, env.time, env.scroll],
            bend: [env.bend.x, env.bend.y, 1.0, env.wet],
            eye: [camera.eye.x, camera.eye.y, camera.eye.z, 0.0],
            screen: [1.0 / size.0 as f32, 1.0 / size.1 as f32, env.area, if self.reflections { 1.0 } else { 0.0 }],
            light_pos,
            light_color,
        };
        let clear = PassAction::clear_color(env.fog[0], env.fog[1], env.fog[2], 1.0);
        if self.reflections {
            ctx.begin_pass(Some(targets.mirror.pass), clear);
            self.draw_layers(ctx, scene, &uniforms, None);
            ctx.end_render_pass();
        }
        uniforms.bend[2] = 0.0;
        ctx.begin_pass(Some(targets.main), PassAction::clear_color(env.fog[0], env.fog[1], env.fog[2], 1.0));
        let mirror = if self.reflections { targets.mirror.texture } else { self.dummy };
        self.draw_layers(ctx, scene, &uniforms, Some(mirror));
        ctx.end_render_pass();

        // Überstrahlen: schrittweise verkleinern, dann weich wieder aufaddieren.
        let mood = [env.time, env.hurt, env.rage, env.flash];
        let texel = |s: (u32, u32), first: f32| [1.0 / s.0 as f32, 1.0 / s.1 as f32, first, 0.0];
        let (mut source, mut from) = (targets.color, targets.size);
        for (i, step) in targets.bloom.iter().enumerate() {
            ctx.begin_pass(Some(step.pass), PassAction::Nothing);
            ctx.apply_pipeline(&self.down);
            ctx.apply_bindings_from_slice(&self.screen.vertex_buffers, self.screen.index_buffer, &[source]);
            ctx.apply_uniforms(UniformsSource::table(&PostUniforms { texel: texel(from, if i == 0 { 1.0 } else { 0.0 }), mood }));
            ctx.draw(0, 3, 1);
            ctx.end_render_pass();
            (source, from) = (step.texture, step.size);
        }
        for i in (0..targets.bloom.len() - 1).rev() {
            let (goal, small) = (&targets.bloom[i], &targets.bloom[i + 1]);
            ctx.begin_pass(Some(goal.pass), PassAction::Nothing);
            ctx.apply_pipeline(&self.up);
            ctx.apply_bindings_from_slice(&self.screen.vertex_buffers, self.screen.index_buffer, &[small.texture]);
            ctx.apply_uniforms(UniformsSource::table(&PostUniforms { texel: texel(small.size, 0.0), mood }));
            ctx.draw(0, 3, 1);
            ctx.end_render_pass();
        }
        ctx.begin_default_pass(PassAction::clear_color(0.0, 0.0, 0.0, 1.0));
        ctx.apply_pipeline(&self.finish);
        ctx.apply_bindings_from_slice(&self.screen.vertex_buffers, self.screen.index_buffer, &[targets.color, targets.bloom[0].texture]);
        ctx.apply_uniforms(UniformsSource::table(&PostUniforms { texel: texel(targets.size, 0.0), mood }));
        ctx.draw(0, 3, 1);
        ctx.end_render_pass();
        if timing {
            self.timer.end();
        }
        self.targets = Some(targets);
    }
}

/// Bildpunkt eines Weltpunkts, `None` hinter der Kamera.
pub fn project(camera: &Camera, bend: Vec2, p: Vec3, screen: Vec2) -> Option<Vec2> {
    let clip = camera.matrix(screen.x / screen.y.max(1.0)) * bent(p, bend).extend(1.0);
    if clip.w < 0.1 {
        return None;
    }
    Some(vec2((clip.x / clip.w * 0.5 + 0.5) * screen.x, (0.5 - clip.y / clip.w * 0.5) * screen.y))
}
