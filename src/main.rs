use rand::random;
use std::cmp::min;
use std::f32::consts::{FRAC_PI_2, PI};
use three_d::{
  vec2, vec3, ClearState, CoreError, DepthTest, FrameOutput, Mat4, Program, RenderStates,
  SquareMatrix, Vec2, VertexBuffer, Viewport, Window, WindowSettings,
};

struct Transformation {
  pub translation: Vec2,
  pub scale: f32,
}

impl Default for Transformation {
  fn default() -> Self {
    Self {
      translation: vec2(0.0, 0.0),
      scale: 1.0,
    }
  }
}

impl Transformation {
  fn create_matrix(&self, viewport: Viewport) -> Mat4 {
    let mut mat = Mat4::identity();
    mat = Mat4::from_nonuniform_scale(self.scale, self.scale, 1.0) * mat;
    mat = Mat4::from_translation(vec3(self.translation.x, self.translation.y, 0.0)) * mat;
    mat = Mat4::from_nonuniform_scale(
      2.0 / viewport.width as f32,
      2.0 / viewport.height as f32,
      1.0,
    ) * mat;
    mat = Mat4::from_translation(vec3(-1.0, -1.0, 0.0)) * mat;
    mat
  }

  fn transform_length(&self, length: f32) -> f32 {
    self.scale * length
  }

  fn transform_position(&self, position: Vec2) -> Vec2 {
    position * self.scale + self.translation
  }
}

struct FloorMesh {
  pub vertices: Vec<Vec2>,
  pub rounded_corner_angle_from: f32,
  pub rounded_corner_angle_till: f32,
  pub rounded_corner_center: Vec2,
  pub rounded_corner_radius: f32,
}

impl FloorMesh {
  fn new(angle_in: f32, angle_out: f32, length: f32, width: f32) -> Self {
    // algorithm from my gist https://gist.github.com/Yqloss/2d594eb803423252805ef6cc10136e88
    let i = angle_in;
    let o = angle_out;
    let l = length;
    let w = width;
    let s = (o - i).sin().signum();
    let ni = i - FRAC_PI_2 * s;
    let no = o + FRAC_PI_2 * s;
    let il = vec2(i.cos(), i.sin());
    let ol = vec2(o.cos(), o.sin());
    let iw = vec2(ni.cos(), ni.sin());
    let ow = vec2(no.cos(), no.sin());
    let d = ((o - i) * s).rem_euclid(PI);
    let degrees = d * 180.0 / PI;
    let calc = |min: f32, max: f32, from: f32, till: f32, exp: f32| {
      from + (till - from) * ((degrees - min) / (max - min)).powf(exp)
    };
    let r = w
      * match degrees {
        ..5.0 => 1.0,
        ..30.0 => calc(5.0, 30.0, 1.0, 0.83, 0.5),
        ..45.0 => calc(30.0, 45.0, 0.83, 0.77, 1.0),
        ..90.0 => calc(45.0, 90.0, 0.77, 0.15, 0.7),
        ..120.0 => calc(90.0, 120.0, 0.15, 0.0, 0.5),
        _ => 0.0,
      };
    let i1 = il * l - iw * w;
    let i2 = il * l + iw * w;
    let o1 = ol * l - ow * w;
    let o2 = ol * l + ow * w;
    let c = (il + ol) * ((r - w) / d.sin());
    let k = ((PI - d) / 4.0).tan() * r;
    let ci = c + iw * r - il * k;
    let co = c + ow * r - ol * k;
    let vertices = if d >= 2.0 * (w / l).atan() {
      let p = (il + ol) * (w / d.sin());
      vec![p, i1, i2, ci, co, o2, o1]
    } else {
      let m = (il + ol) * (l / (1.0 + d.cos()));
      let f = (w - l * d.sin()) / d.cos();
      let mi = il * l + iw * f;
      let mo = ol * l + ow * f;
      vec![m, o1, mi, i2, ci, co, o2, mo, i1]
    };
    let (ni, no) = if (no - ni).rem_euclid(PI * 2.0) < PI {
      (ni, no)
    } else {
      (no, ni)
    };
    Self {
      vertices,
      rounded_corner_angle_from: ni,
      rounded_corner_angle_till: no,
      rounded_corner_center: c,
      rounded_corner_radius: r,
    }
  }

  fn get_fragment_shader_source() -> String {
    include_str!("floor.frag").to_string()
  }

  fn setup_uniforms(&self, program: &Program, transformation: &Transformation) {
    program.use_uniform(
      "roundedCornerCenter",
      transformation.transform_position(self.rounded_corner_center),
    );
    program.use_uniform(
      "roundedCornerRadius",
      transformation.transform_length(self.rounded_corner_radius),
    );
    program.use_uniform("roundedCornerAngleFrom", self.rounded_corner_angle_from);
    program.use_uniform("roundedCornerAngleTill", self.rounded_corner_angle_till);
  }
}

fn main() {
  let floor = FloorMesh::new(
    // 入角
    random::<f32>() * 1000.0,
    // 出角
    random::<f32>() * 1000.0,
    // 长度
    1.0,
    // 宽度
    0.3,
  );

  let window = Window::new(WindowSettings {
    title: "awa".to_string(),
    ..Default::default()
  })
  .unwrap();

  let gl = window.gl();

  let mut vertices = vec![];
  let to_vec3 = |Vec2 { x, y }| vec3(x, y, 0.0);

  for i in 0..floor.vertices.len() {
    vertices.push(to_vec3(floor.rounded_corner_center));
    vertices.push(to_vec3(floor.vertices[i]));
    vertices.push(to_vec3(floor.vertices[(i + 1) % floor.vertices.len()]));
  }

  let positions = VertexBuffer::new_with_data(&gl, &vertices);

  let program = Program::from_source(
    &gl,
    include_str!("floor.vert"),
    &FloorMesh::get_fragment_shader_source(),
  )
  .unwrap();

  window.render_loop(move |input| {
    let mut transformation = Transformation::default();
    transformation.translation +=
      vec2(input.viewport.width as f32, input.viewport.height as f32) / 2.0;
    transformation.scale *= min(input.viewport.width, input.viewport.height) as f32;
    transformation.scale *= 0.4;

    input
      .screen()
      .clear(ClearState::color_and_depth(0.0, 0.0, 0.0, 1.0, 0.0))
      .write::<CoreError>(|| {
        floor.setup_uniforms(&program, &transformation);
        program.use_uniform(
          "transformation",
          transformation.create_matrix(input.viewport),
        );
        program.use_vertex_attribute("position", &positions);
        program.draw_arrays(
          RenderStates {
            depth_test: DepthTest::Always,
            ..Default::default()
          },
          input.viewport,
          positions.vertex_count(),
        );
        Ok(())
      })
      .unwrap();

    FrameOutput::default()
  });
}
