/// Selection row budget in DIP: 16 padding + 60 fixed controls + 8 gap.
pub struct SelectionLayout {
    pub icons: bool,
    pub widths: [f32; 4],
}
pub fn selection_layout(viewport: f32, labels: [f32; 4], error: bool) -> SelectionLayout {
    let viewport = if viewport.is_finite() {
        viewport.max(0.)
    } else {
        0.
    };
    let available = (viewport - 84. - if error { 36. } else { 0. }).max(0.);
    let budget = (available - 12.).max(0.);
    let labels = labels.map(|w| if w.is_finite() { w.max(0.) } else { 0. });
    let icons = labels.iter().map(|w| w + 38.).sum::<f32>() <= budget;
    let floor = (budget / 4.).min(36.);
    let natural = labels.map(|w| (w + 14. + if icons { 24. } else { 0. }).max(floor));
    let total = natural.iter().sum::<f32>();
    let widths = if total <= budget {
        natural
    } else {
        let flexible = total - floor * 4.;
        natural.map(|w| floor + (w - floor) * (budget - floor * 4.) / flexible.max(f32::EPSILON))
    };
    SelectionLayout { icons, widths }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_english_keeps_icons_and_all_labels() {
        let labels = [31., 54., 70., 40.];
        let l = selection_layout(466., labels, false);
        assert!(l.icons);
        for (width, text) in l.widths.into_iter().zip(labels) {
            assert!(width >= text + 38.);
        }
        assert!(l.widths.iter().sum::<f32>() + 12. <= 382.001);
    }
    #[test]
    fn long_labels_drop_icons_before_compressing_text() {
        let labels = [60., 85., 125., 60.];
        let l = selection_layout(466., labels, false);
        assert!(!l.icons);
        assert!(l.widths.into_iter().all(|w| w >= 36.));
        assert!(l.widths.iter().sum::<f32>() + 12. <= 382.001);
    }
    #[test]
    fn error_indicator_keeps_its_own_space() {
        let plain = selection_layout(480., [140.; 4], false);
        let error = selection_layout(480., [140.; 4], true);
        assert!(
            (plain.widths.iter().sum::<f32>() - error.widths.iter().sum::<f32>() - 36.).abs()
                < 0.001
        );
    }
    #[test]
    fn widths_remain_bounded_at_minimum_and_invalid_inputs() {
        for viewport in [0., 100., 360., 480., f32::NAN] {
            let l = selection_layout(viewport, [30., 500., f32::NAN, -10.], true);
            assert!(l.widths.into_iter().all(|w| w.is_finite() && w >= 0.));
            let available = if viewport.is_finite() {
                (viewport - 132.).max(0.)
            } else {
                0.
            };
            assert!(l.widths.iter().sum::<f32>() <= available + 0.001);
        }
    }
}
