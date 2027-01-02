
#[derive(Debug, PartialEq, PartialOrd)]
pub struct LevelsData {
    pub dbfs: f32,
    pub max: f32,
    pub rms: f32,
    pub abs_avg: f32,
}

impl LevelsData {
    pub fn from_data(data: &[f32]) -> Self {
        Self {
            dbfs: dbfs(data),
            max: max(data),
            rms: rms(data),
            abs_avg: abs_avg(data),
        }
    }

    pub fn min() -> Self {
        Self {
            dbfs: f32::NEG_INFINITY,
            max: f32::NEG_INFINITY,
            rms: f32::NEG_INFINITY,
            abs_avg: f32::NEG_INFINITY,
        }
    }
}

fn rms(data: &[f32]) -> f32 {
    if data.is_empty() {
        return 0.0;
    }

    (data.into_iter().map(|s| s * s).sum::<f32>() / data.len() as f32).sqrt()
}

fn max(data: &[f32]) -> f32 {
    // using reduce instead of .max() since f32 doesn't have Ord
    data.into_iter()
        .copied()
        .reduce(|acc, e| acc.max(e))
        .unwrap_or(0.0)
}

/// calculate amplitude in dBFS for a set of samples
/// https://en.wikipedia.org/wiki/DBFS
fn dbfs(data: &[f32]) -> f32 {
    // some (non-expert) notes on the maths:
    // - decibels are a ratio between a sample value and a reference value
    // - dBFS is a ratio between the current value and the maximum loudness
    //   possible in the format.
    //   (although there's an alternate (standard?) definition which putss
    //    0dB here as a max-loudness sine wave, so a max-loudness square
    //    wave could end up as +3dB - need to look into this some more).
    // - loudness scales with power, which scales with amplitude squared
    //   rather than plain amplitude, so we use rms rather than mean.
    // - but the fact that we still take the sqrt at the end means we end
    //   up with an average of amplitude values, which means we multiply
    //   by 2 at the end to get back to power (?) - need to try and learn
    //   this some more.
    // - -96 dBFS is roughly the accuracy level of 16-bit audio

    // small note: cpal apparently uses interleaved channels, so
    // when receiving data in eg stereo we'll get entries like
    // [L, R, L, R, ...]. this shouldn't make a huge difference
    // to the calculation except that we'll implicitly end up
    // averaging out all the channels together, which is probably
    // the right thing to do.

    (20.0f32 * rms(data).log10()).clamp(-96.0, 0.0)
}

fn abs_avg(data: &[f32]) -> f32 {
    data.into_iter().map(|&s| s.abs()).sum::<f32>() / data.len() as f32
}
