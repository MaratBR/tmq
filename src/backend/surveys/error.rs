use super::number::Decimal;

#[derive(Debug, thiserror::Error)]
pub enum SurveyError {
    /// Bad input the user can fix. The api words it for them.
    #[error("invalid: {0:?}")]
    Invalid(Invalid),
    /// Missing, or not visible to the caller.
    #[error("survey not found")]
    NotFound,
    #[error("wrong survey password")]
    WrongPassword,
    /// The survey was edited after the respondent loaded it. They
    /// reload and answer the new revision.
    #[error("survey changed while answering")]
    Changed,
    #[error("internal: {0}")]
    Internal(String),
}

/// Why input was refused. Data only, no wording. Numbers `n` count
/// questions from 1 across sections.
#[derive(Debug, Clone, PartialEq)]
pub enum Invalid {
    UploadsOff,

    // survey settings
    NameLength { max: usize },
    DescriptionTooLong,
    PasswordLength { max: usize },
    SectionCount { max: usize },
    QuestionCount { max: usize },
    SectionDescriptionTooLong,
    Question { n: usize, problem: QuestionProblem },

    // submissions
    AnsweredTwice,
    UnknownQuestion,
    Required { n: usize },
    MustBeOn { n: usize },
    UploadsTooLarge { max_mb: usize },
    Answer { n: usize, problem: AnswerProblem },
}

/// A question's settings are wrong.
#[derive(Debug, Clone, PartialEq)]
pub enum QuestionProblem {
    TextLength {
        max: usize,
    },
    DescriptionTooLong,
    TooManyDecimals {
        max: u8,
    },
    /// A limit has more fraction digits than the question allows.
    BoundScale {
        bound: Decimal,
        decimals: u8,
    },
    MinAboveMax,
    OptionCount {
        min: usize,
        max: usize,
    },
    OptionText {
        max: usize,
    },
    /// Picks must be within 1–`options`, minimum first.
    Picks {
        options: usize,
    },
    /// A condition's source is not an earlier choice, switch or number
    /// question, or its kind does not fit the condition.
    ShowIfSource,
    /// A condition can never match: no options, an option the source
    /// lacks, a bound with more decimals than the source allows, or
    /// minimum above maximum.
    ShowIfValue,
    ShowIfCount {
        max: usize,
    },
}

/// An answer breaks its question's rules.
#[derive(Debug, Clone, PartialEq)]
pub enum AnswerProblem {
    TextTooLong {
        max: usize,
    },
    FileTooLarge {
        max_mb: usize,
    },
    /// Value of another kind than the question asks for.
    WrongType,
    /// Form field is not UTF-8.
    NotText,
    NotNumber,
    WholeNumber,
    TooManyDecimals {
        max: u8,
    },
    NumberTooLarge,
    OutOfRange {
        min: Option<Decimal>,
        max: Option<Decimal>,
    },
    UnknownOption,
    Picks {
        min: u8,
        max: u8,
    },
}

impl From<Invalid> for SurveyError {
    fn from(e: Invalid) -> Self {
        Self::Invalid(e)
    }
}

impl From<std::io::Error> for SurveyError {
    fn from(e: std::io::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

impl From<sqlx::Error> for SurveyError {
    fn from(e: sqlx::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

impl From<crate::backend::crypto::CryptoError> for SurveyError {
    fn from(e: crate::backend::crypto::CryptoError) -> Self {
        Self::Internal(e.to_string())
    }
}
