use crate::app::App;
use std::time::Duration;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.request_repaint_after(Duration::from_millis(16));
        self.update(Duration::from_secs_f32(ui.input(|i| i.unstable_dt)));
        let p = ui.painter();
        // TODO: available_size can be infinite: deal with that case sensibly
        let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, ui.available_size());
        let (level_bounds, decay_bounds) = bounds.split_top_bottom_at_fraction(0.5);
        // dbg!(bounds, level_bounds, decay_bounds);
        let level_zero = level_bounds.with_max_x(0.0);
        let level_rect = level_zero.lerp_towards(&level_bounds, self.level_width);
        let level_color = if self.level_is_active { egui::Color32::GREEN } else { egui::Color32::RED };
        p.rect_filled(level_rect, 0, level_color);

        let decay_zero = decay_bounds.with_max_x(0.0);
        let decay_rect = decay_zero.lerp_towards(&decay_bounds, self.decay_width);
        let decay_color = if self.decay_is_active { egui::Color32::DARK_GREEN } else { egui::Color32::DARK_BLUE };
        p.rect_filled(decay_rect, 0, decay_color);
    }
}
