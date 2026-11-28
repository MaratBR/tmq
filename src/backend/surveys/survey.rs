use super::access_key::AccessKey;
use super::answer::{Answer, AnswerValue};
use super::error::{AnswerProblem, Invalid, QuestionProblem, SurveyError};
use super::number::Decimal;
use crate::backend::accounts::UserId;
use crate::backend::color::Color;
use std::collections::HashMap;
use std::ops::BitOr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurveyId(pub i64);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectionId(pub i64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct QuestionId(pub i64);

/// Size caps. Keep rows small and requests cheap.
pub mod limits {
    pub const NAME: usize = 200;
    pub const DESCRIPTION: usize = 10_000;
    pub const SECTIONS: usize = 50;
    pub const QUESTIONS: usize = 200;
    pub const QUESTION_TEXT: usize = 500;
    /// Bitmask answers must fit a positive i64.
    pub const OPTIONS: usize = 63;
    pub const OPTION_TEXT: usize = 200;
    /// Conditions on one question.
    pub const CONDITIONS: usize = 10;
    /// Most decimal places a number question may allow.
    pub const DECIMALS: u8 = 6;
    pub const TEXT_ANSWER: usize = 10_000;
    pub const FILE_NAME: usize = 255;
    pub const CONTENT_TYPE: usize = 100;
    /// Bytes per uploaded file.
    pub const FILE_SIZE: usize = 10 << 20;
    /// Bytes of all files in one response.
    pub const UPLOAD_SIZE: usize = 25 << 20;
    pub const PASSWORD: usize = 128;
    pub const USER_AGENT: usize = 256;
}

/// Survey switches, stored as a u32 bit set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SurveyFlags(u32);

impl SurveyFlags {
    pub const SAVE_IP: Self = Self(1 << 0);
    pub const SAVE_USER_AGENT: Self = Self(1 << 1);
    /// Warn a browser that already sent answers before it sends more.
    pub const WARN_DOUBLE_SUBMIT: Self = Self(1 << 2);
    const KNOWN: u32 = Self::SAVE_IP.0 | Self::SAVE_USER_AGENT.0 | Self::WARN_DOUBLE_SUBMIT.0;

    pub const fn empty() -> Self {
        Self(0)
    }

    /// `None` if any unknown bit is set.
    pub fn from_bits(bits: u32) -> Option<Self> {
        (bits & !Self::KNOWN == 0).then_some(Self(bits))
    }

    /// Keep bits as stored, even ones this build does not know.
    pub(super) fn from_db(bits: i64) -> Self {
        Self(bits as u32)
    }

    pub fn bits(self) -> u32 {
        self.0
    }

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl BitOr for SurveyFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// What a question asks for, with its settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuestionKind {
    /// Free-form plain text.
    Text,
    /// Free-form Markdown.
    RichText,
    Number(NumberRules),
    Choice(ChoiceRules),
    /// On/off switch. Always answered; off unless switched on.
    /// Required means it must be switched on (e.g. "I agree").
    Bool,
    /// One uploaded file. Needs a file store on the server.
    File,
}

/// Number question settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberRules {
    /// Fraction digits allowed in answers; 0 = whole numbers.
    pub decimals: u8,
    pub min: Option<Decimal>,
    pub max: Option<Decimal>,
}

/// Choice question settings. Picking one option = `min == max == 1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceRules {
    pub options: Vec<String>,
    /// Fewest picks in an answer, at least 1. An optional question may
    /// still be left with no picks.
    pub min: u8,
    pub max: u8,
}

impl NumberRules {
    /// Check settings; put `min` and `max` at scale `decimals`.
    fn validate(&mut self) -> Result<(), QuestionProblem> {
        let d = self.decimals;
        if d > limits::DECIMALS {
            return Err(QuestionProblem::TooManyDecimals {
                max: limits::DECIMALS,
            });
        }
        for bound in [&mut self.min, &mut self.max].into_iter().flatten() {
            *bound = bound.rescale(d).ok_or(QuestionProblem::BoundScale {
                bound: *bound,
                decimals: d,
            })?;
        }
        if let (Some(min), Some(max)) = (self.min, self.max)
            && min > max
        {
            return Err(QuestionProblem::MinAboveMax);
        }
        Ok(())
    }

    /// Answer at scale `decimals`, inside the range.
    fn check(&self, value: Decimal) -> Result<Decimal, AnswerProblem> {
        let Some(value) = value.rescale(self.decimals) else {
            return Err(if value.scale() > self.decimals {
                match self.decimals {
                    0 => AnswerProblem::WholeNumber,
                    max => AnswerProblem::TooManyDecimals { max },
                }
            } else {
                AnswerProblem::NumberTooLarge
            });
        };
        let below = self.min.is_some_and(|min| value < min);
        let above = self.max.is_some_and(|max| value > max);
        if below || above {
            return Err(AnswerProblem::OutOfRange {
                min: self.min,
                max: self.max,
            });
        }
        Ok(value)
    }
}

impl ChoiceRules {
    /// Check settings; trim options.
    fn validate(&mut self) -> Result<(), QuestionProblem> {
        use limits::{OPTION_TEXT, OPTIONS};
        for opt in &mut self.options {
            *opt = opt.trim().to_owned();
        }
        let n = self.options.len();
        if !(2..=OPTIONS).contains(&n) {
            return Err(QuestionProblem::OptionCount {
                min: 2,
                max: OPTIONS,
            });
        }
        // options are stored one per line
        if self
            .options
            .iter()
            .any(|o| o.is_empty() || o.contains(['\n', '\r']) || too_long(o, OPTION_TEXT))
        {
            return Err(QuestionProblem::OptionText { max: OPTION_TEXT });
        }
        if self.min < 1 || self.min > self.max || usize::from(self.max) > n {
            return Err(QuestionProblem::Picks { options: n });
        }
        Ok(())
    }

    /// `None` for no picks.
    fn check(&self, mask: u64) -> Result<Option<u64>, AnswerProblem> {
        if mask >> self.options.len() != 0 {
            return Err(AnswerProblem::UnknownOption);
        }
        let picked = mask.count_ones();
        if picked != 0 && (picked < u32::from(self.min) || picked > u32::from(self.max)) {
            return Err(AnswerProblem::Picks {
                min: self.min,
                max: self.max,
            });
        }
        Ok((picked != 0).then_some(mask))
    }
}

/// Part of a question's `show_if`: an earlier question's answer must match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condition {
    /// Survey-wide index (from 0, display order) of an earlier choice,
    /// switch or number question. An index, not an id: drafts have no
    /// ids, and every edit puts questions in a new revision.
    pub source: usize,
    pub when: When,
}

/// What a condition's source answer must be. Fits the source's kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum When {
    /// Choice: any of these picked (bit i = option i).
    Picked(u64),
    /// Switch: in this state.
    Switch(bool),
    /// Number: answered and inside the bounds (inclusive, either open),
    /// at the source's scale.
    Range {
        min: Option<Decimal>,
        max: Option<Decimal>,
    },
}

impl When {
    /// Check against the source's kind; put number bounds at its scale.
    fn validate(&mut self, source: &QuestionKind) -> Result<(), QuestionProblem> {
        use QuestionProblem::ShowIfValue;
        match (self, source) {
            (When::Picked(mask), QuestionKind::Choice(rules)) => {
                if *mask == 0 || *mask >> rules.options.len() != 0 {
                    return Err(ShowIfValue);
                }
            }
            (When::Switch(_), QuestionKind::Bool) => {}
            (When::Range { min, max }, QuestionKind::Number(rules)) => {
                for bound in [&mut *min, &mut *max].into_iter().flatten() {
                    *bound = bound.rescale(rules.decimals).ok_or(ShowIfValue)?;
                }
                if let (Some(min), Some(max)) = (min, max)
                    && min > max
                {
                    return Err(ShowIfValue);
                }
            }
            _ => return Err(QuestionProblem::ShowIfSource),
        }
        Ok(())
    }

    /// `answer` is the source's checked answer; `None` (unanswered or
    /// hidden) never matches, not even a switch that is off.
    fn matches(&self, answer: Option<&AnswerValue>) -> bool {
        match (self, answer) {
            (When::Picked(mask), Some(AnswerValue::Choices(picked))) => mask & picked != 0,
            (When::Switch(on), Some(AnswerValue::Bool(state))) => on == state,
            (When::Range { min, max }, Some(AnswerValue::Number(d))) => {
                min.is_none_or(|min| *d >= min) && max.is_none_or(|max| *d <= max)
            }
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Question {
    pub id: QuestionId,
    pub kind: QuestionKind,
    pub required: bool,
    pub text: String,
    /// Markdown.
    pub description: String,
    /// Shown only while every condition matches; empty = always shown.
    /// A hidden question is never required and keeps no answer.
    pub show_if: Vec<Condition>,
}

impl Question {
    /// Normalized answer, or `None` if unanswered. `n` numbers the
    /// question in messages.
    fn check_answer(
        &self,
        n: usize,
        value: Option<AnswerValue>,
    ) -> Result<Option<AnswerValue>, SurveyError> {
        use AnswerValue as V;
        use QuestionKind as K;
        let bad = |problem| SurveyError::from(Invalid::Answer { n, problem });

        let value = match (&self.kind, value) {
            (K::Bool, None) => Some(V::Bool(false)),
            (_, None) => None,
            (K::Text | K::RichText, Some(V::Text(text))) => {
                let text = text.trim();
                if too_long(text, limits::TEXT_ANSWER) {
                    return Err(bad(AnswerProblem::TextTooLong {
                        max: limits::TEXT_ANSWER,
                    }));
                }
                (!text.is_empty()).then(|| V::Text(text.to_owned()))
            }
            (K::Number(rules), Some(V::Number(d))) => Some(V::Number(rules.check(d).map_err(bad)?)),
            (K::Choice(rules), Some(V::Choices(mask))) => {
                rules.check(mask).map_err(bad)?.map(V::Choices)
            }
            (K::Bool, Some(V::Bool(on))) => Some(V::Bool(on)),
            (K::File, Some(V::Upload(file))) => {
                if file.data.len() > limits::FILE_SIZE {
                    return Err(bad(AnswerProblem::FileTooLarge {
                        max_mb: limits::FILE_SIZE >> 20,
                    }));
                }
                // an empty upload is no file picked
                (!file.data.is_empty()).then(|| V::Upload(file.cleaned()))
            }
            (_, Some(_)) => return Err(bad(AnswerProblem::WrongType)),
        };

        match value {
            None if self.required => Err(Invalid::Required { n }.into()),
            Some(V::Bool(false)) if self.required => Err(Invalid::MustBeOn { n }.into()),
            value => Ok(value),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Section {
    pub id: SectionId,
    /// Markdown.
    pub description: String,
    pub questions: Vec<Question>,
}

/// Survey aggregate root. Vec order is display order.
#[derive(Debug, Clone)]
pub struct Survey {
    pub id: SurveyId,
    pub access_key: AccessKey,
    pub owner: UserId,
    pub name: String,
    /// Markdown.
    pub description: String,
    pub flags: SurveyFlags,
    /// Own accent; `None` = the site's.
    pub color: Option<Color>,
    /// Version of `sections`. Every edit adds one; answers to
    /// different revisions are not comparable.
    pub revision: u32,
    pub created_at: i64,
    pub sections: Vec<Section>,
    pub(super) password_hash: Option<String>,
}

impl Survey {
    pub fn has_password(&self) -> bool {
        self.password_hash.is_some()
    }

    pub fn questions(&self) -> impl Iterator<Item = &Question> {
        self.sections.iter().flat_map(|s| &s.questions)
    }

    /// Validate a submission. Returns answers to store: normalized,
    /// in question order, unanswered optional ones dropped. Visible
    /// switches are always answered. Hidden questions (see `show_if`)
    /// are not required and their answers are dropped, not refused:
    /// pages send them before scripts run and from stale drafts.
    pub fn check_answers(&self, answers: Vec<Answer>) -> Result<Vec<Answer>, SurveyError> {
        let mut given = HashMap::with_capacity(answers.len());
        for a in answers {
            if given.insert(a.question_id, a.value).is_some() {
                return Err(Invalid::AnsweredTwice.into());
            }
        }

        let mut out = Vec::with_capacity(given.len());
        let mut upload_size = 0;
        // By question index, for conditions: checked choice, switch and
        // number answers; `None` if hidden, unanswered or another kind.
        let mut known: Vec<Option<AnswerValue>> = Vec::new();
        for (n, q) in self.questions().enumerate() {
            let value = given.remove(&q.id);
            let shown = q
                .show_if
                .iter()
                .all(|c| c.when.matches(known.get(c.source).and_then(Option::as_ref)));
            if !shown {
                known.push(None);
                continue;
            }
            let value = q.check_answer(n + 1, value)?;
            known.push(match &value {
                Some(
                    v @ (AnswerValue::Choices(_) | AnswerValue::Bool(_) | AnswerValue::Number(_)),
                ) => Some(v.clone()),
                _ => None,
            });
            let Some(value) = value else {
                continue;
            };
            if let AnswerValue::Upload(file) = &value {
                upload_size += file.data.len();
                if upload_size > limits::UPLOAD_SIZE {
                    return Err(Invalid::UploadsTooLarge {
                        max_mb: limits::UPLOAD_SIZE >> 20,
                    }
                    .into());
                }
            }
            out.push(Answer {
                question_id: q.id,
                value,
            });
        }

        if !given.is_empty() {
            return Err(Invalid::UnknownQuestion.into());
        }
        Ok(out)
    }
}

#[derive(Debug, Clone)]
pub struct NewQuestion {
    pub kind: QuestionKind,
    pub required: bool,
    pub text: String,
    pub description: String,
    /// See `Question::show_if`.
    pub show_if: Vec<Condition>,
}

#[derive(Debug, Clone)]
pub struct NewSection {
    pub description: String,
    pub questions: Vec<NewQuestion>,
}

/// Survey as submitted by its creator, before ids exist.
#[derive(Debug, Clone)]
pub struct NewSurvey {
    pub name: String,
    pub description: String,
    pub flags: SurveyFlags,
    /// Own accent; `None` = the site's.
    pub color: Option<Color>,
    /// Plaintext; hashed before storing.
    pub password: Option<String>,
    pub sections: Vec<NewSection>,
}

fn too_long(s: &str, max: usize) -> bool {
    s.chars().count() > max
}

impl NewSurvey {
    /// Check limits and trim text. Returns the normalized survey.
    pub fn validate(mut self) -> Result<Self, SurveyError> {
        use limits::*;

        self.name = self.name.trim().to_owned();
        if self.name.is_empty() || too_long(&self.name, NAME) {
            return Err(Invalid::NameLength { max: NAME }.into());
        }
        if too_long(&self.description, DESCRIPTION) {
            return Err(Invalid::DescriptionTooLong.into());
        }
        if let Some(pw) = &self.password
            && (pw.is_empty() || too_long(pw, PASSWORD))
        {
            return Err(Invalid::PasswordLength { max: PASSWORD }.into());
        }
        if self.sections.is_empty() || self.sections.len() > SECTIONS {
            return Err(Invalid::SectionCount { max: SECTIONS }.into());
        }
        let total: usize = self.sections.iter().map(|s| s.questions.len()).sum();
        if total == 0 || total > QUESTIONS {
            return Err(Invalid::QuestionCount { max: QUESTIONS }.into());
        }

        let mut n = 0;
        // Kinds of the questions validated so far, for conditions.
        let mut kinds = Vec::with_capacity(total);
        for section in &mut self.sections {
            if too_long(&section.description, DESCRIPTION) {
                return Err(Invalid::SectionDescriptionTooLong.into());
            }
            for q in &mut section.questions {
                n += 1;
                let bad = |problem| SurveyError::from(Invalid::Question { n, problem });
                q.text = q.text.trim().to_owned();
                if q.text.is_empty() || too_long(&q.text, QUESTION_TEXT) {
                    return Err(bad(QuestionProblem::TextLength { max: QUESTION_TEXT }));
                }
                if too_long(&q.description, DESCRIPTION) {
                    return Err(bad(QuestionProblem::DescriptionTooLong));
                }
                match &mut q.kind {
                    QuestionKind::Number(rules) => rules.validate().map_err(bad)?,
                    QuestionKind::Choice(rules) => rules.validate().map_err(bad)?,
                    QuestionKind::Text
                    | QuestionKind::RichText
                    | QuestionKind::Bool
                    | QuestionKind::File => {}
                }
                if q.show_if.len() > CONDITIONS {
                    return Err(bad(QuestionProblem::ShowIfCount { max: CONDITIONS }));
                }
                for c in &mut q.show_if {
                    // only earlier questions are in `kinds`
                    let source = kinds
                        .get(c.source)
                        .ok_or(bad(QuestionProblem::ShowIfSource))?;
                    c.when.validate(source).map_err(bad)?;
                }
                kinds.push(q.kind.clone());
            }
        }
        Ok(self)
    }

    pub fn has_file_questions(&self) -> bool {
        self.sections
            .iter()
            .flat_map(|s| &s.questions)
            .any(|q| q.kind == QuestionKind::File)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::file::Upload;
    use super::*;

    pub fn question(kind: QuestionKind, required: bool) -> NewQuestion {
        NewQuestion {
            kind,
            required,
            text: " Q? ".into(),
            description: String::new(),
            show_if: Vec::new(),
        }
    }

    pub fn choice(options: &[&str], min: u8, max: u8) -> QuestionKind {
        QuestionKind::Choice(ChoiceRules {
            options: options.iter().map(|o| o.to_string()).collect(),
            min,
            max,
        })
    }

    pub fn number(decimals: u8, min: Option<&str>, max: Option<&str>) -> QuestionKind {
        let d = |s: &str| Decimal::parse(s).unwrap();
        QuestionKind::Number(NumberRules {
            decimals,
            min: min.map(d),
            max: max.map(d),
        })
    }

    pub fn upload(name: &str, size: usize) -> AnswerValue {
        AnswerValue::Upload(Upload {
            name: name.into(),
            content_type: "text/plain".into(),
            data: vec![b'x'; size],
        })
    }

    pub fn new_survey(questions: Vec<NewQuestion>) -> NewSurvey {
        NewSurvey {
            name: " Poll ".into(),
            description: "**hi**".into(),
            flags: SurveyFlags::empty(),
            color: None,
            password: None,
            sections: vec![NewSection {
                description: String::new(),
                questions,
            }],
        }
    }

    /// Validated survey with made-up ids 1, 2, … for its questions.
    fn survey(questions: Vec<NewQuestion>) -> Survey {
        let new = new_survey(questions).validate().unwrap();
        let questions = new.sections[0]
            .questions
            .iter()
            .zip(1..)
            .map(|(q, id)| Question {
                id: QuestionId(id),
                kind: q.kind.clone(),
                required: q.required,
                text: q.text.clone(),
                description: q.description.clone(),
                show_if: q.show_if.clone(),
            })
            .collect();
        Survey {
            id: SurveyId(1),
            access_key: AccessKey::from_db(1),
            owner: UserId(1),
            name: new.name,
            description: new.description,
            flags: new.flags,
            color: None,
            revision: 0,
            created_at: 0,
            sections: vec![Section {
                id: SectionId(1),
                description: String::new(),
                questions,
            }],
            password_hash: None,
        }
    }

    fn answer(id: i64, value: AnswerValue) -> Answer {
        Answer {
            question_id: QuestionId(id),
            value,
        }
    }

    /// One answer to question 1 of a one-question survey.
    fn check_one(
        kind: QuestionKind,
        required: bool,
        value: Option<AnswerValue>,
    ) -> Result<Option<AnswerValue>, SurveyError> {
        let answers = value.map(|v| vec![answer(1, v)]).unwrap_or_default();
        survey(vec![question(kind, required)])
            .check_answers(answers)
            .map(|mut out| out.pop().map(|a| a.value))
    }

    fn num(s: &str) -> AnswerValue {
        AnswerValue::Number(Decimal::parse(s).unwrap())
    }

    #[test]
    fn validate_trims_and_checks() {
        let s = new_survey(vec![question(choice(&[" a ", "b"], 1, 1), true)])
            .validate()
            .unwrap();
        assert_eq!(s.name, "Poll");
        let q = &s.sections[0].questions[0];
        assert_eq!(q.text, "Q?");
        assert_eq!(q.kind, choice(&["a", "b"], 1, 1));

        let bad_kinds = [
            choice(&["a"], 1, 1),
            choice(&["a\nb", "c"], 1, 1),
            choice(&["a", ""], 1, 1),
            choice(&["a", "b"], 0, 1),
            choice(&["a", "b"], 2, 1),
            choice(&["a", "b"], 1, 3),
            number(limits::DECIMALS + 1, None, None),
            number(0, Some("0.5"), None),
            number(2, Some("5"), Some("1")),
        ];
        for kind in bad_kinds {
            let s = new_survey(vec![question(kind.clone(), false)]);
            assert!(s.validate().is_err(), "{kind:?}");
        }
        assert!(new_survey(vec![]).validate().is_err());
    }

    #[test]
    fn validate_puts_number_limits_at_scale() {
        let s = new_survey(vec![question(number(2, Some("-1"), Some("2.5")), false)])
            .validate()
            .unwrap();
        let QuestionKind::Number(rules) = &s.sections[0].questions[0].kind else {
            panic!()
        };
        assert_eq!(rules.min.map(|d| (d.units(), d.scale())), Some((-100, 2)));
        assert_eq!(rules.max.map(|d| (d.units(), d.scale())), Some((250, 2)));
    }

    #[test]
    fn text_answers() {
        for kind in [QuestionKind::Text, QuestionKind::RichText] {
            let text = |s: &str| Some(AnswerValue::Text(s.into()));
            assert_eq!(
                check_one(kind.clone(), true, text(" *hi* ")).unwrap(),
                text("*hi*")
            );
            assert!(check_one(kind.clone(), true, text("  ")).is_err());
            assert_eq!(check_one(kind.clone(), false, text("  ")).unwrap(), None);
            let long = "x".repeat(limits::TEXT_ANSWER + 1);
            assert!(check_one(kind.clone(), false, Some(AnswerValue::Text(long))).is_err());
            assert!(check_one(kind, false, Some(AnswerValue::Bool(true))).is_err());
        }
    }

    #[test]
    fn number_answers() {
        let kind = number(1, Some("0"), Some("10"));
        let Some(AnswerValue::Number(d)) = check_one(kind.clone(), true, Some(num("2.5"))).unwrap()
        else {
            panic!()
        };
        assert_eq!((d.units(), d.scale()), (25, 1));
        assert!(check_one(kind.clone(), true, Some(num("10"))).is_ok());
        for bad in ["2.55", "-0.1", "10.1"] {
            assert!(
                check_one(kind.clone(), true, Some(num(bad))).is_err(),
                "{bad}"
            );
        }
        assert!(check_one(kind.clone(), true, None).is_err());
        assert!(check_one(number(0, None, None), false, Some(num("1.5"))).is_err());
        assert!(check_one(number(0, None, None), false, Some(num("-99999"))).is_ok());
    }

    #[test]
    fn choice_answers() {
        let some = |mask| Some(AnswerValue::Choices(mask));
        let single = choice(&["a", "b", "c"], 1, 1);
        assert_eq!(
            check_one(single.clone(), true, some(0b10)).unwrap(),
            some(0b10)
        );
        assert!(check_one(single.clone(), true, some(0b11)).is_err());
        assert!(check_one(single.clone(), true, some(0b1000)).is_err());
        assert!(check_one(single.clone(), true, some(0)).is_err());
        assert_eq!(check_one(single, false, some(0)).unwrap(), None);

        let two_or_three = choice(&["a", "b", "c", "d"], 2, 3);
        assert!(check_one(two_or_three.clone(), false, some(0b1)).is_err());
        assert!(check_one(two_or_three.clone(), false, some(0b1111)).is_err());
        assert_eq!(
            check_one(two_or_three, false, some(0b1010)).unwrap(),
            some(0b1010)
        );
    }

    #[test]
    fn bool_answers() {
        let on = Some(AnswerValue::Bool(true));
        let off = Some(AnswerValue::Bool(false));
        assert_eq!(check_one(QuestionKind::Bool, false, None).unwrap(), off);
        assert_eq!(
            check_one(QuestionKind::Bool, false, on.clone()).unwrap(),
            on
        );
        assert!(check_one(QuestionKind::Bool, true, off).is_err());
        assert!(check_one(QuestionKind::Bool, true, None).is_err());
        assert_eq!(check_one(QuestionKind::Bool, true, on.clone()).unwrap(), on);
    }

    #[test]
    fn file_answers() {
        let Some(AnswerValue::Upload(file)) =
            check_one(QuestionKind::File, true, Some(upload("a/cv.txt", 3))).unwrap()
        else {
            panic!()
        };
        assert_eq!(file.name, "cv.txt");
        assert!(check_one(QuestionKind::File, true, Some(upload("x", 0))).is_err());
        assert_eq!(
            check_one(QuestionKind::File, false, Some(upload("x", 0))).unwrap(),
            None
        );
        let big = upload("x", limits::FILE_SIZE + 1);
        assert!(check_one(QuestionKind::File, false, Some(big)).is_err());

        // each file fits, together they do not
        let s = survey(
            (0..3)
                .map(|_| question(QuestionKind::File, false))
                .collect(),
        );
        let answers = (1..=3)
            .map(|id| answer(id, upload("x", limits::FILE_SIZE)))
            .collect();
        assert!(s.check_answers(answers).is_err());
    }

    #[test]
    fn submission_shape() {
        let s = survey(vec![
            question(QuestionKind::Text, false),
            question(QuestionKind::Bool, false),
        ]);
        let text = |id| answer(id, AnswerValue::Text("hi".into()));
        assert!(s.check_answers(vec![text(1), text(1)]).is_err());
        assert!(s.check_answers(vec![text(9)]).is_err());
        assert!(
            s.check_answers(vec![answer(1, upload("x", 1))]).is_err(),
            "wrong type"
        );
        let stored = s.check_answers(vec![]).unwrap();
        assert_eq!(stored, [answer(2, AnswerValue::Bool(false))]);
    }

    fn shown_if(mut q: NewQuestion, show_if: &[(usize, When)]) -> NewQuestion {
        q.show_if = show_if
            .iter()
            .map(|(source, when)| Condition {
                source: *source,
                when: when.clone(),
            })
            .collect();
        q
    }

    fn range(min: Option<&str>, max: Option<&str>) -> When {
        let d = |s: &str| Decimal::parse(s).unwrap();
        When::Range {
            min: min.map(d),
            max: max.map(d),
        }
    }

    #[test]
    fn validate_conditions() {
        let sources = || {
            vec![
                question(choice(&["a", "b", "c"], 1, 1), false),
                question(QuestionKind::Bool, false),
                question(number(1, None, None), false),
                question(QuestionKind::Text, false),
            ]
        };
        let check = |show_if: &[(usize, When)]| {
            let mut qs = sources();
            qs.push(shown_if(question(QuestionKind::Text, false), show_if));
            new_survey(qs).validate()
        };
        let problem = |show_if: &[(usize, When)]| match check(show_if) {
            Err(SurveyError::Invalid(Invalid::Question { n: 5, problem })) => problem,
            other => panic!("{show_if:?}: {other:?}"),
        };

        let ok = [
            (0, When::Picked(0b101)),
            (1, When::Switch(false)),
            (2, range(Some("1"), None)),
            (2, range(None, None)),
        ];
        let s = check(&ok).unwrap();
        // bounds are put at the source's scale
        let When::Range { min: Some(min), .. } = s.sections[0].questions[4].show_if[2].when else {
            panic!()
        };
        assert_eq!(min.scale(), 1);

        for (show_if, expected) in [
            ((3, When::Switch(true)), QuestionProblem::ShowIfSource), // text source
            ((4, When::Switch(true)), QuestionProblem::ShowIfSource), // itself
            ((9, When::Switch(true)), QuestionProblem::ShowIfSource), // later
            ((0, When::Switch(true)), QuestionProblem::ShowIfSource), // kind mismatch
            ((1, When::Picked(1)), QuestionProblem::ShowIfSource),
            ((0, When::Picked(0)), QuestionProblem::ShowIfValue),
            ((0, When::Picked(0b1000)), QuestionProblem::ShowIfValue),
            ((2, range(Some("0.25"), None)), QuestionProblem::ShowIfValue),
            (
                (2, range(Some("2"), Some("1"))),
                QuestionProblem::ShowIfValue,
            ),
        ] {
            assert_eq!(
                problem(std::slice::from_ref(&show_if)),
                expected,
                "{show_if:?}"
            );
        }

        let many = vec![(1, When::Switch(true)); limits::CONDITIONS + 1];
        assert_eq!(
            problem(&many),
            QuestionProblem::ShowIfCount {
                max: limits::CONDITIONS
            }
        );
    }

    #[test]
    fn hidden_questions() {
        // 1 switch; 2 required text if 1 is on; 3 required switch if 1 is
        // off; 4 required text if 3 is on (a chain).
        let s = survey(vec![
            question(QuestionKind::Bool, false),
            shown_if(
                question(QuestionKind::Text, true),
                &[(0, When::Switch(true))],
            ),
            shown_if(
                question(QuestionKind::Bool, true),
                &[(0, When::Switch(false))],
            ),
            shown_if(
                question(QuestionKind::Text, true),
                &[(2, When::Switch(true))],
            ),
        ]);
        let on = |id| answer(id, AnswerValue::Bool(true));
        let text = |id| answer(id, AnswerValue::Text("hi".into()));

        // 1 on: 2 is required, 3 and 4 hidden; their answers are dropped
        assert!(matches!(
            s.check_answers(vec![on(1)]),
            Err(SurveyError::Invalid(Invalid::Required { n: 2 }))
        ));
        let stored = s
            .check_answers(vec![on(1), text(2), on(3), text(4)])
            .unwrap();
        assert_eq!(stored, [on(1), text(2)], "hidden switch stores nothing");

        // 1 off (unanswered): 2 hidden, 3 must be on, then 4 is required
        assert!(matches!(
            s.check_answers(vec![text(2)]),
            Err(SurveyError::Invalid(Invalid::MustBeOn { n: 3 }))
        ));
        assert!(matches!(
            s.check_answers(vec![on(3)]),
            Err(SurveyError::Invalid(Invalid::Required { n: 4 }))
        ));
        let stored = s.check_answers(vec![on(3), text(4)]).unwrap();
        assert_eq!(
            stored,
            [answer(1, AnswerValue::Bool(false)), on(3), text(4)]
        );
    }

    #[test]
    fn hidden_source_hides_dependents() {
        // 3 depends on 2 being off; 2 is hidden, so 3 is too
        let s = survey(vec![
            question(QuestionKind::Bool, false),
            shown_if(
                question(QuestionKind::Bool, false),
                &[(0, When::Switch(true))],
            ),
            shown_if(
                question(QuestionKind::Text, true),
                &[(1, When::Switch(false))],
            ),
        ]);
        assert_eq!(
            s.check_answers(vec![]).unwrap(),
            [answer(1, AnswerValue::Bool(false))]
        );
    }

    #[test]
    fn several_conditions_all_match() {
        let s = survey(vec![
            question(choice(&["a", "b", "c"], 1, 3), false),
            question(number(0, None, None), false),
            shown_if(
                question(QuestionKind::Text, true),
                &[(0, When::Picked(0b011)), (1, range(Some("18"), Some("65")))],
            ),
        ]);
        let picks = |mask| answer(1, AnswerValue::Choices(mask));
        let age = |s| answer(2, num(s));
        let shown = |answers: Vec<Answer>| {
            matches!(
                s.check_answers(answers),
                Err(SurveyError::Invalid(Invalid::Required { n: 3 }))
            )
        };
        assert!(
            shown(vec![picks(0b110), age("18")]),
            "any of the options, inclusive min"
        );
        assert!(shown(vec![picks(0b001), age("65")]), "inclusive max");
        assert!(
            !shown(vec![picks(0b100), age("30")]),
            "option not in the set"
        );
        assert!(!shown(vec![picks(0b001), age("66")]), "out of range");
        assert!(!shown(vec![picks(0b001)]), "unanswered number");
        assert!(!shown(vec![age("30")]), "unanswered choice");
    }

    #[test]
    fn flags() {
        let f = SurveyFlags::SAVE_IP | SurveyFlags::SAVE_USER_AGENT;
        assert_eq!(f.bits(), 0b11);
        assert!(f.contains(SurveyFlags::SAVE_IP));
        assert!(!SurveyFlags::empty().contains(SurveyFlags::SAVE_IP));
        assert_eq!(
            SurveyFlags::from_bits(0b100),
            Some(SurveyFlags::WARN_DOUBLE_SUBMIT)
        );
        assert_eq!(SurveyFlags::from_bits(0b1000), None);
    }
}
