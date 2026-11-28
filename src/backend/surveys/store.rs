//! SQLite persistence for the surveys context.

use super::access_key::AccessKey;
use super::answer::{Answer, AnswerValue, ClientInfo, Response, ResponseId};
use super::error::{Invalid, SurveyError};
use super::file::{Download, FileId, FileInfo};
use super::number::Decimal;
use super::service::SurveySummary;
use super::survey::{
    ChoiceRules, Condition, NewSection, NewSurvey, NumberRules, Question, QuestionId, QuestionKind,
    Section, SectionId, Survey, SurveyFlags, SurveyId, When, limits,
};
use crate::backend::accounts::UserId;
use crate::backend::color::Color;
use crate::backend::files::{FileKey, FileStore};
use sqlx::{Row, SqlitePool};
use std::collections::HashMap;
use std::net::IpAddr;

/// Database rows plus, when uploads are on, the blob store for file
/// answers. Keeps the two in step: rows only point at written blobs,
/// and deleting rows deletes their blobs.
#[derive(Clone)]
pub(super) struct SurveyStore {
    pool: SqlitePool,
    files: Option<FileStore>,
}

type SurveyRow = (
    i64,
    i64,
    i64,
    String,
    String,
    i64,
    Option<i64>,
    i64,
    Option<String>,
    i64,
);
type QuestionRow = (
    i64,
    i64,
    i64,
    bool,
    String,
    String,
    String,
    Option<i64>,
    Option<i64>,
    i64,
);
type ResponseRow = (i64, i64, i64, Option<Vec<u8>>, Option<String>);
type FileRow = (i64, String, String, i64);

impl SurveyStore {
    pub fn new(pool: SqlitePool, files: Option<FileStore>) -> Self {
        Self { pool, files }
    }

    pub fn uploads_enabled(&self) -> bool {
        self.files.is_some()
    }

    fn file_store(&self) -> Result<&FileStore, SurveyError> {
        self.files
            .as_ref()
            .ok_or(SurveyError::Invalid(Invalid::UploadsOff))
    }

    /// Insert survey with all sections and questions in one transaction.
    /// `key`: fixed link, else a random one.
    pub async fn insert(
        &self,
        owner: UserId,
        new: NewSurvey,
        password_hash: Option<String>,
        fixed_key: Option<AccessKey>,
    ) -> Result<Survey, SurveyError> {
        let mut tx = self.pool.begin().await?;

        // access_key collision is ~impossible; retry a few times anyway
        let mut attempt = 0;
        let (id, access_key, created_at) = loop {
            let key = match fixed_key {
                Some(key) => key,
                None => AccessKey::generate()?,
            };
            let res: Result<(i64, i64), _> = sqlx::query_as(
                "INSERT INTO surveys (access_key, created_by, name, description, flags, color,
                                      password_hash)
                 VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id, created_at",
            )
            .bind(key.to_db())
            .bind(owner.0)
            .bind(&new.name)
            .bind(&new.description)
            .bind(i64::from(new.flags.bits()))
            .bind(new.color.map(Color::to_db))
            .bind(&password_hash)
            .fetch_one(&mut *tx)
            .await;
            match res {
                Ok((id, created_at)) => break (SurveyId(id), key, created_at),
                Err(sqlx::Error::Database(e))
                    if e.is_unique_violation() && fixed_key.is_none() && attempt < 3 =>
                {
                    attempt += 1
                }
                Err(e) => return Err(e.into()),
            }
        };

        let sections = insert_sections(&mut tx, id, 0, new.sections).await?;

        tx.commit().await?;
        Ok(Survey {
            id,
            access_key,
            owner,
            name: new.name,
            description: new.description,
            flags: new.flags,
            color: new.color,
            revision: 0,
            created_at,
            sections,
            password_hash,
        })
    }

    /// Survey with its current revision's sections, or `None`.
    pub async fn by_key(&self, key: AccessKey) -> Result<Option<Survey>, SurveyError> {
        let row: Option<SurveyRow> = sqlx::query_as(
            "SELECT id, access_key, created_by, name, description, flags, color, created_at,
                    password_hash, revision
             FROM surveys WHERE access_key = ?",
        )
        .bind(key.to_db())
        .fetch_optional(&self.pool)
        .await?;
        let Some((
            id,
            key,
            owner,
            name,
            description,
            flags,
            color,
            created_at,
            password_hash,
            revision,
        )) = row
        else {
            return Ok(None);
        };
        let revision = revision as u32;

        let section_rows: Vec<(i64, String)> = sqlx::query_as(
            "SELECT id, description FROM sections
             WHERE survey_id = ? AND revision = ? ORDER BY position",
        )
        .bind(id)
        .bind(revision)
        .fetch_all(&self.pool)
        .await?;
        let mut sections: Vec<Section> = section_rows
            .into_iter()
            .map(|(id, description)| Section {
                id: SectionId(id),
                description,
                questions: Vec::new(),
            })
            .collect();

        let question_rows: Vec<QuestionRow> = sqlx::query_as(
            "SELECT q.section_id, q.id, q.kind, q.required, q.text, q.description,
                    q.options, q.min, q.max, q.decimals
             FROM questions q JOIN sections s ON s.id = q.section_id
             WHERE s.survey_id = ? AND s.revision = ? ORDER BY s.position, q.position",
        )
        .bind(id)
        .bind(revision)
        .fetch_all(&self.pool)
        .await?;
        // rows come in section order, so walk sections in step
        let mut idx = 0;
        for row in question_rows {
            let section_id = row.0;
            let question = question_from_row(row)?;
            while sections[idx].id.0 != section_id {
                idx += 1;
            }
            sections[idx].questions.push(question);
        }
        load_conditions(&self.pool, id, revision, &mut sections).await?;

        Ok(Some(Survey {
            id: SurveyId(id),
            access_key: AccessKey::from_db(key),
            owner: UserId(owner),
            name,
            description,
            flags: SurveyFlags::from_db(flags),
            color: color.and_then(Color::from_db),
            revision,
            created_at,
            sections,
            password_hash,
        }))
    }

    /// Newest first.
    pub async fn list_by_owner(&self, owner: UserId) -> Result<Vec<SurveySummary>, SurveyError> {
        let rows: Vec<(i64, String, i64, i64)> = sqlx::query_as(
            "SELECT s.access_key, s.name, s.created_at,
                    (SELECT count(*) FROM responses r WHERE r.survey_id = s.id)
             FROM surveys s WHERE s.created_by = ? ORDER BY s.id DESC",
        )
        .bind(owner.0)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(key, name, created_at, responses)| SurveySummary {
                access_key: AccessKey::from_db(key),
                name,
                created_at,
                responses: responses as u64,
            })
            .collect())
    }

    /// Cascades to sections, questions, responses, answers, files.
    pub async fn delete(&self, id: SurveyId) -> Result<(), SurveyError> {
        // Delete file rows first: as the first write it locks the db, so
        // no response can add a file between collecting keys and the
        // cascade.
        let mut tx = self.pool.begin().await?;
        let keys: Vec<String> = sqlx::query_scalar(
            "DELETE FROM files
             WHERE response_id IN (SELECT id FROM responses WHERE survey_id = ?)
             RETURNING storage_key",
        )
        .bind(id.0)
        .fetch_all(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM surveys WHERE id = ?")
            .bind(id.0)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;

        if let Some(files) = &self.files {
            let keys: Vec<FileKey> = keys.iter().filter_map(|k| FileKey::parse(k)).collect();
            files.delete_all(&keys).await;
        }
        Ok(())
    }

    /// Replace name and description, and put the sections and questions in
    /// a new revision. The old revision's sections stay if it has responses
    /// (their answers point at its questions), else they go. Files belong
    /// to responses, which stay, so no blobs to keep in step.
    pub async fn replace(&self, id: SurveyId, new: NewSurvey) -> Result<(), SurveyError> {
        // Update first: as the first write it locks the db, so no response
        // to the old revision can arrive between the check and the delete.
        let mut tx = self.pool.begin().await?;
        let revision: i64 = sqlx::query_scalar(
            "UPDATE surveys SET name = ?, description = ?, color = ?, revision = revision + 1,
                    updated_at = CAST(unixepoch('subsec') * 1000 AS INTEGER)
             WHERE id = ? RETURNING revision",
        )
        .bind(&new.name)
        .bind(&new.description)
        .bind(new.color.map(Color::to_db))
        .bind(id.0)
        .fetch_one(&mut *tx)
        .await?;
        // cascades to questions
        sqlx::query(
            "DELETE FROM sections WHERE survey_id = ?1 AND revision = ?2
               AND NOT EXISTS (SELECT 1 FROM responses WHERE survey_id = ?1 AND revision = ?2)",
        )
        .bind(id.0)
        .bind(revision - 1)
        .execute(&mut *tx)
        .await?;
        insert_sections(&mut tx, id, revision as u32, new.sections).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Unix ms of the last content change, or `None` if no such survey.
    pub async fn updated_at(&self, key: AccessKey) -> Result<Option<i64>, SurveyError> {
        Ok(
            sqlx::query_scalar("SELECT updated_at FROM surveys WHERE access_key = ?")
                .bind(key.to_db())
                .fetch_optional(&self.pool)
                .await?,
        )
    }

    /// Responses to the survey's current revision.
    pub async fn response_count(&self, id: SurveyId) -> Result<u64, SurveyError> {
        let n: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM responses r JOIN surveys s ON s.id = r.survey_id
             WHERE r.survey_id = ? AND r.revision = s.revision",
        )
        .bind(id.0)
        .fetch_one(&self.pool)
        .await?;
        Ok(n as u64)
    }

    /// Answers must be checked by `Survey::check_answers`: numbers at
    /// their question's scale, uploads not yet stored.
    pub async fn insert_response(
        &self,
        survey: &Survey,
        client: &ClientInfo,
        answers: &[Answer],
    ) -> Result<ResponseId, SurveyError> {
        // Write blobs before the transaction, so it never waits on file
        // io, and rows never point at missing bytes. Undo on failure.
        let mut keys = Vec::new();
        let result = async {
            for a in answers {
                if let AnswerValue::Upload(file) = &a.value {
                    keys.push(self.file_store()?.put(&file.data).await?);
                }
            }
            self.insert_response_rows(survey, client, answers, &keys)
                .await
        }
        .await;
        if result.is_err()
            && let Some(files) = &self.files
        {
            files.delete_all(&keys).await;
        }
        result
    }

    /// `keys`: stored blob per upload, in answer order. `Changed` if the
    /// survey is no longer at the revision the answers were checked against.
    async fn insert_response_rows(
        &self,
        survey: &Survey,
        client: &ClientInfo,
        answers: &[Answer],
        keys: &[FileKey],
    ) -> Result<ResponseId, SurveyError> {
        let mut tx = self.pool.begin().await?;
        // First write, so it locks the db: the revision can't change
        // between this check and the commit.
        let id: Option<i64> = sqlx::query_scalar(
            "INSERT INTO responses (survey_id, revision, ip, user_agent)
             SELECT id, revision, ?, ? FROM surveys WHERE id = ? AND revision = ?
             RETURNING id",
        )
        .bind(client.ip.map(ip_to_bytes))
        .bind(&client.user_agent)
        .bind(survey.id.0)
        .bind(survey.revision)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(id) = id else {
            return Err(SurveyError::Changed);
        };

        let mut keys = keys.iter();
        for a in answers {
            let q = sqlx::query(
                "INSERT INTO answers (response_id, question_id, value) VALUES (?, ?, ?)",
            )
            .bind(id)
            .bind(a.question_id.0);
            let q = match &a.value {
                AnswerValue::Text(t) => q.bind(t.as_str()),
                AnswerValue::Number(d) => q.bind(d.units()),
                AnswerValue::Choices(mask) => q.bind(*mask as i64),
                AnswerValue::Bool(on) => q.bind(*on),
                AnswerValue::Upload(file) => {
                    let key = keys.next().expect("one key per upload");
                    let file_id: i64 = sqlx::query_scalar(
                        "INSERT INTO files (response_id, name, content_type, size, storage_key)
                         VALUES (?, ?, ?, ?, ?) RETURNING id",
                    )
                    .bind(id)
                    .bind(&file.name)
                    .bind(&file.content_type)
                    .bind(file.data.len() as i64)
                    .bind(key.as_str())
                    .fetch_one(&mut *tx)
                    .await?;
                    q.bind(file_id)
                }
                AnswerValue::File(_) => {
                    return Err(SurveyError::Internal("stored file in a submission".into()));
                }
            };
            q.execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(ResponseId(id))
    }

    /// All revisions, oldest first. Each answer is read by its own
    /// revision's question.
    pub async fn responses(&self, survey: SurveyId) -> Result<Vec<Response>, SurveyError> {
        let rows: Vec<ResponseRow> = sqlx::query_as(
            "SELECT id, revision, created_at, ip, user_agent
             FROM responses WHERE survey_id = ? ORDER BY id",
        )
        .bind(survey.0)
        .fetch_all(&self.pool)
        .await?;
        let mut responses: Vec<Response> = rows
            .into_iter()
            .map(|(id, revision, created_at, ip, user_agent)| Response {
                id: ResponseId(id),
                revision: revision as u32,
                created_at,
                client: ClientInfo {
                    ip: ip.as_deref().and_then(ip_from_bytes),
                    user_agent,
                },
                answers: Vec::new(),
            })
            .collect();

        let file_rows: Vec<FileRow> = sqlx::query_as(
            "SELECT f.id, f.name, f.content_type, f.size
             FROM files f JOIN responses r ON r.id = f.response_id
             WHERE r.survey_id = ?",
        )
        .bind(survey.0)
        .fetch_all(&self.pool)
        .await?;
        let mut files: HashMap<i64, FileInfo> = file_rows
            .into_iter()
            .map(|(id, name, content_type, size)| {
                let info = FileInfo {
                    id: FileId(id),
                    name,
                    content_type,
                    size: size as u64,
                };
                (id, info)
            })
            .collect();

        // questions of every revision still kept
        let question_rows: Vec<QuestionRow> = sqlx::query_as(
            "SELECT q.section_id, q.id, q.kind, q.required, q.text, q.description,
                    q.options, q.min, q.max, q.decimals
             FROM questions q JOIN sections s ON s.id = q.section_id
             WHERE s.survey_id = ?",
        )
        .bind(survey.0)
        .fetch_all(&self.pool)
        .await?;
        let mut kinds = HashMap::with_capacity(question_rows.len());
        for row in question_rows {
            let q = question_from_row(row)?;
            kinds.insert(q.id, q.kind);
        }
        let answer_rows = sqlx::query(
            "SELECT a.response_id, a.question_id, a.value
             FROM answers a JOIN responses r ON r.id = a.response_id
             WHERE r.survey_id = ? ORDER BY a.response_id",
        )
        .bind(survey.0)
        .fetch_all(&self.pool)
        .await?;
        // both lists sorted by response id: walk in step
        let mut idx = 0;
        for row in answer_rows {
            let response_id: i64 = row.try_get(0)?;
            while responses[idx].id.0 != response_id {
                idx += 1;
            }
            let question_id = QuestionId(row.try_get(1)?);
            let kind = kinds.get(&question_id).ok_or_else(|| {
                SurveyError::Internal(format!("answer to missing question {}", question_id.0))
            })?;
            let value = match kind {
                QuestionKind::Text | QuestionKind::RichText => AnswerValue::Text(row.try_get(2)?),
                QuestionKind::Number(rules) => {
                    AnswerValue::Number(Decimal::new(row.try_get(2)?, rules.decimals))
                }
                QuestionKind::Choice(_) => AnswerValue::Choices(row.try_get::<i64, _>(2)? as u64),
                QuestionKind::Bool => AnswerValue::Bool(row.try_get(2)?),
                QuestionKind::File => {
                    let file_id: i64 = row.try_get(2)?;
                    let info = files.remove(&file_id).ok_or_else(|| {
                        SurveyError::Internal(format!("answer points at missing file {file_id}"))
                    })?;
                    AnswerValue::File(info)
                }
            };
            responses[idx].answers.push(Answer { question_id, value });
        }
        Ok(responses)
    }

    /// File of a response to `survey`, with its bytes.
    pub async fn file(
        &self,
        survey: SurveyId,
        id: FileId,
    ) -> Result<Option<Download>, SurveyError> {
        let row: Option<(String, String, i64, String)> = sqlx::query_as(
            "SELECT f.name, f.content_type, f.size, f.storage_key
             FROM files f JOIN responses r ON r.id = f.response_id
             WHERE f.id = ? AND r.survey_id = ?",
        )
        .bind(id.0)
        .bind(survey.0)
        .fetch_optional(&self.pool)
        .await?;
        let Some((name, content_type, size, key)) = row else {
            return Ok(None);
        };
        let key = FileKey::parse(&key)
            .ok_or_else(|| SurveyError::Internal(format!("file {}: bad storage key", id.0)))?;
        let data = self.file_store()?.get(&key).await?;
        Ok(Some(Download {
            info: FileInfo {
                id,
                name,
                content_type,
                size: size as u64,
            },
            data,
        }))
    }
}

/// Insert sections and their questions, in order, under `survey` at `revision`.
async fn insert_sections(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    survey: SurveyId,
    revision: u32,
    sections: Vec<NewSection>,
) -> Result<Vec<Section>, SurveyError> {
    let mut out = Vec::with_capacity(sections.len());
    for (pos, s) in sections.into_iter().enumerate() {
        let section_id: i64 = sqlx::query_scalar(
            "INSERT INTO sections (survey_id, revision, position, description)
             VALUES (?, ?, ?, ?) RETURNING id",
        )
        .bind(survey.0)
        .bind(revision)
        .bind(pos as i64)
        .bind(&s.description)
        .fetch_one(&mut **tx)
        .await?;

        let mut questions = Vec::with_capacity(s.questions.len());
        for (pos, q) in s.questions.into_iter().enumerate() {
            let c = KindColumns::from(&q.kind);
            let question_id: i64 = sqlx::query_scalar(
                "INSERT INTO questions
                   (section_id, position, kind, required, text, description, options, min, max, decimals)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
            )
            .bind(section_id)
            .bind(pos as i64)
            .bind(c.code)
            .bind(q.required)
            .bind(&q.text)
            .bind(&q.description)
            .bind(c.options)
            .bind(c.min)
            .bind(c.max)
            .bind(c.decimals)
            .fetch_one(&mut **tx)
            .await?;
            for (pos, cond) in q.show_if.iter().enumerate() {
                let (value, max) = condition_columns(&cond.when);
                sqlx::query(
                    "INSERT INTO conditions (question_id, position, source, value, max)
                     VALUES (?, ?, ?, ?, ?)",
                )
                .bind(question_id)
                .bind(pos as i64)
                .bind(cond.source as i64)
                .bind(value)
                .bind(max)
                .execute(&mut **tx)
                .await?;
            }
            questions.push(Question {
                id: QuestionId(question_id),
                kind: q.kind,
                required: q.required,
                text: q.text,
                description: q.description,
                show_if: q.show_if,
            });
        }
        out.push(Section {
            id: SectionId(section_id),
            description: s.description,
            questions,
        });
    }
    Ok(out)
}

/// Puts each question's conditions in `sections` (one survey revision,
/// all its questions loaded).
async fn load_conditions(
    pool: &SqlitePool,
    survey: i64,
    revision: u32,
    sections: &mut [Section],
) -> Result<(), SurveyError> {
    let rows: Vec<(i64, i64, Option<i64>, Option<i64>)> = sqlx::query_as(
        "SELECT c.question_id, c.source, c.value, c.max
         FROM conditions c
         JOIN questions q ON q.id = c.question_id
         JOIN sections s ON s.id = q.section_id
         WHERE s.survey_id = ? AND s.revision = ? ORDER BY c.question_id, c.position",
    )
    .bind(survey)
    .bind(revision)
    .fetch_all(pool)
    .await?;
    if rows.is_empty() {
        return Ok(());
    }
    let kinds: Vec<&QuestionKind> = sections
        .iter()
        .flat_map(|s| &s.questions)
        .map(|q| &q.kind)
        .collect();
    let mut by_question: HashMap<i64, Vec<Condition>> = HashMap::new();
    for (question, source, value, max) in rows {
        let cond = condition_from_columns(&kinds, source, value, max)
            .ok_or_else(|| SurveyError::Internal(format!("question {question}: bad condition")))?;
        by_question.entry(question).or_default().push(cond);
    }
    for q in sections.iter_mut().flat_map(|s| &mut s.questions) {
        if let Some(show_if) = by_question.remove(&q.id.0) {
            q.show_if = show_if;
        }
    }
    Ok(())
}

/// `value` and `max` columns. Number bounds must already be at the
/// source's scale (validated).
fn condition_columns(when: &When) -> (Option<i64>, Option<i64>) {
    match when {
        // fits: masks cover at most `limits::OPTIONS` (63) bits
        When::Picked(mask) => (Some(*mask as i64), None),
        When::Switch(on) => (Some(i64::from(*on)), None),
        When::Range { min, max } => (min.map(Decimal::units), max.map(Decimal::units)),
    }
}

/// `kinds`: the revision's question kinds in display order.
fn condition_from_columns(
    kinds: &[&QuestionKind],
    source: i64,
    value: Option<i64>,
    max: Option<i64>,
) -> Option<Condition> {
    let source = usize::try_from(source).ok()?;
    let when = match kinds.get(source)? {
        QuestionKind::Choice(_) => When::Picked(u64::try_from(value?).ok()?),
        QuestionKind::Bool => When::Switch(match value? {
            0 => false,
            1 => true,
            _ => return None,
        }),
        QuestionKind::Number(r) => When::Range {
            min: value.map(|u| Decimal::new(u, r.decimals)),
            max: max.map(|u| Decimal::new(u, r.decimals)),
        },
        _ => return None,
    };
    Some(Condition { source, when })
}

/// Question from a `QuestionRow` (its leading `section_id` is ignored).
/// Conditions come separately (`load_conditions`).
fn question_from_row(row: QuestionRow) -> Result<Question, SurveyError> {
    let (_, id, code, required, text, description, options, min, max, decimals) = row;
    let columns = KindColumns {
        code,
        options,
        min,
        max,
        decimals,
    };
    let kind = columns
        .into_kind()
        .ok_or_else(|| SurveyError::Internal(format!("question {id}: bad kind columns")))?;
    Ok(Question {
        id: QuestionId(id),
        kind,
        required,
        text,
        description,
        show_if: Vec::new(),
    })
}

/// Stored kind codes. Never renumber.
mod code {
    pub const TEXT: i64 = 0;
    pub const RICH_TEXT: i64 = 1;
    pub const NUMBER: i64 = 2;
    pub const CHOICE: i64 = 3;
    pub const BOOL: i64 = 4;
    pub const FILE: i64 = 5;
}

/// A question kind as its table columns. See the migration for meaning.
struct KindColumns {
    code: i64,
    options: String,
    min: Option<i64>,
    max: Option<i64>,
    decimals: i64,
}

impl From<&QuestionKind> for KindColumns {
    /// Number limits must already be at scale `decimals` (validated).
    fn from(kind: &QuestionKind) -> Self {
        let plain = |code| Self {
            code,
            options: String::new(),
            min: None,
            max: None,
            decimals: 0,
        };
        match kind {
            QuestionKind::Text => plain(code::TEXT),
            QuestionKind::RichText => plain(code::RICH_TEXT),
            QuestionKind::Bool => plain(code::BOOL),
            QuestionKind::File => plain(code::FILE),
            QuestionKind::Number(r) => Self {
                min: r.min.map(Decimal::units),
                max: r.max.map(Decimal::units),
                decimals: i64::from(r.decimals),
                ..plain(code::NUMBER)
            },
            QuestionKind::Choice(r) => Self {
                options: r.options.join("\n"),
                min: Some(i64::from(r.min)),
                max: Some(i64::from(r.max)),
                ..plain(code::CHOICE)
            },
        }
    }
}

impl KindColumns {
    fn into_kind(self) -> Option<QuestionKind> {
        Some(match self.code {
            code::TEXT => QuestionKind::Text,
            code::RICH_TEXT => QuestionKind::RichText,
            code::BOOL => QuestionKind::Bool,
            code::FILE => QuestionKind::File,
            code::NUMBER => {
                let decimals = u8::try_from(self.decimals)
                    .ok()
                    .filter(|&d| d <= limits::DECIMALS)?;
                QuestionKind::Number(NumberRules {
                    decimals,
                    min: self.min.map(|u| Decimal::new(u, decimals)),
                    max: self.max.map(|u| Decimal::new(u, decimals)),
                })
            }
            code::CHOICE => QuestionKind::Choice(ChoiceRules {
                options: self.options.split('\n').map(str::to_owned).collect(),
                min: u8::try_from(self.min?).ok()?,
                max: u8::try_from(self.max?).ok()?,
            }),
            _ => return None,
        })
    }
}

/// 4 bytes for v4 (incl. v4-mapped v6), 16 for v6.
fn ip_to_bytes(ip: IpAddr) -> Vec<u8> {
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.octets().to_vec(),
        IpAddr::V6(v6) => v6.octets().to_vec(),
    }
}

fn ip_from_bytes(b: &[u8]) -> Option<IpAddr> {
    match b.len() {
        4 => <[u8; 4]>::try_from(b).ok().map(IpAddr::from),
        16 => <[u8; 16]>::try_from(b).ok().map(IpAddr::from),
        _ => None,
    }
}
