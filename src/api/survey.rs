//! Answering surveys: load one by its link, submit a response.

use super::ApiError;
#[cfg(feature = "ssr")]
use super::session;
use leptos::prelude::*;
use leptos::server_fn::codec::{MultipartData, MultipartFormData};
use serde::{Deserialize, Serialize};

/// A survey as a respondent sees it. Descriptions are raw Markdown.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurveyView {
    /// Link key, as in `/s/{key}`.
    pub key: String,
    pub name: String,
    pub description: String,
    pub sections: Vec<SectionView>,
    /// Warn a browser that already sent answers (remembered by the ui) before it sends again.
    pub warn_double_submit: bool,
    /// Own accent `#rrggbb`, while the site allows survey colors; `None` = the site's.
    pub color: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SectionView {
    pub description: String,
    pub questions: Vec<QuestionView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QuestionView {
    pub id: i64,
    pub kind: KindView,
    pub required: bool,
    pub text: String,
    pub description: String,
    /// Shown only while all match; empty = always. A hidden question is not required, and
    /// the server drops its answer.
    pub show_if: Vec<ConditionView>,
}

/// An earlier question's answer that a question needs to show. Also used by the editor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConditionView {
    /// Survey-wide index (from 0, display order) of an earlier choice, switch or number
    /// question.
    pub source: usize,
    pub when: WhenView,
}

/// Fits the source's kind. A hidden or unanswered source never matches.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum WhenView {
    /// Choice: any of these options picked (bit i = option i).
    Picked(u64),
    /// Switch: in this state.
    Switch(bool),
    /// Number: answered and within the bounds (inclusive). Decimal text, empty for none.
    Range { min: String, max: String },
}

impl QuestionView {
    /// Form field name of this question's answer.
    pub fn field(&self) -> String {
        field_name(self.id)
    }
}

fn field_name(question_id: i64) -> String {
    format!("q{question_id}")
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum KindView {
    Text,
    RichText,
    /// Bounds as decimal text.
    Number {
        decimals: u8,
        min: Option<String>,
        max: Option<String>,
    },
    /// Picking one option = `min == max == 1`. Field values are option indexes.
    Choice {
        options: Vec<String>,
        min: u8,
        max: u8,
    },
    /// Checkbox: present = on.
    Bool,
    File {
        /// Most bytes per file.
        max_size: u64,
    },
}

#[server]
pub async fn get_survey(key: String) -> Result<SurveyView, ApiError> {
    let state = session::state()?;
    let survey = state.surveys.open(convert::key(&key)?, None).await?;
    let own_color = state.site.get().survey_colors;
    let mut view = SurveyView::from(survey);
    if !own_color {
        view.color = None;
    }
    Ok(view)
}

/// Fields: `key`, optional `focus` (`1` keeps focus mode), then one per answer named by
/// `QuestionView::field`.
/// On success redirects to the thank-you page.
#[server(input = MultipartFormData)]
pub async fn submit_survey(data: MultipartData) -> Result<(), ApiError> {
    use crate::backend::surveys::ClientInfo;
    use axum::http::{header, request::Parts};

    let state = session::state()?;
    let fields = convert::read_fields(data).await?;
    // focus mode (`?focus=1`, e.g. in an iframe) carries on to the thank-you page
    let focus = fields
        .iter()
        .any(|f| f.name == "focus" && f.data[..] == *b"1");
    let key = fields
        .iter()
        .find(|f| f.name == "key")
        .map(|f| String::from_utf8_lossy(&f.data).into_owned())
        .unwrap_or_default();
    let key = convert::key(&key)?;
    let survey = state.surveys.get(key).await?;
    let answers = convert::answers(&survey, fields)?;

    let user_agent = use_context::<Parts>().and_then(|p| {
        p.headers
            .get(header::USER_AGENT)?
            .to_str()
            .ok()
            .map(str::to_owned)
    });
    let client = ClientInfo {
        ip: None,
        user_agent,
    };
    state.surveys.submit(key, None, answers, client).await?;
    let query = if focus { "?focus=1" } else { "" };
    leptos_axum::redirect(&format!("/s/{key}/done{query}"));
    Ok(())
}

#[cfg(feature = "ssr")]
mod convert {
    use super::*;
    use crate::backend::surveys::{
        AccessKey, Answer, AnswerProblem, AnswerValue, Condition, Decimal, Invalid, Question,
        QuestionKind, Survey, SurveyError, SurveyFlags, Upload, When, limits,
    };
    use std::collections::HashMap;

    pub fn key(raw: &str) -> Result<AccessKey, ApiError> {
        AccessKey::parse(raw).ok_or_else(|| SurveyError::NotFound.into())
    }

    pub struct Field {
        pub name: String,
        /// Set for file inputs, empty if no file was picked.
        pub file_name: Option<String>,
        pub content_type: String,
        pub data: Vec<u8>,
    }

    /// All fields of the form. Size is capped by the request body limit.
    pub async fn read_fields(data: MultipartData) -> Result<Vec<Field>, ApiError> {
        let unreadable = |_| {
            let msg = crate::api::language::texts().err_unreadable_answers;
            ApiError::Rejected(msg.into()).reply()
        };
        let mut form = data
            .into_inner()
            .ok_or_else(|| ApiError::internal("multipart data missing"))?;
        let mut fields = Vec::new();
        while let Some(field) = form.next_field().await.map_err(unreadable)? {
            let name = field.name().unwrap_or_default().to_owned();
            let file_name = field.file_name().map(str::to_owned);
            let content_type = field
                .content_type()
                .map(ToString::to_string)
                .unwrap_or_default();
            let data = field.bytes().await.map_err(unreadable)?.to_vec();
            fields.push(Field {
                name,
                file_name,
                content_type,
                data,
            });
        }
        Ok(fields)
    }

    /// Form fields to typed answers; `Survey::check_answers` does the rules.
    pub fn answers(survey: &Survey, fields: Vec<Field>) -> Result<Vec<Answer>, ApiError> {
        let questions: HashMap<String, (usize, &Question)> = survey
            .questions()
            .enumerate()
            .map(|(i, q)| (field_name(q.id.0), (i + 1, q)))
            .collect();
        let mut out: Vec<Answer> = Vec::new();
        for field in fields {
            if field.name == "key" || field.name == "focus" {
                continue;
            }
            let Some(&(n, q)) = questions.get(&field.name) else {
                return Err(SurveyError::from(Invalid::UnknownQuestion).into());
            };
            let bad = |problem| ApiError::from(SurveyError::from(Invalid::Answer { n, problem }));
            let text =
                || String::from_utf8(field.data.clone()).map_err(|_| bad(AnswerProblem::NotText));
            let value = match &q.kind {
                QuestionKind::Text | QuestionKind::RichText => AnswerValue::Text(text()?),
                QuestionKind::Number(_) => {
                    let text = text()?;
                    if text.trim().is_empty() {
                        continue;
                    }
                    AnswerValue::Number(
                        Decimal::parse(text.trim()).ok_or_else(|| bad(AnswerProblem::NotNumber))?,
                    )
                }
                QuestionKind::Choice(_) => {
                    let bit = text()?
                        .parse::<u32>()
                        .ok()
                        .and_then(|i| 1u64.checked_shl(i))
                        .ok_or_else(|| bad(AnswerProblem::UnknownOption))?;
                    // checkboxes send one field per pick
                    if let Some(Answer {
                        value: AnswerValue::Choices(mask),
                        ..
                    }) = out.iter_mut().find(|a| a.question_id == q.id)
                    {
                        *mask |= bit;
                        continue;
                    }
                    AnswerValue::Choices(bit)
                }
                QuestionKind::Bool => AnswerValue::Bool(true),
                QuestionKind::File => AnswerValue::Upload(Upload {
                    name: field.file_name.unwrap_or_default(),
                    content_type: field.content_type,
                    data: field.data,
                }),
            };
            out.push(Answer {
                question_id: q.id,
                value,
            });
        }
        Ok(out)
    }

    impl From<Survey> for SurveyView {
        fn from(s: Survey) -> Self {
            Self {
                key: s.access_key.to_string(),
                name: s.name,
                description: s.description,
                sections: s
                    .sections
                    .into_iter()
                    .map(|sec| SectionView {
                        description: sec.description,
                        questions: sec.questions.into_iter().map(Into::into).collect(),
                    })
                    .collect(),
                warn_double_submit: s.flags.contains(SurveyFlags::WARN_DOUBLE_SUBMIT),
                color: s.color.map(|c| c.to_string()),
            }
        }
    }

    impl From<Question> for QuestionView {
        fn from(q: Question) -> Self {
            let kind = match q.kind {
                QuestionKind::Text => KindView::Text,
                QuestionKind::RichText => KindView::RichText,
                QuestionKind::Number(r) => KindView::Number {
                    decimals: r.decimals,
                    min: r.min.map(|d| d.to_string()),
                    max: r.max.map(|d| d.to_string()),
                },
                QuestionKind::Choice(r) => KindView::Choice {
                    options: r.options,
                    min: r.min,
                    max: r.max,
                },
                QuestionKind::Bool => KindView::Bool,
                QuestionKind::File => KindView::File {
                    max_size: limits::FILE_SIZE as u64,
                },
            };
            Self {
                id: q.id.0,
                kind,
                required: q.required,
                text: q.text,
                description: q.description,
                show_if: q.show_if.into_iter().map(Into::into).collect(),
            }
        }
    }

    impl From<Condition> for ConditionView {
        fn from(c: Condition) -> Self {
            let text = |d: Option<Decimal>| d.map(|d| d.to_string()).unwrap_or_default();
            Self {
                source: c.source,
                when: match c.when {
                    When::Picked(mask) => WhenView::Picked(mask),
                    When::Switch(on) => WhenView::Switch(on),
                    When::Range { min, max } => WhenView::Range {
                        min: text(min),
                        max: text(max),
                    },
                },
            }
        }
    }
}
