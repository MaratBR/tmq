//! Interface languages and their texts. Compiled for both targets.
//! Survey content is written by its owner and is never translated.
//!
//! Add a text: a field on `Texts`, then a value in every language file.
//! Add a language: a `Lang` variant and a file with its `Texts`.

mod en;
mod ru;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    pub const ALL: [Self; 2] = [Self::En, Self::Ru];
    /// Used when nothing else picks a language.
    pub const FALLBACK: Self = Self::En;

    /// BCP 47 primary tag, as in `<html lang>`.
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
        }
    }

    /// Name in the language itself, for the picker.
    pub fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ru => "Русский",
        }
    }

    /// Case-insensitive primary tag ("ru", "RU").
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|l| l.code().eq_ignore_ascii_case(code.trim()))
    }

    /// Best language in an `Accept-Language` header that we have.
    /// Regions are ignored ("ru-RU" is Russian); `q=0` excludes.
    pub fn negotiate(header: &str) -> Option<Self> {
        let mut best: Option<(f32, Self)> = None;
        for item in header.split(',') {
            let mut parts = item.split(';');
            let tag = parts.next().unwrap_or_default().trim();
            let q = match parts.find_map(|p| p.trim().strip_prefix("q=")) {
                Some(q) => match q.trim().parse::<f32>() {
                    Ok(q) => q,
                    Err(_) => continue,
                },
                None => 1.0,
            };
            let primary = tag.split('-').next().unwrap_or_default();
            if let Some(lang) = Self::parse(primary)
                && q > 0.0
                && best.is_none_or(|(b, _)| q > b)
            {
                best = Some((q, lang));
            }
        }
        best.map(|(_, lang)| lang)
    }

    pub fn texts(self) -> &'static Texts {
        match self {
            Self::En => &en::TEXTS,
            Self::Ru => &ru::TEXTS,
        }
    }
}

/// Every interface text in one language. Messages are short plain sentences
/// ending with a period. Parts of a longer message (`a_*`, `q_*`) start lowercase.
pub struct Texts {
    // shell and header
    pub page_not_found: &'static str,
    pub sign_in: &'static str,
    pub sign_up: &'static str,
    pub sign_out: &'static str,
    pub dark_mode: &'static str,
    pub light_mode: &'static str,
    pub language: &'static str,

    // home: "{before}<username>{after}"
    pub home_title: &'static str,
    pub home_lead: &'static str,
    pub home_signed_in_before: &'static str,
    pub home_signed_in_after: &'static str,
    pub home_create_account: &'static str,
    /// What the site does: (title, text) each.
    pub home_points: [(&'static str, &'static str); 3],

    // sign in, sign up
    pub username: &'static str,
    pub password: &'static str,
    pub username_hint: &'static str,
    pub password_hint: &'static str,
    pub create_account: &'static str,
    pub no_account: &'static str,
    pub have_account: &'static str,

    // account
    pub account: &'static str,
    pub new_username: &'static str,
    pub save_username: &'static str,
    pub username_changed: &'static str,
    pub current_password: &'static str,
    pub new_password: &'static str,
    pub signs_out_others: &'static str,
    pub change_password: &'static str,
    pub password_changed: &'static str,
    pub delete_account: &'static str,
    pub delete_warning: &'static str,
    pub delete_my_account: &'static str,

    // survey
    pub answered_before: &'static str,
    pub required_note: &'static str,
    pub submit: &'static str,
    pub no_passwords: &'static str,
    pub question_missing: &'static str,
    pub answer_missing: &'static str,
    pub back: &'static str,
    pub next: &'static str,
    /// Paged survey progress: step, of steps.
    pub step_of: fn(usize, usize) -> String,
    pub thank_you: &'static str,
    pub answers_sent: &'static str,

    // questions
    pub optional: &'static str,
    pub your_answer: &'static str,
    pub choose_exactly: fn(u8) -> String,
    pub choose_range: fn(u8, u8) -> String,
    /// Number rules: decimals, then bounds as plain decimal text.
    pub number_hint: fn(u8, Option<&str>, Option<&str>) -> String,
    pub decrease: &'static str,
    pub increase: &'static str,
    pub no: &'static str,
    pub yes: &'static str,
    pub editor_mode: &'static str,
    pub write: &'static str,
    pub preview: &'static str,
    pub bold: &'static str,
    pub italic: &'static str,
    pub link: &'static str,
    pub bulleted_list: &'static str,
    pub code: &'static str,
    pub write_answer: &'static str,
    pub markdown_supported: &'static str,
    /// Followed by `browse`.
    pub drop_file: &'static str,
    pub browse: &'static str,
    pub up_to_mb: fn(u64) -> String,
    pub sent_with_answers: &'static str,
    pub remove_file: &'static str,
    /// Badge for a file without a short extension.
    pub file_badge: &'static str,

    // errors
    pub err_sign_in: &'static str,
    pub err_internal: &'static str,
    pub err_unreachable: &'static str,
    pub err_unreadable_answers: &'static str,
    /// Length bounds.
    pub err_username: fn(usize, usize) -> String,
    pub err_password: fn(usize, usize) -> String,
    pub err_username_taken: &'static str,
    pub err_wrong_credentials: &'static str,
    pub err_wrong_password: &'static str,
    pub err_survey_not_found: &'static str,
    pub err_survey_password: &'static str,
    pub err_uploads_off: &'static str,

    // survey settings; numbers are maximums unless named
    pub err_name: fn(usize) -> String,
    pub err_description_long: &'static str,
    pub err_survey_password_length: fn(usize) -> String,
    pub err_section_count: fn(usize) -> String,
    pub err_question_count: fn(usize) -> String,
    pub err_section_description_long: &'static str,
    /// Question number, then one of `q_*`.
    pub err_question: fn(usize, &str) -> String,
    pub q_text: fn(usize) -> String,
    pub q_description_long: &'static str,
    pub q_decimals: fn(u8) -> String,
    /// Bound, decimals.
    pub q_bound_scale: fn(&str, u8) -> String,
    pub q_min_above_max: &'static str,
    /// Fewest, most.
    pub q_option_count: fn(usize, usize) -> String,
    pub q_option_text: fn(usize) -> String,
    /// Number of options.
    pub q_picks: fn(usize) -> String,
    /// Part of `err_question`.
    pub q_show_if_source: &'static str,
    pub q_show_if_value: &'static str,
    pub q_show_if_count: fn(usize) -> String,

    // answers; numbers are question numbers or maximums
    pub err_answered_twice: &'static str,
    pub err_unknown_question: &'static str,
    pub err_required: fn(usize) -> String,
    pub err_must_be_on: fn(usize) -> String,
    pub err_uploads_total: fn(usize) -> String,
    /// Question number, then one of `a_*`.
    pub err_answer: fn(usize, &str) -> String,
    pub a_text_long: fn(usize) -> String,
    pub a_file_large: fn(usize) -> String,
    pub a_wrong_type: &'static str,
    pub a_not_text: &'static str,
    pub a_not_number: &'static str,
    pub a_whole_number: &'static str,
    pub a_decimals: fn(u8) -> String,
    pub a_number_large: &'static str,
    /// Bounds as decimal text; at least one is set.
    pub a_range: fn(Option<&str>, Option<&str>) -> String,
    pub a_unknown_option: &'static str,
    /// Fewest, most picks.
    pub a_picks: fn(u8, u8) -> String,

    // admin
    /// Header link to the admin page.
    pub admin: &'static str,
    pub admin_title: &'static str,
    pub count_users: &'static str,
    pub count_surveys: &'static str,
    pub count_responses: &'static str,
    pub site_settings: &'static str,
    pub site_name: &'static str,
    pub site_name_hint: &'static str,
    pub allow_sign_up: &'static str,
    pub allow_sign_up_hint: &'static str,
    pub hide_from_search: &'static str,
    pub hide_from_search_hint: &'static str,
    pub theme: &'static str,
    pub theme_hint: &'static str,
    pub primary_color: &'static str,
    pub primary_color_hint: &'static str,
    /// Names of `ui::color_picker::PRESETS`, in order.
    pub preset_colors: [&'static str; 9],
    pub custom_color: &'static str,
    pub survey_colors: &'static str,
    pub survey_colors_hint: &'static str,
    pub save_settings: &'static str,
    pub settings_saved: &'static str,
    pub role_admin: &'static str,
    pub role_user: &'static str,
    /// Marks the signed-in user in the users list.
    pub you: &'static str,
    pub make_admin: &'static str,
    pub remove_admin: &'static str,
    pub role_banned: &'static str,
    pub ban: &'static str,
    pub unban: &'static str,
    /// Label of the admin sidebar.
    pub admin_sections: &'static str,
    pub admin_overview: &'static str,
    pub database: &'static str,
    pub database_hint: &'static str,
    pub download_database: &'static str,
    pub add_user: &'static str,
    pub add_user_hint: &'static str,
    pub new_user_admin: &'static str,
    pub new_user_admin_hint: &'static str,
    pub user_added: &'static str,
    /// Label of a list's page links.
    pub pages: &'static str,
    pub page_previous: &'static str,
    pub page_next: &'static str,
    /// Page, of pages.
    pub page_of: fn(u32, u32) -> String,
    pub sign_ups_closed: &'static str,
    /// "{before}<username>{after}" on the sign-in and sign-up pages
    pub signed_in_before: &'static str,
    pub signed_in_after: &'static str,
    /// Maximum length.
    pub err_theme: &'static str,
    pub err_site_name: fn(usize) -> String,
    pub err_color: &'static str,
    /// A change came without this session's CSRF token (old page or another site).
    pub err_csrf: &'static str,
    pub err_demote_self: &'static str,
    pub err_last_admin: &'static str,
    pub err_banned: &'static str,

    // editor
    pub my_surveys: &'static str,
    pub new_survey: &'static str,
    pub edit_survey: &'static str,
    pub no_surveys: &'static str,
    /// "<link>{surveys_sign_in}</link>{surveys_signed_out}"
    pub surveys_sign_in: &'static str,
    pub surveys_signed_out: &'static str,
    pub edit: &'static str,
    pub responses: fn(u64) -> String,
    pub open_survey: &'static str,
    pub survey_name: &'static str,
    pub survey_description: &'static str,
    /// Switch: the survey has a color of its own.
    pub survey_own_color: &'static str,
    pub survey_own_color_hint: &'static str,
    pub survey_color: &'static str,
    /// Section number.
    pub section_n: fn(usize) -> String,
    pub section_intro: &'static str,
    pub add_section: &'static str,
    pub remove_section: &'static str,
    /// Question number.
    pub question_n: fn(usize) -> String,
    pub question_text: &'static str,
    pub question_details: &'static str,
    pub question_kind: &'static str,
    pub kind_text: &'static str,
    pub kind_rich_text: &'static str,
    pub kind_number: &'static str,
    pub kind_choice: &'static str,
    pub kind_bool: &'static str,
    pub kind_file: &'static str,
    pub required: &'static str,
    pub options_one_per_line: &'static str,
    pub fewest_picks: &'static str,
    pub most_picks: &'static str,
    pub decimal_places: &'static str,
    pub minimum: &'static str,
    pub maximum: &'static str,
    pub no_limit_hint: &'static str,
    pub show_if: &'static str,
    pub show_if_hint: &'static str,
    /// Label of the condition's question picker.
    pub show_if_source: &'static str,
    pub pick_question: &'static str,
    /// Question number and text, in the condition's question picker.
    pub question_n_text: fn(usize, &str) -> String,
    pub show_if_any_of: &'static str,
    pub switch_state: &'static str,
    pub switched_on: &'static str,
    pub switched_off: &'static str,
    pub show_if_range_hint: &'static str,
    pub add_condition: &'static str,
    pub remove_condition: &'static str,
    pub add_question: &'static str,
    pub remove_question: &'static str,
    pub move_up: &'static str,
    pub move_down: &'static str,
    pub save_survey: &'static str,
    pub survey_saved: &'static str,
    pub delete_survey: &'static str,
    pub delete_survey_warning: &'static str,
    pub delete_for_good: &'static str,
    pub cancel: &'static str,
    /// Editor note: the current version has `n` responses.
    pub edit_answered_warning: fn(u64) -> String,
    pub err_survey_changed: &'static str,
    /// Part of `err_question`.
    pub q_bound_not_number: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_codes() {
        assert_eq!(Lang::parse("ru"), Some(Lang::Ru));
        assert_eq!(Lang::parse(" EN "), Some(Lang::En));
        assert_eq!(Lang::parse("de"), None);
        assert_eq!(Lang::parse(""), None);
    }

    #[test]
    fn negotiate_picks_best_known() {
        let n = Lang::negotiate;
        assert_eq!(n("ru-RU,ru;q=0.9,en-US;q=0.8,en;q=0.7"), Some(Lang::Ru));
        assert_eq!(n("de-DE, en;q=0.5, ru;q=0.6"), Some(Lang::Ru));
        assert_eq!(n("zh-CN,zh;q=0.9"), None);
        assert_eq!(n("ru;q=0, en;q=0.1"), Some(Lang::En));
        assert_eq!(n("ru;q=bad, en;q=0.1"), Some(Lang::En));
        assert_eq!(n("*"), None);
        assert_eq!(n(""), None);
    }

    #[test]
    fn russian_plurals_read() {
        let t = Lang::Ru.texts();
        assert_eq!((t.a_picks)(2, 2), "выберите 2 варианта.");
        assert_eq!((t.a_picks)(5, 5), "выберите 5 вариантов.");
        assert_eq!((t.a_picks)(1, 3), "выберите от 1 до 3 вариантов.");
        assert_eq!((t.a_text_long)(10_000), "не больше 10000 символов.");
        assert_eq!((t.a_decimals)(1), "не больше 1 знака после запятой.");
        assert_eq!(
            (t.number_hint)(0, Some("-12"), Some("14")),
            "Целое число, от -12 до 14"
        );
    }
}
