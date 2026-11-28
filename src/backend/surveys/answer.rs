use std::net::IpAddr;

use super::file::{FileInfo, Upload};
use super::number::Decimal;
use super::survey::QuestionId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResponseId(pub i64);

/// One answer's value. Which variant fits depends on the question kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswerValue {
    /// Text and rich text (Markdown) questions.
    Text(String),
    /// Stored at the question's decimal places.
    Number(Decimal),
    /// Bit i set = option i picked.
    Choices(u64),
    Bool(bool),
    /// File question, as submitted. Stored files come back as `File`.
    Upload(Upload),
    /// File question, as stored. Never accepted in a submission.
    File(FileInfo),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub question_id: QuestionId,
    pub value: AnswerValue,
}

/// What we know about the respondent. Kept only if survey flags allow.
#[derive(Debug, Clone, Default)]
pub struct ClientInfo {
    pub ip: Option<IpAddr>,
    pub user_agent: Option<String>,
}

/// One submitted copy of a survey.
#[derive(Debug, Clone)]
pub struct Response {
    pub id: ResponseId,
    /// Survey revision answered. Answers belong to its questions.
    pub revision: u32,
    pub created_at: i64,
    pub client: ClientInfo,
    pub answers: Vec<Answer>,
}
