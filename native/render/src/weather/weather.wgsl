// What the weather's shaders are told each frame: group 1 of the clouds, the rain and snow,
// the bolt, the rainbow, the aurora and the shooting star. Put after scene/frame.wgsl and
// ahead of each of their own texts by shader_source.rs. The fields and their order must
// match WeatherValues in weather_values.rs.

struct Weather {
  // rgb: what the cloud map's own colour is multiplied by, seen from below. a is unused.
  cloud_below: vec4<f32>,
  // rgb: the same seen from above, where the sun falls on the tops. a is unused.
  cloud_above: vec4<f32>,
  // rgb: the colour of a drop or flake, as the light round it leaves it. a: how much of
  // what is behind it a drop hides at its middle, 0-1.
  drop_color: vec4<f32>,
  // x: how wide a drop is drawn and y: how long, in meters at full size. z, w: the cosine
  // and the sine of how far a streak's top leans about the line of sight.
  drop_shape: vec4<f32>,
  // rgb: the light the bolt adds at its middle, as its colour by its opacity. a is unused.
  bolt: vec4<f32>,
  // xyz: unit vector from the eye toward the middle of the rainbow's ring: directly away
  // from the sun. w: how much of its light the bow adds, 0-1.
  bow: vec4<f32>,
  // xyz: how much of its light each of the aurora's three curtains adds. w: how far the
  // rays have slid along the curtains, in curtain lengths, within one.
  aurora: vec4<f32>,
  // xyz: the middle of the shooting star's streak, relative to the camera's place on the
  // map. w: how much of its light the streak adds, 0-1.
  star_place: vec4<f32>,
  // xyz: unit vector the streak runs along, head first. w is unused.
  star_path: vec4<f32>,
  // rgb: the colour of chimney smoke, in linear light. a: how much of what is behind it a
  // puff hides through its middle, 0-1.
  smoke: vec4<f32>,
}

@group(1) @binding(0) var<uniform> weather: Weather;
// The rays of one curtain of the aurora (aurora_rays.rs): how bright each ray is down its
// length, one ray to each texel across, the top of the curtain at the top of the picture.
@group(1) @binding(1) var aurora_rays: texture_2d<f32>;
// Repeats across, so the rays slide round the curtain; holds at the top and the bottom.
@group(1) @binding(2) var aurora_sampler: sampler;
