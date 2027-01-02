use crate::data::LevelsData;
use std::cmp::Ordering;
use std::sync::mpsc;
use std::time::Duration;

pub struct App {
    levels_rx: mpsc::Receiver<LevelsData>,
    pub levels: LevelsData,
}

impl App {
    pub fn new(levels_rx: mpsc::Receiver<LevelsData>) -> Self {
        Self {
            levels_rx,
            levels: LevelsData::min(),
        }
    }

    pub fn update(&mut self, _dt: Duration) {
        self.levels = recv_max(&self.levels_rx, LevelsData::min())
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
