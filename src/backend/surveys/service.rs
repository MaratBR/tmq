//! Survey use cases. Entry point for the api layer.

use super::access_key::AccessKey;
use super::answer::{Answer, ClientInfo, Response, ResponseId};
use super::error::{Invalid, SurveyError};
use super::file::{Download, FileId};
use super::store::SurveyStore;
use super::survey::{NewSurvey, Survey, SurveyFlags, limits};
use crate::backend::accounts::UserId;
use crate::backend::crypto;
use crate::backend::files::FileStore;
use sqlx::SqlitePool;

/// Row for a creator's survey list.
#[derive(Debug, Clone)]
pub struct SurveySummary {
    pub access_key: AccessKey,
    pub name: String,
    pub created_at: i64,
    pub responses: u64,
}

#[derive(Clone)]
pub struct SurveyService {
    store: SurveyStore,
}

impl SurveyService {
    /// `files`: where uploads go. `None` turns file questions off.
    pub fn new(pool: SqlitePool, files: Option<FileStore>) -> Self {
        Self {
            store: SurveyStore::new(pool, files),
        }
    }

    /// Whether surveys may have file questions.
    pub fn uploads_enabled(&self) -> bool {
        self.store.uploads_enabled()
    }

    pub async fn create(&self, owner: UserId, new: NewSurvey) -> Result<Survey, SurveyError> {
        self.create_at(owner, new, None).await
    }

    /// Like `create`, at a fixed link. For seeding dev data.
    pub async fn create_with_key(
        &self,
        owner: UserId,
        new: NewSurvey,
        key: AccessKey,
    ) -> Result<Survey, SurveyError> {
        self.create_at(owner, new, Some(key)).await
    }

    async fn create_at(
        &self,
        owner: UserId,
        new: NewSurvey,
        key: Option<AccessKey>,
    ) -> Result<Survey, SurveyError> {
        let mut new = new.validate()?;
        if new.has_file_questions() && !self.uploads_enabled() {
            return Err(Invalid::UploadsOff.into());
        }
        let password_hash = match new.password.take() {
            Some(pw) => Some(crypto::hash_secret(pw).await?),
            None => None,
        };
        self.store.insert(owner, new, password_hash, key).await
    }

    /// Survey as seen by anyone with the link. Check `has_password`
    /// before showing questions; use `open` to pass the password.
    pub async fn get(&self, key: AccessKey) -> Result<Survey, SurveyError> {
        self.store.by_key(key).await?.ok_or(SurveyError::NotFound)
    }

    /// Survey for a respondent, checking the password if one is set.
    pub async fn open(
        &self,
        key: AccessKey,
        password: Option<String>,
    ) -> Result<Survey, SurveyError> {
        let survey = self.get(key).await?;
        if let Some(hash) = &survey.password_hash {
            let pw = password.unwrap_or_default();
            if pw.chars().count() > limits::PASSWORD
                || !crypto::verify_secret(pw, hash.clone()).await?
            {
                return Err(SurveyError::WrongPassword);
            }
        }
        Ok(survey)
    }

    /// Survey for its creator. Others get `NotFound`.
    pub async fn owned(&self, owner: UserId, key: AccessKey) -> Result<Survey, SurveyError> {
        let survey = self.get(key).await?;
        if survey.owner != owner {
            return Err(SurveyError::NotFound);
        }
        Ok(survey)
    }

    /// Survey for its creator to edit, with the number of responses to its
    /// current revision. Others get `NotFound`.
    pub async fn for_editing(
        &self,
        owner: UserId,
        key: AccessKey,
    ) -> Result<(Survey, u64), SurveyError> {
        let survey = self.owned(owner, key).await?;
        let responses = self.store.response_count(survey.id).await?;
        Ok((survey, responses))
    }

    /// When the survey's content last changed (unix ms), or `None` if there is no such
    /// survey. Cheap: one indexed row. For HTTP cache validators.
    pub async fn updated_at(&self, key: AccessKey) -> Result<Option<i64>, SurveyError> {
        self.store.updated_at(key).await
    }

    pub async fn list_owned(&self, owner: UserId) -> Result<Vec<SurveySummary>, SurveyError> {
        self.store.list_by_owner(owner).await
    }

    /// Replace name, description and color; sections and questions go into a new
    /// revision, so earlier responses keep the questions they answered.
    /// Flags and password stay as they are: `new.flags` and `new.password`
    /// are ignored. Others get `NotFound`.
    pub async fn update(
        &self,
        owner: UserId,
        key: AccessKey,
        new: NewSurvey,
    ) -> Result<(), SurveyError> {
        let survey = self.owned(owner, key).await?;
        let new = new.validate()?;
        if new.has_file_questions() && !self.uploads_enabled() {
            return Err(Invalid::UploadsOff.into());
        }
        self.store.replace(survey.id, new).await
    }

    pub async fn delete(&self, owner: UserId, key: AccessKey) -> Result<(), SurveyError> {
        let survey = self.owned(owner, key).await?;
        self.store.delete(survey.id).await
    }

    /// Store one response to the current revision. Client info is kept only
    /// as survey flags allow. `Changed` if the survey was edited meanwhile.
    pub async fn submit(
        &self,
        key: AccessKey,
        password: Option<String>,
        answers: Vec<Answer>,
        client: ClientInfo,
    ) -> Result<ResponseId, SurveyError> {
        let survey = self.open(key, password).await?;
        let answers = survey.check_answers(answers)?;
        let client = ClientInfo {
            ip: client
                .ip
                .filter(|_| survey.flags.contains(SurveyFlags::SAVE_IP)),
            user_agent: client
                .user_agent
                .filter(|_| survey.flags.contains(SurveyFlags::SAVE_USER_AGENT))
                .map(|ua| ua.chars().take(limits::USER_AGENT).collect()),
        };
        self.store.insert_response(&survey, &client, &answers).await
    }

    /// Responses to every revision, oldest first. Group them by `revision`:
    /// answers to different revisions are not comparable.
    pub async fn responses(
        &self,
        owner: UserId,
        key: AccessKey,
    ) -> Result<Vec<Response>, SurveyError> {
        let survey = self.owned(owner, key).await?;
        self.store.responses(survey.id).await
    }

    /// An uploaded file, for the survey owner only.
    pub async fn file(
        &self,
        owner: UserId,
        key: AccessKey,
        id: FileId,
    ) -> Result<Download, SurveyError> {
        let survey = self.owned(owner, key).await?;
        self.store
            .file(survey.id, id)
            .await?
            .ok_or(SurveyError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::color::Color;
    use crate::backend::files::{TestDir, test_store};
    use crate::backend::surveys::survey::tests::{choice, new_survey, number, question, upload};
    use crate::backend::surveys::{
        AnswerValue, Decimal, FileInfo, NewSection, Question, QuestionKind as K,
    };
    use std::net::IpAddr;

    struct Setup {
        pool: SqlitePool,
        svc: SurveyService,
        owner: UserId,
        other: UserId,
        dir: TestDir,
    }

    async fn setup() -> Setup {
        let pool = crate::backend::db::test_pool().await;
        let mut ids = Vec::new();
        for name in ["owner", "other"] {
            let id: i64 = sqlx::query_scalar(
                "INSERT INTO users (username, password_hash) VALUES (?, 'x') RETURNING id",
            )
            .bind(name)
            .fetch_one(&pool)
            .await
            .unwrap();
            ids.push(UserId(id));
        }
        let (files, dir) = test_store().await;
        Setup {
            svc: SurveyService::new(pool.clone(), Some(files)),
            pool,
            owner: ids[0],
            other: ids[1],
            dir,
        }
    }

    /// Section 1: text (required), single choice.
    /// Section 2: multi choice, rich text, number, switch, file.
    fn sample() -> NewSurvey {
        let mut s = new_survey(vec![
            question(K::Text, true),
            question(choice(&["a", "b", "c"], 1, 1), false),
        ]);
        s.sections.push(NewSection {
            description: "part 2".into(),
            questions: vec![
                question(choice(&["x", "y", "z"], 1, 3), false),
                question(K::RichText, false),
                question(number(2, Some("0"), Some("100")), false),
                question(K::Bool, false),
                question(K::File, false),
            ],
        });
        s
    }

    fn answer(q: &Question, value: AnswerValue) -> Answer {
        Answer {
            question_id: q.id,
            value,
        }
    }

    fn hi(q: &Question) -> Answer {
        answer(q, AnswerValue::Text("hi".into()))
    }

    async fn count(pool: &SqlitePool, table: &str) -> i64 {
        // table names are test constants
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
            .fetch_one(pool)
            .await
            .unwrap()
    }

    fn stored_blobs(dir: &TestDir) -> usize {
        std::fs::read_dir(&dir.0).unwrap().count()
    }

    #[tokio::test]
    async fn create_and_load_round_trip() {
        let Setup { svc, owner, .. } = setup().await;
        let created = svc.create(owner, sample()).await.unwrap();
        let loaded = svc.get(created.access_key).await.unwrap();

        assert_eq!(loaded.name, "Poll");
        assert_eq!(loaded.owner, owner);
        assert!(!loaded.has_password());
        assert_eq!(loaded.sections.len(), 2);
        assert_eq!(loaded.sections[1].description, "part 2");
        let kinds: Vec<_> = loaded.questions().map(|q| q.kind.clone()).collect();
        let created_kinds: Vec<_> = created.questions().map(|q| q.kind.clone()).collect();
        assert_eq!(kinds, created_kinds);
        assert_eq!(kinds[0], K::Text);
        assert_eq!(kinds[1], choice(&["a", "b", "c"], 1, 1));
        assert_eq!(kinds[4], number(2, Some("0"), Some("100")));
        let ids: Vec<_> = loaded.questions().map(|q| q.id).collect();
        let created_ids: Vec<_> = created.questions().map(|q| q.id).collect();
        assert_eq!(ids, created_ids);

        let list = svc.list_owned(owner).await.unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].access_key, created.access_key);
    }

    #[tokio::test]
    async fn conditions_round_trip_and_hide_questions() {
        use crate::backend::surveys::{Condition, When};
        let Setup {
            svc, owner, pool, ..
        } = setup().await;
        let cond = |source, when| Condition { source, when };
        let mut s = sample();
        // q2 (single choice) gates q3 on "a" or "c"; q5 (number) gates q6
        // on 1.5..; q6 (switch) gates q7 (file) on off
        let part2 = &mut s.sections[1].questions;
        part2[0].show_if = vec![cond(1, When::Picked(0b101))];
        part2[2].required = true;
        part2[3].show_if = vec![
            cond(
                4,
                When::Range {
                    min: Decimal::parse("1.5"),
                    max: None,
                },
            ),
            cond(1, When::Picked(0b001)),
        ];
        part2[4].show_if = vec![cond(5, When::Switch(false))];
        let created = svc.create(owner, s).await.unwrap();
        let loaded = svc.get(created.access_key).await.unwrap();
        let shown_if: Vec<_> = loaded.questions().map(|q| q.show_if.clone()).collect();
        let created_shown_if: Vec<_> = created.questions().map(|q| q.show_if.clone()).collect();
        assert_eq!(shown_if, created_shown_if);
        assert_eq!(count(&pool, "conditions").await, 4);
        let When::Range { min: Some(min), .. } = &shown_if[5][0].when else {
            panic!("{shown_if:?}")
        };
        assert_eq!(
            (min.units(), min.scale()),
            (150, 2),
            "at the source's scale"
        );

        // "b" hides q3 and, through it, nothing else; q5 stays required
        let q: Vec<_> = loaded.questions().cloned().collect();
        let submit = |answers| svc.submit(created.access_key, None, answers, ClientInfo::default());
        submit(vec![
            hi(&q[0]),
            answer(&q[1], AnswerValue::Choices(0b010)),
            answer(&q[2], AnswerValue::Choices(0b001)), // hidden: dropped
            answer(&q[4], AnswerValue::Number(Decimal::parse("1").unwrap())),
        ])
        .await
        .unwrap();
        let responses = svc.responses(owner, created.access_key).await.unwrap();
        assert_eq!(
            responses[0].answers,
            [
                hi(&q[0]),
                answer(&q[1], AnswerValue::Choices(0b010)),
                answer(&q[4], AnswerValue::Number(Decimal::parse("1").unwrap())),
            ],
            "q6 hidden (1 < 1.5), so q7 hidden too and no switch is stored"
        );

        // a save that drops the options a condition picks is refused
        let mut edit = sample();
        edit.sections[1].questions[0].show_if = vec![cond(1, When::Picked(0b1000))];
        assert!(matches!(
            svc.update(owner, created.access_key, edit).await,
            Err(SurveyError::Invalid(Invalid::Question {
                n: 3,
                problem: crate::backend::surveys::QuestionProblem::ShowIfValue
            }))
        ));
    }

    #[tokio::test]
    async fn submit_checks_and_stores_answers() {
        let Setup { svc, owner, .. } = setup().await;
        let s = svc.create(owner, sample()).await.unwrap();
        let q: Vec<_> = s.questions().cloned().collect();
        let submit = |answers| svc.submit(s.access_key, None, answers, ClientInfo::default());

        let bad_cases = [
            vec![],                                                     // required missing
            vec![answer(&q[0], AnswerValue::Choices(1))],               // wrong type
            vec![hi(&q[0]), answer(&q[1], AnswerValue::Choices(0b11))], // single, two picked
            vec![
                hi(&q[0]),
                answer(
                    &q[4],
                    AnswerValue::Number(Decimal::parse("100.01").unwrap()),
                ),
            ],
        ];
        for answers in bad_cases {
            assert!(matches!(
                submit(answers).await,
                Err(SurveyError::Invalid(_))
            ));
        }

        let price = Decimal::parse("12.5").unwrap();
        submit(vec![
            answer(&q[0], AnswerValue::Text("  hi ".into())),
            answer(&q[1], AnswerValue::Choices(0)), // optional, empty: dropped
            answer(&q[2], AnswerValue::Choices(0b101)),
            answer(&q[3], AnswerValue::Text("# Title\n\n*md*".into())),
            answer(&q[4], AnswerValue::Number(price)),
            answer(&q[5], AnswerValue::Bool(true)),
        ])
        .await
        .unwrap();
        submit(vec![hi(&q[0])]).await.unwrap();

        let responses = svc.responses(owner, s.access_key).await.unwrap();
        assert_eq!(responses.len(), 2);
        assert_eq!(
            responses[0].answers,
            [
                answer(&q[0], AnswerValue::Text("hi".into())),
                answer(&q[2], AnswerValue::Choices(0b101)),
                answer(&q[3], AnswerValue::Text("# Title\n\n*md*".into())),
                answer(&q[4], AnswerValue::Number(price)),
                answer(&q[5], AnswerValue::Bool(true)),
            ]
        );
        let AnswerValue::Number(stored) = &responses[0].answers[3].value else {
            panic!()
        };
        assert_eq!((stored.units(), stored.scale()), (1250, 2));
        // switch left alone is stored as off
        assert_eq!(
            responses[1].answers,
            [hi(&q[0]), answer(&q[5], AnswerValue::Bool(false))]
        );
    }

    #[tokio::test]
    async fn files_round_trip_and_go_with_survey() {
        let Setup {
            pool,
            svc,
            owner,
            other,
            dir,
        } = setup().await;
        let s = svc.create(owner, sample()).await.unwrap();
        let q: Vec<_> = s.questions().cloned().collect();
        let file_q = &q[6];

        // stored answer never accepted as input
        let fake = AnswerValue::File(FileInfo {
            id: FileId(1),
            name: "x".into(),
            content_type: "text/plain".into(),
            size: 1,
        });
        let res = svc
            .submit(
                s.access_key,
                None,
                vec![hi(&q[0]), answer(file_q, fake)],
                ClientInfo::default(),
            )
            .await;
        assert!(matches!(res, Err(SurveyError::Invalid(_))));
        assert_eq!(stored_blobs(&dir), 0);

        svc.submit(
            s.access_key,
            None,
            vec![hi(&q[0]), answer(file_q, upload("dir/notes.txt", 5))],
            ClientInfo::default(),
        )
        .await
        .unwrap();
        assert_eq!(stored_blobs(&dir), 1);

        let responses = svc.responses(owner, s.access_key).await.unwrap();
        let AnswerValue::File(info) = &responses[0].answers.last().unwrap().value else {
            panic!("no file answer")
        };
        assert_eq!(info.name, "notes.txt");
        assert_eq!(info.content_type, "text/plain");
        assert_eq!(info.size, 5);

        let download = svc.file(owner, s.access_key, info.id).await.unwrap();
        assert_eq!(download.data, b"xxxxx");
        assert_eq!(&download.info, info);
        assert!(matches!(
            svc.file(other, s.access_key, info.id).await,
            Err(SurveyError::NotFound)
        ));
        let elsewhere = svc.create(owner, sample()).await.unwrap();
        assert!(matches!(
            svc.file(owner, elsewhere.access_key, info.id).await,
            Err(SurveyError::NotFound)
        ));

        svc.delete(owner, s.access_key).await.unwrap();
        assert_eq!(count(&pool, "files").await, 0);
        assert_eq!(stored_blobs(&dir), 0);
    }

    #[tokio::test]
    async fn failed_submit_leaves_no_blobs() {
        let Setup {
            svc, owner, dir, ..
        } = setup().await;
        let s = svc.create(owner, sample()).await.unwrap();
        let file_q = s.questions().nth(6).unwrap().clone();
        let checked = s
            .check_answers(vec![
                hi(s.questions().next().unwrap()),
                answer(&file_q, upload("a", 3)),
            ])
            .unwrap();
        // survey gone between check and insert: rows fail after blob write
        svc.delete(owner, s.access_key).await.unwrap();
        let res = svc
            .store
            .insert_response(&s, &ClientInfo::default(), &checked)
            .await;
        assert!(res.is_err());
        assert_eq!(stored_blobs(&dir), 0);
    }

    #[tokio::test]
    async fn uploads_off_without_file_store() {
        let Setup {
            pool, svc, owner, ..
        } = setup().await;
        assert!(svc.uploads_enabled());
        let off = SurveyService::new(pool, None);
        assert!(!off.uploads_enabled());
        assert!(matches!(
            off.create(owner, sample()).await,
            Err(SurveyError::Invalid(_))
        ));
        off.create(owner, new_survey(vec![question(K::Text, true)]))
            .await
            .unwrap();

        // survey made while uploads were on, store since removed
        let s = svc.create(owner, sample()).await.unwrap();
        let q: Vec<_> = s.questions().cloned().collect();
        let res = off
            .submit(
                s.access_key,
                None,
                vec![hi(&q[0]), answer(&q[6], upload("a", 1))],
                ClientInfo::default(),
            )
            .await;
        assert!(matches!(res, Err(SurveyError::Invalid(_))));
        off.submit(s.access_key, None, vec![hi(&q[0])], ClientInfo::default())
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn client_info_follows_flags() {
        let Setup { svc, owner, .. } = setup().await;
        let ip: IpAddr = "::ffff:10.0.0.7".parse().unwrap();
        let client = ClientInfo {
            ip: Some(ip),
            user_agent: Some("x".repeat(1000)),
        };
        let ok = |s: &Survey| vec![hi(s.questions().next().unwrap())];

        let plain = svc.create(owner, sample()).await.unwrap();
        svc.submit(plain.access_key, None, ok(&plain), client.clone())
            .await
            .unwrap();
        let r = &svc.responses(owner, plain.access_key).await.unwrap()[0];
        assert!(r.client.ip.is_none() && r.client.user_agent.is_none());

        let mut new = sample();
        new.flags = SurveyFlags::SAVE_IP | SurveyFlags::SAVE_USER_AGENT;
        let tracked = svc.create(owner, new).await.unwrap();
        svc.submit(tracked.access_key, None, ok(&tracked), client)
            .await
            .unwrap();
        let r = &svc.responses(owner, tracked.access_key).await.unwrap()[0];
        assert_eq!(r.client.ip, Some("10.0.0.7".parse().unwrap()));
        assert_eq!(
            r.client.user_agent.as_ref().unwrap().len(),
            limits::USER_AGENT
        );
    }

    #[tokio::test]
    async fn password_guards_survey() {
        let Setup { svc, owner, .. } = setup().await;
        let mut new = sample();
        new.password = Some("secret".into());
        let s = svc.create(owner, new).await.unwrap();
        assert!(s.has_password());

        assert!(matches!(
            svc.open(s.access_key, None).await,
            Err(SurveyError::WrongPassword)
        ));
        assert!(matches!(
            svc.open(s.access_key, Some("nope".into())).await,
            Err(SurveyError::WrongPassword)
        ));
        assert!(svc.open(s.access_key, Some("secret".into())).await.is_ok());
    }

    #[tokio::test]
    async fn only_owner_reads_and_deletes() {
        let Setup {
            pool,
            svc,
            owner,
            other,
            ..
        } = setup().await;
        let s = svc.create(owner, sample()).await.unwrap();
        let first = s.questions().next().unwrap().clone();
        svc.submit(s.access_key, None, vec![hi(&first)], ClientInfo::default())
            .await
            .unwrap();

        assert!(matches!(
            svc.responses(other, s.access_key).await,
            Err(SurveyError::NotFound)
        ));
        assert!(matches!(
            svc.delete(other, s.access_key).await,
            Err(SurveyError::NotFound)
        ));

        svc.delete(owner, s.access_key).await.unwrap();
        for table in ["surveys", "sections", "questions", "responses", "answers"] {
            assert_eq!(count(&pool, table).await, 0, "{table} not emptied");
        }
    }

    #[tokio::test]
    async fn deleting_user_removes_their_surveys() {
        let Setup {
            pool, svc, owner, ..
        } = setup().await;
        svc.create(owner, sample()).await.unwrap();
        sqlx::query("DELETE FROM users WHERE id = ?")
            .bind(owner.0)
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(count(&pool, "surveys").await, 0);
        assert_eq!(count(&pool, "questions").await, 0);
    }

    #[tokio::test]
    async fn update_replaces_content() {
        let Setup {
            pool, svc, owner, ..
        } = setup().await;
        let mut new = sample();
        new.password = Some("secret".into());
        new.flags = SurveyFlags::WARN_DOUBLE_SUBMIT;
        let s = svc.create(owner, new).await.unwrap();

        let mut edit = new_survey(vec![
            question(choice(&[" yes ", "no"], 1, 1), true),
            question(K::Bool, false),
        ]);
        edit.name = " Renamed ".into();
        edit.description = "new intro".into();
        edit.color = Color::parse("#112233");
        edit.sections.push(NewSection {
            description: "more".into(),
            questions: vec![question(number(0, None, Some("9")), false)],
        });
        let created_at = svc.updated_at(s.access_key).await.unwrap().unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        svc.update(owner, s.access_key, edit).await.unwrap();
        assert!(svc.updated_at(s.access_key).await.unwrap().unwrap() > created_at);
        assert_eq!(
            svc.updated_at(AccessKey::from_db(12345)).await.unwrap(),
            None
        );

        let (loaded, responses) = svc.for_editing(owner, s.access_key).await.unwrap();
        assert_eq!(responses, 0);
        assert_eq!(loaded.id, s.id);
        assert_eq!(loaded.name, "Renamed");
        assert_eq!(loaded.description, "new intro");
        assert_eq!(loaded.color, Color::parse("#112233"));
        // kept as they were
        assert!(loaded.has_password());
        assert_eq!(loaded.flags, SurveyFlags::WARN_DOUBLE_SUBMIT);
        assert_eq!(loaded.sections.len(), 2);
        assert_eq!(loaded.sections[1].description, "more");
        let kinds: Vec<_> = loaded.questions().map(|q| q.kind.clone()).collect();
        assert_eq!(
            kinds,
            [
                choice(&["yes", "no"], 1, 1),
                K::Bool,
                number(0, None, Some("9"))
            ]
        );
        assert!(loaded.questions().next().unwrap().required);
        // old rows gone, not orphaned
        assert_eq!(count(&pool, "sections").await, 2);
        assert_eq!(count(&pool, "questions").await, 3);

        // the new questions take answers
        let q: Vec<_> = loaded.questions().cloned().collect();
        svc.submit(
            s.access_key,
            Some("secret".into()),
            vec![answer(&q[0], AnswerValue::Choices(0b10))],
            ClientInfo::default(),
        )
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn update_checks_owner_and_input() {
        let Setup {
            pool,
            svc,
            owner,
            other,
            ..
        } = setup().await;
        let s = svc.create(owner, sample()).await.unwrap();
        let edit = || new_survey(vec![question(K::Text, false)]);

        assert!(matches!(
            svc.update(other, s.access_key, edit()).await,
            Err(SurveyError::NotFound)
        ));
        assert!(matches!(
            svc.for_editing(other, s.access_key).await,
            Err(SurveyError::NotFound)
        ));
        let mut bad = edit();
        bad.name = "  ".into();
        assert!(matches!(
            svc.update(owner, s.access_key, bad).await,
            Err(SurveyError::Invalid(Invalid::NameLength { .. }))
        ));
        let off = SurveyService::new(pool, None);
        assert!(matches!(
            off.update(owner, s.access_key, sample()).await,
            Err(SurveyError::Invalid(Invalid::UploadsOff))
        ));
        // nothing changed
        let loaded = svc.get(s.access_key).await.unwrap();
        assert_eq!(loaded.name, "Poll");
        assert_eq!(loaded.questions().count(), 7);
    }

    #[tokio::test]
    async fn update_after_answers_starts_new_revision() {
        let Setup {
            pool,
            svc,
            owner,
            dir,
            ..
        } = setup().await;
        let s = svc.create(owner, sample()).await.unwrap();
        assert_eq!(s.revision, 0);
        let q: Vec<_> = s.questions().cloned().collect();
        svc.submit(
            s.access_key,
            None,
            vec![hi(&q[0]), answer(&q[6], upload("a.txt", 3))],
            ClientInfo::default(),
        )
        .await
        .unwrap();
        assert_eq!(svc.for_editing(owner, s.access_key).await.unwrap().1, 1);

        let mut edit = new_survey(vec![question(K::Bool, false)]);
        edit.name = "Changed".into();
        svc.update(owner, s.access_key, edit).await.unwrap();

        let (loaded, current) = svc.for_editing(owner, s.access_key).await.unwrap();
        assert_eq!(current, 0);
        assert_eq!(loaded.revision, 1);
        assert_eq!(loaded.name, "Changed");
        let kinds: Vec<_> = loaded.questions().map(|q| q.kind.clone()).collect();
        assert_eq!(kinds, [K::Bool]);

        // a response to the new revision
        let new_q = loaded.questions().next().unwrap().clone();
        svc.submit(
            s.access_key,
            None,
            vec![answer(&new_q, AnswerValue::Bool(true))],
            ClientInfo::default(),
        )
        .await
        .unwrap();

        // old answers kept and read by their own questions
        let responses = svc.responses(owner, s.access_key).await.unwrap();
        let revisions: Vec<_> = responses.iter().map(|r| r.revision).collect();
        assert_eq!(revisions, [0, 1]);
        assert_eq!(responses[0].answers.len(), 3);
        assert_eq!(responses[0].answers[0], hi(&q[0]));
        assert!(matches!(
            responses[0].answers.last().unwrap().value,
            AnswerValue::File(_)
        ));
        assert_eq!(
            responses[1].answers,
            [answer(&new_q, AnswerValue::Bool(true))]
        );
        assert_eq!(count(&pool, "files").await, 1);
        assert_eq!(stored_blobs(&dir), 1);

        // revision 0 kept (answered), revision 1 kept (answered) + revision 2
        svc.update(owner, s.access_key, sample()).await.unwrap();
        assert_eq!(count(&pool, "sections").await, 2 + 1 + 2);
        // revision 2 had no answers: replaced, not kept
        svc.update(owner, s.access_key, sample()).await.unwrap();
        assert_eq!(count(&pool, "sections").await, 2 + 1 + 2);
        assert_eq!(svc.get(s.access_key).await.unwrap().revision, 3);

        svc.delete(owner, s.access_key).await.unwrap();
        for table in ["sections", "questions", "responses", "answers", "files"] {
            assert_eq!(count(&pool, table).await, 0, "{table} not emptied");
        }
        assert_eq!(stored_blobs(&dir), 0);
    }

    #[tokio::test]
    async fn answers_to_an_edited_revision_are_refused() {
        let Setup {
            svc, owner, dir, ..
        } = setup().await;
        let s = svc.create(owner, sample()).await.unwrap();
        let q: Vec<_> = s.questions().cloned().collect();
        // checked against revision 0, edited before stored
        let checked = s
            .check_answers(vec![hi(&q[0]), answer(&q[6], upload("a", 3))])
            .unwrap();
        svc.update(owner, s.access_key, sample()).await.unwrap();
        let res = svc
            .store
            .insert_response(&s, &ClientInfo::default(), &checked)
            .await;
        assert!(matches!(res, Err(SurveyError::Changed)));
        assert_eq!(stored_blobs(&dir), 0);
        assert!(svc.responses(owner, s.access_key).await.unwrap().is_empty());
    }
}
