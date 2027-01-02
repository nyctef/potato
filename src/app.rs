use std::sync::mpsc;
use crate::data::LevelsData;

pub struct App {
    // TODO: make private
    pub levels_rx: mpsc::Receiver<LevelsData>,
}

impl App {
    pub fn new(levels_rx: mpsc::Receiver<LevelsData>) -> Self {
        Self { levels_rx }
    }
}
