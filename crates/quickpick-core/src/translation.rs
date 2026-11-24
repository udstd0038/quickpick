use crate::app_settings::AppSettings;

#[derive(Clone, Copy)]
pub enum TranslationKind {
    Input,
    Result,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageDirection {
    pub source: String,
    pub target: String,
}
impl LanguageDirection {
    /// Read committed defaults once when a new tool session starts.
    pub fn defaults(settings: &AppSettings, kind: TranslationKind) -> Self {
        match kind {
            TranslationKind::Input => Self {
                source: settings.input_translate_source_language.clone(),
                target: settings.input_translate_target_language.clone(),
            },
            TranslationKind::Result => Self {
                source: "auto".into(),
                target: settings.translation_target_language.clone(),
            },
        }
    }
    /// Detection is not a concrete language and cannot be a translation target.
    pub fn swapped(&self) -> Option<Self> {
        (self.source != "auto").then(|| Self {
            source: self.target.clone(),
            target: self.source.clone(),
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn input_uses_both_saved_languages_independently_of_result_defaults() {
        let s = AppSettings {
            input_translate_source_language: "en".into(),
            input_translate_target_language: "zh-Hans".into(),
            translation_target_language: "ja".into(),
            ..AppSettings::default()
        };
        assert_eq!(
            LanguageDirection::defaults(&s, TranslationKind::Input),
            LanguageDirection {
                source: "en".into(),
                target: "zh-Hans".into()
            }
        );
        assert_eq!(
            LanguageDirection::defaults(&s, TranslationKind::Result),
            LanguageDirection {
                source: "auto".into(),
                target: "ja".into()
            }
        );
    }
    #[test]
    fn new_sessions_use_latest_defaults_without_mutating_an_existing_direction() {
        let mut s = AppSettings::default();
        let mut active = LanguageDirection::defaults(&s, TranslationKind::Input);
        active.source = "fr".into();
        active.target = "de".into();
        s.input_translate_source_language = "en".into();
        s.input_translate_target_language = "ja".into();
        s.translation_target_language = "ko".into();
        assert_eq!(
            active,
            LanguageDirection {
                source: "fr".into(),
                target: "de".into()
            }
        );
        assert_eq!(
            LanguageDirection::defaults(&s, TranslationKind::Input),
            LanguageDirection {
                source: "en".into(),
                target: "ja".into()
            }
        );
        assert_eq!(
            LanguageDirection::defaults(&s, TranslationKind::Result).target,
            "ko"
        );
    }
    #[test]
    fn auto_direction_cannot_be_swapped_and_remains_unchanged() {
        let d = LanguageDirection {
            source: "auto".into(),
            target: "zh-Hans".into(),
        };
        assert_eq!(d.swapped(), None);
        assert_eq!(d.source, "auto");
        assert_eq!(d.target, "zh-Hans");
    }
    #[test]
    fn concrete_directions_swap_and_round_trip() {
        let d = LanguageDirection {
            source: "en".into(),
            target: "zh-Hans".into(),
        };
        let reverse = d.swapped().unwrap();
        assert_eq!(reverse.source, "zh-Hans");
        assert_eq!(reverse.target, "en");
        assert_eq!(reverse.swapped().unwrap(), d);
    }
}
