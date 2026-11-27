// The grain of a thing's surface: bark's furrows, planks, coursed blocks, read from one
// gray picture per surface (things/surface_grain/) by where the point is on the model, in
// meters, so no model needs texture coordinates. Put ahead of things.wgsl by
// shader_source.rs; the constants in capitals are written from things_constants.rs.

@group(1) @binding(0) var surface_grain: texture_2d_array<f32>;
@group(1) @binding(1) var grain_sampler: sampler;

// What the grain does to a point of a surface.
struct Grain {
  // What its colour is multiplied by.
  gray: f32,
  // How the surface's height changes there, in meters a meter, along the model's own
  // east, up and south: the grain as relief.
  slope: vec3<f32>,
}

// One face's share of the grain. `layer` is the surface's picture, `at` the point across
// and up the face in meters with `dx` and `dy` how it changes to the next pixel right and
// down, and `span` what one repeat of the picture covers. x: the gray. yz: the slope
// across and up the face, in meters a meter.
fn grain_face(layer: u32, at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, span: vec2<f32>) -> vec3<f32> {
  let texel = textureSampleGrad(surface_grain, grain_sampler, at / span, layer, dx / span, dy / span);
  // The stored slope is in grays a texel, about the byte that stands for none.
  let slope = (texel.gb - GRAIN_FLAT_SLOPE) * (GRAIN_TEXELS / GRAIN_SLOPE_GAIN) * GRAIN_RELIEF_METERS / span;

  return vec3<f32>(texel.r, slope);
}

// The grain of surface `surface` at `local`, a point of the model in meters from its
// origin before it is turned, where the surface faces along `normal`; `dx` and `dy` are
// how `local` changes to the next pixel right and down (taken outside any branch).
//
// The picture is laid on the model from its three sides, east, above and south, each
// counting for as much as the surface faces it: a wall takes its courses from the side it
// faces and a round trunk blends from one to the next with no seam. A side the surface
// hardly faces is not read at all.
fn grain_of(surface: u32, local: vec3<f32>, normal: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>) -> Grain {
  let span = GRAIN_SPAN[surface];
  let facing = pow(abs(normal), vec3<f32>(GRAIN_SIDE_SHARPNESS));
  var read = 0.0;
  var out: Grain;
  out.gray = 0.0;
  out.slope = vec3<f32>(0.0);

  // Seen from the east or the west: across is south, up is up.
  if facing.x > GRAIN_LEAST_SHARE {
    let face = grain_face(surface, local.zy, dx.zy, dy.zy, span);

    out.gray += facing.x * face.x;
    out.slope += facing.x * vec3<f32>(0.0, face.z, face.y);
    read += facing.x;
  }

  // Seen from above or below: across is east, "up" the picture is south.
  if facing.y > GRAIN_LEAST_SHARE {
    let face = grain_face(surface, local.xz, dx.xz, dy.xz, span);

    out.gray += facing.y * face.x;
    out.slope += facing.y * vec3<f32>(face.y, 0.0, face.z);
    read += facing.y;
  }

  // Seen from the south or the north: across is east, up is up.
  if facing.z > GRAIN_LEAST_SHARE {
    let face = grain_face(surface, local.xy, dx.xy, dy.xy, span);

    out.gray += facing.z * face.x;
    out.slope += facing.z * vec3<f32>(face.y, face.z, 0.0);
    read += facing.z;
  }

  // The three shares need not add up to one, and at least one side is always read.
  out.gray = out.gray / max(read, GRAIN_LEAST_SHARE);
  out.slope = out.slope / max(read, GRAIN_LEAST_SHARE);

  return out;
}

// The grain of `surface` laid along `along`, the way the part runs at the point in the
// model's own frame: a board's grain and a log's furrows then follow the part however it
// leans or lies, up a trunk, along a fallen log or a floor board. The picture's "up" is
// along the part; the part's own frame takes the place of the model's in `grain_of`, and
// the slope it answers is turned back. Where the part has no direction (`along` shorter
// than ALONG_LEAST: none was given, or the point lies between a part with one and a part
// without), the model's own axes are used.
fn grain_along(surface: u32, local: vec3<f32>, normal: vec3<f32>, along: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>) -> Grain {
  let reach = length(along);

  if reach < ALONG_LEAST {
    return grain_of(surface, local, normal, dx, dy);
  }

  let run = along / reach;
  // Any direction square to the part will do; one nearly along the part would make the
  // cross product short and the frame unsteady, so a part running nearly south or north
  // takes east.
  let reference = select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(run.z) > ALONG_NEAR_SOUTH);
  let across = normalize(cross(reference, run));
  let through = cross(run, across);
  // Rows: the part's across, along and through.
  let to_part = transpose(mat3x3<f32>(across, run, through));
  var grain = grain_of(surface, to_part * local, to_part * normal, to_part * dx, to_part * dy);

  grain.slope = transpose(to_part) * grain.slope;

  return grain;
}
