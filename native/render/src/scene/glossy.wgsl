// How a surface out of doors is lit: by the sun where no shadow falls, by the sky and the
// ground, less what its facets mirror away, plus the sun's or the moon's highlight, and
// faded into the haze with distance. This is three.js's `MeshStandardMaterial` that is not
// metal, under one sun and the sky's two-sided light and with nothing round it to mirror
// (`PhysicalLightingModel.js`, r187), which everything the browser version draws out of
// doors is: the ground and the figure, nearly matt, as much as the water and the bubbles.
// It is the one lighting function; each surface gives it its own roughness. Put after
// frame.wgsl and lit.wgsl by shader_source.rs. The constants in capitals are written ahead
// of this text from scene/gloss.rs.

// How much more than its squarely-faced share a surface mirrors: 0 faced squarely, 1 seen
// edge-on. `facing` is the cosine of the angle. The weight in `F_Schlick` of three.js.
fn glance_weight(facing: f32) -> f32 {
  return exp2((GLOSS_GLANCE_CURVE.x * facing + GLOSS_GLANCE_CURVE.y) * facing);
}

// How bright the highlight of a light is on a surface of roughness `roughness`: the share
// of the light's own brightness that the surface mirrors toward the eye, for each unit of
// light falling on it. `normal`, `to_light` and `to_eye` are unit vectors. `BRDF_GGX` of
// three.js: how many facets are turned to mirror the light (`D_GGX`), how much of them the
// others hide (`V_GGX_SmithCorrelated`) and how much a facet mirrors (`F_Schlick`).
fn highlight(roughness: f32, normal: vec3<f32>, to_light: vec3<f32>, to_eye: vec3<f32>) -> f32 {
  let spread = roughness * roughness;
  let spread_squared = spread * spread;
  let between = normalize(to_light + to_eye);
  let facing_light = saturate(dot(normal, to_light));
  let facing_eye = saturate(dot(normal, to_eye));
  let facing_between = saturate(dot(normal, between));
  let weight = glance_weight(saturate(dot(to_eye, between)));
  let mirrored = GLOSS_MIRROR_SHARE * (1.0 - weight) + weight;
  let turned = 1.0 - facing_between * facing_between * (1.0 - spread_squared);
  let facets = spread_squared / (turned * turned) / PI;
  let hidden_from_eye = facing_light
    * sqrt(spread_squared + (1.0 - spread_squared) * facing_eye * facing_eye);
  let hidden_from_light = facing_eye
    * sqrt(spread_squared + (1.0 - spread_squared) * facing_light * facing_light);
  // Half over the two: three.js's own halving, not a mean of them.
  let shown = 0.5 / max(hidden_from_eye + hidden_from_light, GLOSS_LEAST_SHADOWING);

  return mirrored * shown * facets;
}

// What a surface's facets do with light besides sending it back as matt light.
struct Mirroring {
  // The share of the light from all round that is mirrored away, once or after bouncing
  // between the facets, and so is not sent back as matt light: 0 for none of it.
  away: f32,
  // What a highlight is multiplied by for the light that bounces between the facets more
  // than once before it leaves: 1 for a smooth surface, a little more for a rough one.
  highlight_gain: f32,
}

// The mirroring of a surface `roughness` rough, 0-1, whose normal makes an angle with the
// way to the eye whose cosine is `facing_eye`. Read from three.js's table
// (scene/dfg_table.rs) as its `computeMultiscattering` and `multiScatteringCompensation`
// read it.
fn mirroring(roughness: f32, facing_eye: f32) -> Mirroring {
  let shares = textureSampleLevel(mirror_shares, mirror_sampler, vec2<f32>(roughness, facing_eye), 0.0).rg;
  // What a surface that mirrored everything would send back after one bounce.
  let whole = shares.x + shares.y;
  // The second share comes back whatever the surface's own share is: three.js's
  // `specularF90`, which is 1.
  let once = GLOSS_MIRROR_SHARE * shares.x + shares.y;
  let lost = 1.0 - whole;
  let average = GLOSS_MIRROR_SHARE + (1.0 - GLOSS_MIRROR_SHARE) * GLOSS_AVERAGE_GLANCE_SHARE;
  let again = once * average / (1.0 - lost * average);
  var out: Mirroring;
  out.away = once + again * lost;
  out.highlight_gain = 1.0 + GLOSS_MIRROR_SHARE * (1.0 / whole - 1.0);
  return out;
}

// How fast a surface turns from this pixel to its neighbours, as the eye sees it: what
// three.js adds to a surface's roughness (`getGeometryRoughness`), which keeps a round thing
// a few pixels across from glittering. `normal` is the unit normal of the surface's own
// shape. Call it outside any branch.
fn edge_roughness_of(normal: vec3<f32>) -> f32 {
  let seen = vec3<f32>(
    dot(normal, frame.camera_right.xyz),
    dot(normal, frame.camera_up.xyz),
    dot(normal, frame.camera_forward.xyz),
  );
  let turning = max(abs(dpdx(seen)), abs(dpdy(seen)));

  return max(turning.x, max(turning.y, turning.z));
}

// The colour a surface shows: lit by the sun, the sky and the ground, with the sun's
// highlight on it, then faded into the haze. `color` is its own colour and `roughness` how
// rough it is to light, 0-1, before `edge_roughness` is added: how fast its own shape turns
// from one pixel to the next (`edge_roughness_of`; 0 for a flat one). `position` is
// relative to the camera's place on the map; `normal` is the unit normal the light sees and
// `outward` the unit normal of the surface's own shape, by which shadows are looked up.
// How far off the point is, for the haze, is worked out here from `position` (`haze_at`):
// no caller says, so none can give the distance ahead of the camera in its place.
// The room of the frame's list whose inside `position` is in, or -1 for none: out of doors,
// or in a room too far off to be listed. For a point in the air, such as the eye.
fn room_holding(position: vec3<f32>) -> i32 {
  for (var at = 0u; at < min(frame.lights.y, arrayLength(&rooms)); at++) {
    let room = rooms[at];
    let from_middle = position - room.middle.xyz;
    let local = vec3<f32>(
      dot(from_middle.xz, room.axes.xy),
      from_middle.y,
      dot(from_middle.xz, room.axes.zw),
    );

    if all(abs(local) <= room.half.xyz) {
      return i32(at);
    }
  }

  return -1;
}

// The room of the frame's list a point of a surface at `position`, whose surface faces
// along the unit normal `outward`, belongs to, or -1 for none. As `room_holding`, but a
// point within a wall's thickness of the box's side belongs to the room only if its
// surface does not face out through that side: a wall's inside face is the room's, and its
// outside face is the street's even where it lies within the box (a panel set back between
// a timber frame's posts), so no room's light shows on the outside of a house.
fn room_of_surface(position: vec3<f32>, outward: vec3<f32>) -> i32 {
  for (var at = 0u; at < min(frame.lights.y, arrayLength(&rooms)); at++) {
    let room = rooms[at];
    let from_middle = position - room.middle.xyz;
    let local = vec3<f32>(
      dot(from_middle.xz, room.axes.xy),
      from_middle.y,
      dot(from_middle.xz, room.axes.zw),
    );

    if all(abs(local) <= room.half.xyz) {
      let facing = vec3<f32>(
        dot(outward.xz, room.axes.xy),
        outward.y,
        dot(outward.xz, room.axes.zw),
      );
      // Within a wall of a side, and facing out through it more than half way.
      let near_side = room.half.xyz - abs(local) < vec3<f32>(room.wall.x);
      let faces_out = sign(local) * facing > vec3<f32>(ROOM_FACES_OUT);

      if !any(near_side & faces_out) {
        return i32(at);
      }
    }
  }

  return -1;
}

// The light the frame's lamps send back from a surface of `color` and `roughness` at
// `position`, facing along `normal`, seen along `to_eye`, in `room` (-1 out of doors): each
// lamp of the same room, or each lamp out of doors for a point out of doors, as three.js
// lights a surface with a point light, matt and with its highlight.
fn lamps_on(
  color: vec3<f32>,
  roughness: f32,
  highlight_gain: f32,
  position: vec3<f32>,
  normal: vec3<f32>,
  to_eye: vec3<f32>,
  room: i32,
) -> vec3<f32> {
  var lit = vec3<f32>(0.0);
  // The lamps come grouped by room (`LightList::write`): only the room's own, or only those
  // out of doors, are looked at.
  var first = frame.lights.z;
  var count = frame.lights.w;

  if room >= 0 {
    let own = rooms[u32(room)];

    first = u32(own.middle.w);
    count = u32(own.half.w);
  }

  let past = min(first + count, min(frame.lights.x, arrayLength(&lamps)));

  for (var at = first; at < past; at++) {
    let lamp = lamps[at];
    let toward = lamp.at_reach.xyz - position;
    let reach = lamp.at_reach.w;
    let squared = dot(toward, toward);

    if squared >= reach * reach {
      continue;
    }

    let distance = sqrt(squared);
    let to_lamp = toward / max(distance, LAMP_NEAREST_METERS);
    let facing = dot(normal, to_lamp);

    if facing <= 0.0 {
      continue;
    }

    // three.js's `getDistanceAttenuation`, softened to nothing at the reach: the inverse
    // power of the distance, from a ball of the source's radius rather than a point, so a
    // surface beside a flame or a doorway is lit as the whole of the source lights it
    // (Karis, "Real Shading in Unreal Engine 4", 2013).
    let share = distance / reach;
    let soft = saturate(1.0 - share * share * share * share);
    let source = lamp.room.y;
    let spread = pow(squared + source * source, lamp.light_decay.w * 0.5);
    // The day at an opening shines into the room as a lit panel does, by the cosine of the
    // angle from the way it faces, and lights neither the wall it is in nor what lies
    // behind it; a flame shines all round.
    let panel = saturate(dot(-to_lamp, lamp.facing.xyz));
    let shines = select(1.0, panel, lamp.facing.w > 0.5);
    let falls = soft * soft / max(spread, LAMP_NEAREST_FALLOFF) * shines;
    let between = normalize(to_lamp + to_eye);
    let weight = glance_weight(saturate(dot(to_eye, between)));
    let mirrored = GLOSS_MIRROR_SHARE * (1.0 - weight) + weight;
    let matt = color * (1.0 - mirrored);
    let shine = PI * highlight(roughness, normal, to_lamp, to_eye) * highlight_gain;

    lit += lamp.light_decay.rgb * falls * facing * (matt + shine);
  }

  return lit;
}

fn lit_and_hazed(
  color: vec3<f32>,
  roughness: f32,
  edge_roughness: f32,
  position: vec3<f32>,
  normal: vec3<f32>,
  outward: vec3<f32>,
) -> vec3<f32> {
  let haze = haze_at(position);

  // What the haze has wholly hidden is the haze's own colour whatever light falls on it,
  // so none is worked out: beyond where the haze is complete lies most of the ground that
  // is drawn, in slivers a fraction of a pixel deep, and lighting those cost more than
  // lighting everything nearer.
  if haze >= 1.0 {
    return frame.haze_color.rgb;
  }

  let to_eye = normalize(frame.camera_position.xyz - position);
  let rough = min(max(roughness, GLOSS_LEAST_ROUGHNESS) + edge_roughness, 1.0);
  let facing_eye = saturate(dot(normal, to_eye));
  let room = room_of_surface(position, outward);
  // The sky lights what faces up and the ground what faces down, blended between. Inside a
  // room near the camera the light all round is the room's own.
  let up_share = normal.y * 0.5 + 0.5;
  let in_room = rooms[u32(max(room, 0))].wall.y;
  let around = select(
    mix(frame.ground_light.rgb, frame.sky_light.rgb, up_share),
    mix(ROOM_AROUND_DOWN, ROOM_AROUND_UP, up_share) * in_room,
    room >= 0,
  );
  let facets = mirroring(rough, facing_eye);
  var lit = color * around * (1.0 - facets.away);
  let to_sun = frame.sun_direction.xyz;
  let facing_sun = dot(normal, to_sun);

  if facing_sun > 0.0 {
    let between = normalize(to_sun + to_eye);
    let weight = glance_weight(saturate(dot(to_eye, between)));
    let mirrored = GLOSS_MIRROR_SHARE * (1.0 - weight) + weight;
    // `frame.sun_light` is the sun's light off a matt white surface: its own brightness
    // over pi. What the facets mirror is not there to be sent back as matt light.
    let matt = color * (1.0 - mirrored);
    let shine = PI * highlight(rough, normal, to_sun, to_eye) * facets.highlight_gain;

    lit += frame.sun_light.rgb * facing_sun * sun_reaching(position, outward) * (matt + shine);
  }

  lit += lamps_on(color, rough, facets.highlight_gain, position, normal, to_eye, room);

  // Under a cloud's shadow everything at the point is darker together. The browser version
  // multiplies the matt colour of the ground, the grass and the water by it; here the
  // sun's highlight is dimmed with the rest, since the cloud that takes the sunlight takes
  // its glint too, and what stands on the land is shaded as the ground under it is.
  lit *= cloud_light(position);

  return mix(lit, frame.haze_color.rgb, haze);
}
