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
    /// This browser already sent answers and the survey warns about sending again.
    pub answered_before: bool,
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
    use crate::backend::surveys::SurveyFlags;

    let state = session::state()?;
    let survey = state.surveys.open(convert::key(&key)?, None).await?;
    let answered_before = survey.flags.contains(SurveyFlags::WARN_DOUBLE_SUBMIT)
        && answered::keys()?.contains(&survey.access_key);
    Ok(SurveyView {
        answered_before,
        ..survey.into()
    })
}

/// Fields: `key`, optional `focus` (`1` keeps focus mode), then one per answer named by
/// `QuestionView::field`.
/// On success redirects to the thank-you page.
#[server(input = MultipartFormData)]
pub async fn submit_survey(data: MultipartData) -> Result<(), ApiError> {
    use crate::backend::surveys::{ClientInfo, SurveyFlags};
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
    if survey.flags.contains(SurveyFlags::WARN_DOUBLE_SUBMIT) {
        // the response is stored; a lost cookie only loses the warning (logged)
        _ = answered::remember(&state, key);
    }
    let query = if focus { "?focus=1" } else { "" };
    leptos_axum::redirect(&format!("/s/{key}/done{query}"));
    Ok(())
}

/// Surveys this browser sent answers to, kept only for surveys that warn on double submit.
/// One HttpOnly cookie, read by the server: base62 keys joined by `.`, newest last.
#[cfg(feature = "ssr")]
mod answered {
    use super::*;
    use crate::api::appearance::COOKIE_MAX_AGE_SECS;
    use crate::backend::AppState;
    use crate::backend::surveys::AccessKey;

    const COOKIE: &str = "tmq_answered";
    /// Oldest keys drop off past this; keeps the cookie under 600 bytes.
    const MAX_KEYS: usize = 50;

    pub fn keys() -> Result<Vec<AccessKey>, ApiError> {
        Ok(session::cookie(COOKIE)?
            .map(|v| parse(&v))
            .unwrap_or_default())
    }

    pub fn remember(state: &AppState, key: AccessKey) -> Result<(), ApiError> {
        let value = add(keys()?, key);
        session::write_cookie(state, COOKIE, value, i64::from(COOKIE_MAX_AGE_SECS))
    }

    fn parse(value: &str) -> Vec<AccessKey> {
        value.split('.').filter_map(AccessKey::parse).collect()
    }

    fn add(mut keys: Vec<AccessKey>, key: AccessKey) -> String {
        keys.retain(|k| *k != key);
        keys.push(key);
        let skip = keys.len().saturating_sub(MAX_KEYS);
        keys[skip..]
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(".")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn key(s: &str) -> AccessKey {
            AccessKey::parse(s).unwrap()
        }

        #[test]
        fn parse_skips_junk() {
            assert_eq!(parse("0.ab..!x.Zz"), vec![key("0"), key("ab"), key("Zz")]);
            assert!(parse("").is_empty());
        }

        #[test]
        fn add_moves_repeat_to_end() {
            assert_eq!(add(parse("a.b.c"), key("a")), "b.c.a");
            assert_eq!(add(Vec::new(), key("a")), "a");
        }

        #[test]
        fn add_drops_oldest_past_cap() {
            let keys: Vec<_> = (1..=MAX_KEYS as i64).map(|n| key(&n.to_string())).collect();
            let value = add(keys, key("z"));
            let kept = parse(&value);
            assert_eq!(kept.len(), MAX_KEYS);
            assert_eq!(kept.first(), Some(&key("2")));
            assert_eq!(kept.last(), Some(&key("z")));
        }
    }
}

#[cfg(feature = "ssr")]
mod convert {
    use super::*;
    use crate::backend::surveys::{
        AccessKey, Answer, AnswerProblem, AnswerValue, Decimal, Invalid, Question, QuestionKind,
        Survey, SurveyError, Upload, limits,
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
                answered_before: false,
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
            }
        }
    }
}
