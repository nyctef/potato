use crate::app::App;
use crate::data::LevelsData;
use std::sync::mpsc;
use std::time::Duration;
use std::cmp::Ordering;
use eframe;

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

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.request_repaint_after(Duration::from_millis(16));
        let p = ui.painter();
        let levels = recv_max(&self.levels_rx, LevelsData::min());
        // TODO: available_size can be infinite: deal with that case sensibly
        let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, ui.available_size());
        let zero = bounds.with_max_x(0.0);
        let t = 1.0 - (-levels.dbfs / 96.0);
        let rect = zero.lerp_towards(&bounds, t);
        p.rect_filled(rect, 0, egui::Color32::RED);
    }
}
