//! Making surveys: list mine, load one to edit, create, save, delete.
//! Signed-in only; others' surveys read as not found.

use super::ApiError;
#[cfg(feature = "ssr")]
use super::session;
use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use serde::{Deserialize, Serialize};

/// One row of the creator's survey list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurveyItem {
    /// Link key, as in `/s/{key}`.
    pub key: String,
    pub name: String,
    pub responses: u64,
}

/// A survey being edited, before ids exist. Descriptions are raw Markdown.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurveyDraft {
    pub name: String,
    pub description: String,
    /// Own accent `#rrggbb`; `None` = the site's.
    pub color: Option<String>,
    pub sections: Vec<SectionDraft>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SectionDraft {
    pub description: String,
    pub questions: Vec<QuestionDraft>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QuestionDraft {
    pub kind: KindDraft,
    pub required: bool,
    pub text: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum KindDraft {
    Text,
    RichText,
    /// Bounds as decimal text, empty for none.
    Number {
        decimals: u8,
        min: String,
        max: String,
    },
    /// Picking one option = `min == max == 1`.
    Choice {
        options: Vec<String>,
        min: u8,
        max: u8,
    },
    Bool,
    File,
}

/// A survey of mine, loaded for the editor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EditView {
    pub key: String,
    pub draft: SurveyDraft,
    /// Responses to the current revision. Saving then starts a new one.
    pub responses: u64,
}

/// Newest first.
#[server]
pub async fn my_surveys() -> Result<Vec<SurveyItem>, ApiError> {
    let state = session::state()?;
    let (user, _) = session::require_user(&state).await?;
    let list = state.surveys.list_owned(user.id).await?;
    Ok(list
        .into_iter()
        .map(|s| SurveyItem {
            key: s.access_key.to_string(),
            name: s.name,
            responses: s.responses,
        })
        .collect())
}

#[server]
pub async fn survey_for_editing(key: String) -> Result<EditView, ApiError> {
    let state = session::state()?;
    let (user, _) = session::require_user(&state).await?;
    let (survey, responses) = state
        .surveys
        .for_editing(user.id, convert::key(&key)?)
        .await?;
    Ok(EditView {
        key: survey.access_key.to_string(),
        draft: survey.into(),
        responses,
    })
}

/// On success redirects to the new survey's editor.
#[server(input = Json)]
pub async fn create_survey(draft: SurveyDraft, csrf: String) -> Result<(), ApiError> {
    let state = session::state()?;
    let (user, _) = session::require_user(&state).await?;
    session::check_csrf(&state, &csrf).await?;
    let survey = state.surveys.create(user.id, draft.try_into()?).await?;
    leptos_axum::redirect(&format!("/surveys/{}/edit", survey.access_key));
    Ok(())
}

/// Replaces the survey's content as a new revision.
#[server(input = Json)]
pub async fn save_survey(key: String, draft: SurveyDraft, csrf: String) -> Result<(), ApiError> {
    let state = session::state()?;
    let (user, _) = session::require_user(&state).await?;
    session::check_csrf(&state, &csrf).await?;
    let key = convert::key(&key)?;
    state
        .surveys
        .update(user.id, key, draft.try_into()?)
        .await?;
    Ok(())
}

/// Deletes the survey with its responses. On success redirects to the list.
#[server]
pub async fn delete_survey(key: String, csrf: String) -> Result<(), ApiError> {
    let state = session::state()?;
    let (user, _) = session::require_user(&state).await?;
    session::check_csrf(&state, &csrf).await?;
    state.surveys.delete(user.id, convert::key(&key)?).await?;
    leptos_axum::redirect("/surveys");
    Ok(())
}

#[cfg(feature = "ssr")]
mod convert {
    use super::*;
    use crate::backend::color::Color;
    use crate::backend::surveys::{
        AccessKey, ChoiceRules, Decimal, NewQuestion, NewSection, NewSurvey, NumberRules,
        QuestionKind, Survey, SurveyError, SurveyFlags,
    };

    pub fn key(raw: &str) -> Result<AccessKey, ApiError> {
        AccessKey::parse(raw).ok_or_else(|| SurveyError::NotFound.into())
    }

    fn bound(raw: &str) -> Result<Option<Decimal>, ()> {
        match raw.trim() {
            "" => Ok(None),
            s => Decimal::parse(s).map(Some).ok_or(()),
        }
    }

    impl TryFrom<SurveyDraft> for NewSurvey {
        type Error = ApiError;

        /// `NewSurvey::validate` checks the rest.
        fn try_from(d: SurveyDraft) -> Result<Self, ApiError> {
            let mut n = 0;
            let mut sections = Vec::with_capacity(d.sections.len());
            for s in d.sections {
                let mut questions = Vec::with_capacity(s.questions.len());
                for q in s.questions {
                    n += 1;
                    let kind = match q.kind {
                        KindDraft::Text => QuestionKind::Text,
                        KindDraft::RichText => QuestionKind::RichText,
                        KindDraft::Bool => QuestionKind::Bool,
                        KindDraft::File => QuestionKind::File,
                        KindDraft::Choice { options, min, max } => {
                            QuestionKind::Choice(ChoiceRules { options, min, max })
                        }
                        KindDraft::Number { decimals, min, max } => {
                            let (Ok(min), Ok(max)) = (bound(&min), bound(&max)) else {
                                let t = crate::api::language::texts();
                                return Err(ApiError::Rejected((t.err_question)(
                                    n,
                                    t.q_bound_not_number,
                                ))
                                .reply());
                            };
                            QuestionKind::Number(NumberRules { decimals, min, max })
                        }
                    };
                    questions.push(NewQuestion {
                        kind,
                        required: q.required,
                        text: q.text,
                        description: q.description,
                    });
                }
                sections.push(NewSection {
                    description: s.description,
                    questions,
                });
            }
            let color = match d.color {
                None => None,
                Some(c) => Some(Color::parse(&c).ok_or_else(|| {
                    ApiError::Rejected(crate::api::language::texts().err_color.into()).reply()
                })?),
            };
            Ok(NewSurvey {
                name: d.name,
                description: d.description,
                flags: SurveyFlags::empty(),
                color,
                password: None,
                sections,
            })
        }
    }

    impl From<Survey> for SurveyDraft {
        fn from(s: Survey) -> Self {
            Self {
                name: s.name,
                description: s.description,
                color: s.color.map(|c| c.to_string()),
                sections: s
                    .sections
                    .into_iter()
                    .map(|sec| SectionDraft {
                        description: sec.description,
                        questions: sec
                            .questions
                            .into_iter()
                            .map(|q| QuestionDraft {
                                kind: match q.kind {
                                    QuestionKind::Text => KindDraft::Text,
                                    QuestionKind::RichText => KindDraft::RichText,
                                    QuestionKind::Bool => KindDraft::Bool,
                                    QuestionKind::File => KindDraft::File,
                                    QuestionKind::Choice(r) => KindDraft::Choice {
                                        options: r.options,
                                        min: r.min,
                                        max: r.max,
                                    },
                                    QuestionKind::Number(r) => KindDraft::Number {
                                        decimals: r.decimals,
                                        min: r.min.map(|d| d.to_string()).unwrap_or_default(),
                                        max: r.max.map(|d| d.to_string()).unwrap_or_default(),
                                    },
                                },
                                required: q.required,
                                text: q.text,
                                description: q.description,
                            })
                            .collect(),
                    })
                    .collect(),
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn draft(kind: KindDraft) -> SurveyDraft {
            SurveyDraft {
                name: "Poll".into(),
                description: String::new(),
                color: None,
                sections: vec![SectionDraft {
                    description: String::new(),
                    questions: vec![QuestionDraft {
                        kind,
                        required: true,
                        text: "Q?".into(),
                        description: String::new(),
                    }],
                }],
            }
        }

        #[test]
        fn number_bounds_parse() {
            let number = |min: &str, max: &str| KindDraft::Number {
                decimals: 1,
                min: min.into(),
                max: max.into(),
            };
            let new = NewSurvey::try_from(draft(number(" ", "2.5"))).unwrap();
            let QuestionKind::Number(rules) = &new.sections[0].questions[0].kind else {
                panic!()
            };
            assert_eq!(rules.min, None);
            assert_eq!(rules.max, Decimal::parse("2.5"));
            assert!(NewSurvey::try_from(draft(number("x", ""))).is_err());
        }

        #[test]
        fn color_parses() {
            let with = |c: &str| SurveyDraft {
                color: Some(c.into()),
                ..draft(KindDraft::Text)
            };
            assert_eq!(
                NewSurvey::try_from(with("#A0B1C2")).unwrap().color,
                Color::parse("#a0b1c2")
            );
            assert_eq!(
                NewSurvey::try_from(draft(KindDraft::Text)).unwrap().color,
                None
            );
            assert!(NewSurvey::try_from(with("red")).is_err());
        }
    }
}
