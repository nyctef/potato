use crate::data::LevelsData;
use std::cmp::Ordering;
use std::sync::mpsc;
use std::time::Duration;

pub struct App {
    levels_rx: mpsc::Receiver<LevelsData>,
    pub level_width: f32,
}

impl App {
    pub fn new(levels_rx: mpsc::Receiver<LevelsData>) -> Self {
        Self {
            levels_rx,
            level_width: 0.0,
        }
    }

    pub fn update(&mut self, _dt: Duration) {
        let levels = recv_max(&self.levels_rx, LevelsData::min());
        self.level_width = 1.0 - (-levels.dbfs / 96.0);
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
