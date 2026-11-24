/// Invalidate late release-wait completions, restore committed bindings first,
/// then leave recording. A failed restore must not silently discard this state.
pub fn finish(
    recording: &mut Option<String>,
    epoch: &mut u64,
    restore: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    if recording.is_none() {
        return Ok(());
    }
    *epoch = epoch.wrapping_add(1);
    restore()?;
    *recording = None;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_restores_saved_bindings_before_clearing_recording() {
        let saved = ["Alt+7", "Alt+8", "Alt+9", "Alt+6"];
        let mut registered = Vec::new();
        let mut recording = Some("selectionHotkey".into());
        let mut epoch = 4;
        finish(&mut recording, &mut epoch, || {
            registered.extend(saved);
            Ok(())
        })
        .unwrap();
        assert_eq!(registered, saved);
        assert!(recording.is_none());
        assert_eq!(epoch, 5);
    }
    #[test]
    fn restore_failure_retains_recording_and_invalidates_late_completions() {
        let mut recording = Some("inputTranslateHotkey".into());
        let mut epoch = 8;
        let old_epoch = epoch;
        let error = finish(&mut recording, &mut epoch, || Err("occupied".into())).unwrap_err();
        assert_eq!(error, "occupied");
        assert!(recording.is_some());
        assert_ne!(epoch, old_epoch);
        finish(&mut recording, &mut epoch, || Ok(())).unwrap();
        assert!(recording.is_none());
    }
    #[test]
    fn no_recording_does_not_reregister_or_change_the_epoch() {
        let mut recording = None;
        let mut epoch = 2;
        finish(&mut recording, &mut epoch, || {
            panic!("unexpected hotkey replacement")
        })
        .unwrap();
        assert_eq!(epoch, 2);
    }
}
