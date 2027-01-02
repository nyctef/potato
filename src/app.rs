use crate::data::LevelsData;
use std::cmp::Ordering;
use std::sync::mpsc;
use std::time::Duration;

pub struct App {
    levels_rx: mpsc::Receiver<LevelsData>,
    // audio level at the current instant (0.0-1.0)
    pub level_width: f32,
    // whether the current instant level counts as active
    pub level_is_active: bool,
    // decay timer bar width (falls from 1 to 0)
    pub decay_width: f32,
    // whether the current decay level counts as active
    pub decay_is_active: bool,
}

impl App {
    pub fn new(levels_rx: mpsc::Receiver<LevelsData>) -> Self {
        Self {
            levels_rx,
            level_width: 0.0,
            level_is_active: false,
            decay_width: 0.0,
            decay_is_active: false,
        }
    }

    pub fn update(&mut self, dt: Duration) {
        // TODO: we currently:
        //   - for each batch of samples get the RMS dBFS of that
        //     batch (which is pretty tiny - eg last I saw we were
        //     getting only 1024 samples at a time)
        //   - then for each egui update we run through all the
        //     collected per-batch averages we've seen and take
        //     the max.
        //
        //  this is pretty arbitrary and the results aren't super
        //  meaningful
        //
        //  it'd be nice to be more deliberate here - if we're
        //  going to take an average we should probably be
        //  averaging over a well-defined period of time to be
        //  more meaningful. alternatively we should just take the
        //  max peak sample and be done with it.
        //
        //  it's not a huge priority though since the current
        //  approach seems to work well enough and we're not
        //  really looking for a "correct" answer for this app.
        let levels = recv_max(&self.levels_rx, LevelsData::min());
        self.level_width = 1.0 - (-levels.dbfs / 96.0);
        // TODO: make this threshold configurable (draggable?)
        self.level_is_active = self.level_width >= 0.5;
        if self.level_is_active {
            self.decay_width = 1.0;
        } else {
            self.decay_width -= dt.as_secs_f32();
            self.decay_width = self.decay_width.max(0.0);
        }
        // this threshold should probably also be configurable
        self.decay_is_active = self.decay_width >= 0.5;
    }
}

fn recv_max<T>(rx: &mpsc::Receiver<T>, min_value: T) -> T
where
    T: PartialOrd,
{
    let mut result = min_value;
    while let Ok(x) = rx.try_recv() {
        if x.partial_cmp(&result) == Some(Ordering::Greater) {
            result = x
        }
    }
    result
}
