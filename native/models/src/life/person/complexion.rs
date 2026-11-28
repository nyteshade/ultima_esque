//! The colours people are: skin tones and eye colours, as linear light, each named.

/// A skin tone, as linear red, green and blue, 0–1 a channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkinTone {
  /// The tone's name, for a report.
  pub name: &'static str,
  /// Linear red, green and blue.
  pub linear: [f64; 3],
  /// How many of a hundred people of a temperate northern country have it.
  pub weight: u32,
}

/// The skin tones people are, weighted as a northern country's people are, with a few
/// from elsewhere in the world.
pub const SKIN_TONES: [SkinTone; 8] = [
  SkinTone {
    name: "porcelain",
    linear: [0.760, 0.560, 0.470],
    weight: 8,
  },
  SkinTone {
    name: "fair",
    linear: [0.700, 0.480, 0.380],
    weight: 26,
  },
  SkinTone {
    name: "light olive",
    linear: [0.620, 0.420, 0.300],
    weight: 24,
  },
  SkinTone {
    name: "russet",
    linear: [0.520, 0.330, 0.220],
    weight: 18,
  },
  SkinTone {
    name: "brown",
    linear: [0.330, 0.190, 0.115],
    weight: 12,
  },
  SkinTone {
    name: "deep brown",
    linear: [0.190, 0.105, 0.065],
    weight: 7,
  },
  SkinTone {
    name: "golden",
    linear: [0.560, 0.370, 0.190],
    weight: 3,
  },
  SkinTone {
    name: "cool brown",
    linear: [0.260, 0.150, 0.110],
    weight: 2,
  },
];

/// An eye colour, as linear red, green and blue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EyeColour {
  /// The colour's name, for a report.
  pub name: &'static str,
  /// Linear red, green and blue.
  pub linear: [f64; 3],
  /// How many of a hundred people of a temperate northern country have it.
  pub weight: u32,
}

/// The eye colours people have, weighted as a northern country's people are.
pub const EYE_COLOURS: [EyeColour; 5] = [
  EyeColour {
    name: "brown",
    linear: [0.105, 0.052, 0.022],
    weight: 55,
  },
  EyeColour {
    name: "hazel",
    linear: [0.150, 0.100, 0.035],
    weight: 18,
  },
  EyeColour {
    name: "green",
    linear: [0.075, 0.130, 0.055],
    weight: 12,
  },
  EyeColour {
    name: "grey",
    linear: [0.150, 0.170, 0.180],
    weight: 10,
  },
  EyeColour {
    name: "blue",
    linear: [0.060, 0.130, 0.230],
    weight: 5,
  },
];

/// A hair colour, as linear red, green and blue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HairColour {
  /// The colour's name, for a report.
  pub name: &'static str,
  /// Linear red, green and blue.
  pub linear: [f64; 3],
  /// How many of a hundred people of a temperate northern country have it.
  pub weight: u32,
}

/// The hair colours people have, weighted as a northern country's people are.
pub const HAIR_COLOURS: [HairColour; 8] = [
  HairColour {
    name: "black",
    linear: [0.020, 0.017, 0.015],
    weight: 4,
  },
  HairColour {
    name: "dark brown",
    linear: [0.055, 0.033, 0.018],
    weight: 32,
  },
  HairColour {
    name: "mid brown",
    linear: [0.105, 0.062, 0.030],
    weight: 26,
  },
  HairColour {
    name: "light brown",
    linear: [0.180, 0.115, 0.060],
    weight: 14,
  },
  HairColour {
    name: "auburn",
    linear: [0.150, 0.060, 0.028],
    weight: 6,
  },
  HairColour {
    name: "red",
    linear: [0.230, 0.070, 0.020],
    weight: 4,
  },
  HairColour {
    name: "blond",
    linear: [0.360, 0.260, 0.130],
    weight: 10,
  },
  HairColour {
    name: "grey",
    linear: [0.300, 0.290, 0.280],
    weight: 4,
  },
];

/// The hair colour of the person whose number is `number`, picked by the weights.
#[must_use]
pub fn hair_colour_of(number: u64) -> HairColour {
  let total: u32 = HAIR_COLOURS.iter().map(|colour| colour.weight).sum();
  let mut left = u32::try_from(number % u64::from(total)).unwrap_or(0);

  for colour in HAIR_COLOURS {
    if left < colour.weight {
      return colour;
    }

    left -= colour.weight;
  }

  HAIR_COLOURS[0]
}

/// The skin tone of the person whose number is `number`, picked by the weights.
#[must_use]
pub fn skin_tone_of(number: u64) -> SkinTone {
  let total: u32 = SKIN_TONES.iter().map(|tone| tone.weight).sum();
  let mut left = u32::try_from(number % u64::from(total)).unwrap_or(0);

  for tone in SKIN_TONES {
    if left < tone.weight {
      return tone;
    }

    left -= tone.weight;
  }

  SKIN_TONES[0]
}

/// The eye colour of the person whose number is `number`, picked by the weights.
#[must_use]
pub fn eye_colour_of(number: u64) -> EyeColour {
  let total: u32 = EYE_COLOURS.iter().map(|colour| colour.weight).sum();
  let mut left = u32::try_from(number % u64::from(total)).unwrap_or(0);

  for colour in EYE_COLOURS {
    if left < colour.weight {
      return colour;
    }

    left -= colour.weight;
  }

  EYE_COLOURS[0]
}
