use crate::app::App;
use std::time::Duration;
use eframe;


impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.request_repaint_after(Duration::from_millis(16));
        self.update(Duration::from_secs_f32(ui.input(|i| i.unstable_dt)));
        let p = ui.painter();
        // TODO: available_size can be infinite: deal with that case sensibly
        let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, ui.available_size());
        let zero = bounds.with_max_x(0.0);
        let t = 1.0 - (-self.levels.dbfs / 96.0);
        let rect = zero.lerp_towards(&bounds, t);
        p.rect_filled(rect, 0, egui::Color32::RED);
    }
}
