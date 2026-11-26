// The dome of the sky: blue from the horizon's haze up to the zenith by day, and the deep
// blue of night showing through as the light goes. Drawn first, under everything else in the
// sky. sky.wgsl is put ahead of this by shader_source.rs.

@fragment
fn fs_main(in: WholePicture) -> @location(0) vec4<f32> {
  let ray = view_ray(in.across_and_up);
  // 0 at the horizon and below it, 1 at the zenith.
  let up = max(ray.y, 0.0);
  let day = mix(SKY_HORIZON, SKY_ZENITH, pow(smoothstep(0.0, 1.0, up), SKY_DEEPENING))
    * sky.dome_tint.rgb;
  // How far down the sky the ray points: 0 at the zenith, 1 straight down.
  let down = acos(clamp(ray.y, -1.0, 1.0)) / PI;
  // Blended in the encoded colours, as the canvas the browser version paints it on does.
  let night = decoded(mix(
    NIGHT_ZENITH_ENCODED,
    NIGHT_HORIZON_ENCODED,
    saturate(down / NIGHT_HORIZON_AT),
  ));

  return vec4<f32>(mix(day, night, sky.dome_tint.a), 1.0);
}
