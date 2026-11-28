use crate::i18n::Texts;
use leptos::server_fn::codec::JsonEncoding;
use leptos::server_fn::error::{FromServerFnError, ServerFnErrorErr};
use serde::{Deserialize, Serialize};

/// Error every server fn returns. Show users `message`, not `Display`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, thiserror::Error)]
pub enum ApiError {
    /// Request refused for a reason the user can fix. Worded in the request's language.
    #[error("{0}")]
    Rejected(String),
    #[error("unauthorized")]
    Unauthorized,
    /// Missing, or not visible to the caller. Worded in the request's language.
    #[error("{0}")]
    NotFound(String),
    /// Details are logged on the server, never sent.
    #[error("internal error")]
    Internal,
    #[error("transport: {0}")]
    Transport(ServerFnErrorErr),
}

impl ApiError {
    /// What to tell the user.
    pub fn message(&self, t: &Texts) -> String {
        match self {
            Self::Rejected(msg) | Self::NotFound(msg) => msg.clone(),
            Self::Unauthorized => t.err_sign_in.into(),
            Self::Internal => t.err_internal.into(),
            Self::Transport(_) => t.err_unreachable.into(),
        }
    }
}

impl FromServerFnError for ApiError {
    type Encoder = JsonEncoding;

    fn from_server_fn_error(e: ServerFnErrorErr) -> Self {
        Self::Transport(e)
    }
}

#[cfg(feature = "ssr")]
impl ApiError {
    pub(crate) fn internal(e: impl std::fmt::Display) -> Self {
        tracing::error!(error = %e, "internal error");
        Self::Internal
    }

    /// Set the reply's HTTP status to match (Leptos defaults errors to 500).
    /// Server-side errors should pass through here.
    pub(crate) fn reply(self) -> Self {
        use axum::http::StatusCode;
        let status = match self {
            Self::Rejected(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Internal | Self::Transport(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        if let Some(res) = leptos::prelude::use_context::<leptos_axum::ResponseOptions>() {
            res.set_status(status);
        }
        self
    }
}

#[cfg(feature = "ssr")]
impl From<crate::backend::accounts::AccountError> for ApiError {
    fn from(e: crate::backend::accounts::AccountError) -> Self {
        use crate::backend::accounts::{AccountError as E, Password, Username};
        let t = super::language::texts();
        let rejected = |msg: &str| Self::Rejected(msg.to_owned());
        match e {
            E::Internal(msg) => Self::internal(msg),
            // user vanished mid-request (e.g. deleted in another tab)
            E::NotFound => Self::Unauthorized,
            E::InvalidUsername => Self::Rejected((t.err_username)(Username::MIN, Username::MAX)),
            E::InvalidPassword => Self::Rejected((t.err_password)(Password::MIN, Password::MAX)),
            E::UsernameTaken => rejected(t.err_username_taken),
            E::WrongCredentials => rejected(t.err_wrong_credentials),
            E::WrongPassword => rejected(t.err_wrong_password),
            E::DemoteSelf => rejected(t.err_demote_self),
            E::LastAdmin => rejected(t.err_last_admin),
            E::Banned => rejected(t.err_banned),
        }
        .reply()
    }
}

#[cfg(feature = "ssr")]
impl From<crate::backend::site::SiteError> for ApiError {
    fn from(e: crate::backend::site::SiteError) -> Self {
        use crate::backend::site::SiteError as E;
        let t = super::language::texts();
        match e {
            E::Internal(msg) => Self::internal(msg),
            E::NotFound => Self::NotFound(t.page_not_found.into()),
            E::InvalidName { max } => Self::Rejected((t.err_site_name)(max)),
            E::InvalidColor => Self::Rejected(t.err_color.into()),
            E::InvalidTheme => Self::Rejected(t.err_theme.into()),
        }
        .reply()
    }
}

#[cfg(feature = "ssr")]
impl From<crate::backend::surveys::SurveyError> for ApiError {
    fn from(e: crate::backend::surveys::SurveyError) -> Self {
        use crate::backend::surveys::SurveyError as E;
        let t = super::language::texts();
        match e {
            E::Internal(msg) => Self::internal(msg),
            E::NotFound => Self::NotFound(t.err_survey_not_found.into()),
            E::WrongPassword => Self::Rejected(t.err_survey_password.into()),
            E::Changed => Self::Rejected(t.err_survey_changed.into()),
            E::Invalid(problem) => Self::Rejected(words::invalid(t, &problem)),
        }
        .reply()
    }
}

/// Survey problems in words.
#[cfg(feature = "ssr")]
mod words {
    use crate::backend::surveys::{AnswerProblem as A, Invalid as I, QuestionProblem as Q};
    use crate::i18n::Texts;

    pub fn invalid(t: &Texts, problem: &I) -> String {
        match problem {
            I::UploadsOff => t.err_uploads_off.into(),
            I::NameLength { max } => (t.err_name)(*max),
            I::DescriptionTooLong => t.err_description_long.into(),
            I::PasswordLength { max } => (t.err_survey_password_length)(*max),
            I::SectionCount { max } => (t.err_section_count)(*max),
            I::QuestionCount { max } => (t.err_question_count)(*max),
            I::SectionDescriptionTooLong => t.err_section_description_long.into(),
            I::Question { n, problem } => (t.err_question)(*n, &question(t, problem)),
            I::AnsweredTwice => t.err_answered_twice.into(),
            I::UnknownQuestion => t.err_unknown_question.into(),
            I::Required { n } => (t.err_required)(*n),
            I::MustBeOn { n } => (t.err_must_be_on)(*n),
            I::UploadsTooLarge { max_mb } => (t.err_uploads_total)(*max_mb),
            I::Answer { n, problem } => (t.err_answer)(*n, &answer(t, problem)),
        }
    }

    fn question(t: &Texts, problem: &Q) -> String {
        match problem {
            Q::TextLength { max } => (t.q_text)(*max),
            Q::DescriptionTooLong => t.q_description_long.into(),
            Q::TooManyDecimals { max } => (t.q_decimals)(*max),
            Q::BoundScale { bound, decimals } => (t.q_bound_scale)(&bound.to_string(), *decimals),
            Q::MinAboveMax => t.q_min_above_max.into(),
            Q::OptionCount { min, max } => (t.q_option_count)(*min, *max),
            Q::OptionText { max } => (t.q_option_text)(*max),
            Q::Picks { options } => (t.q_picks)(*options),
            Q::ShowIfSource => t.q_show_if_source.into(),
            Q::ShowIfValue => t.q_show_if_value.into(),
            Q::ShowIfCount { max } => (t.q_show_if_count)(*max),
        }
    }

    fn answer(t: &Texts, problem: &A) -> String {
        match problem {
            A::TextTooLong { max } => (t.a_text_long)(*max),
            A::FileTooLarge { max_mb } => (t.a_file_large)(*max_mb),
            A::WrongType => t.a_wrong_type.into(),
            A::NotText => t.a_not_text.into(),
            A::NotNumber => t.a_not_number.into(),
            A::WholeNumber => t.a_whole_number.into(),
            A::TooManyDecimals { max } => (t.a_decimals)(*max),
            A::NumberTooLarge => t.a_number_large.into(),
            A::OutOfRange { min, max } => {
                let (min, max) = (min.map(|d| d.to_string()), max.map(|d| d.to_string()));
                (t.a_range)(min.as_deref(), max.as_deref())
            }
            A::UnknownOption => t.a_unknown_option.into(),
            A::Picks { min, max } => (t.a_picks)(*min, *max),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::backend::surveys::Decimal;
        use crate::i18n::Lang;

        #[test]
        fn words_compose() {
            let en = Lang::En.texts();
            let range = I::Answer {
                n: 3,
                problem: A::OutOfRange {
                    min: Decimal::parse("0"),
                    max: Decimal::parse("40"),
                },
            };
            assert_eq!(invalid(en, &range), "Answer 3: must be between 0 and 40.");
            let picks = I::Question {
                n: 2,
                problem: Q::Picks { options: 4 },
            };
            assert_eq!(
                invalid(en, &picks),
                "Question 2: picks must be within 1–4, minimum first."
            );
            let ru = Lang::Ru.texts();
            assert_eq!(invalid(ru, &I::Required { n: 1 }), "Вопрос 1 обязателен.");
        }
    }
}
