//! Dev data: a sample survey with every question kind at `/s/0`.

use super::AppState;
use super::accounts::{AccountError, UserId};
use super::surveys::{
    AccessKey, ChoiceRules, Decimal, NewQuestion, NewSection, NewSurvey, NumberRules,
    QuestionKind as K, SurveyError, SurveyFlags,
};

const OWNER: &str = "dev";
const OWNER_PASSWORD: &str = "dev-password";

/// Create the sample survey and its owner unless the survey exists.
pub async fn seed(state: &AppState) {
    let key = AccessKey::parse("0").expect("valid key");
    match state.surveys.get(key).await {
        Ok(_) => return,
        Err(SurveyError::NotFound) => {}
        Err(e) => return leptos::logging::error!("dev seed: {e}"),
    }
    let result = async {
        let owner = owner(state).await?;
        let survey = sample(state.surveys.uploads_enabled());
        state
            .surveys
            .create_with_key(owner, survey, key)
            .await
            .map_err(|e| e.to_string())
    };
    match result.await {
        Ok(_) => leptos::logging::log!(
            "dev seed: sample survey at /s/0, owner {OWNER} / {OWNER_PASSWORD}"
        ),
        Err(e) => leptos::logging::error!("dev seed: {e}"),
    }
}

async fn owner(state: &AppState) -> Result<UserId, String> {
    let accounts = &state.accounts;
    let user = match accounts.register(OWNER, OWNER_PASSWORD.into()).await {
        Ok((user, _)) => user,
        Err(AccountError::UsernameTaken) => {
            accounts
                .sign_in(OWNER, OWNER_PASSWORD.into())
                .await
                .map_err(|e| format!("user {OWNER} exists with another password: {e}"))?
                .0
        }
        Err(e) => return Err(e.to_string()),
    };
    Ok(user.id)
}

fn question(kind: K, required: bool, text: &str, description: &str) -> NewQuestion {
    NewQuestion {
        kind,
        required,
        text: text.into(),
        description: description.into(),
    }
}

fn number(decimals: u8, min: &str, max: &str) -> K {
    K::Number(NumberRules {
        decimals,
        min: Decimal::parse(min),
        max: Decimal::parse(max),
    })
}

fn choice(options: &[&str], min: u8, max: u8) -> K {
    K::Choice(ChoiceRules {
        options: options.iter().map(|&o| o.into()).collect(),
        min,
        max,
    })
}

/// Every kind, required and optional, single and multi choice.
fn sample(uploads: bool) -> NewSurvey {
    let about = vec![
        question(K::Text, true, "Full name", ""),
        question(
            K::Text,
            false,
            "GitHub username",
            "Used to add you to the `contributors` team.",
        ),
        question(
            number(0, "0", "60"),
            true,
            "Years of programming experience",
            "",
        ),
        question(
            choice(
                &[
                    "Documentation",
                    "Frontend",
                    "Backend / API",
                    "Testing & QA",
                    "Design",
                    "Translations",
                ],
                1,
                3,
            ),
            true,
            "Which areas would you like to contribute to?",
            "",
        ),
        question(
            K::Bool,
            false,
            "Happy to have a short intro call?",
            "A maintainer will reach out by email to find a time.",
        ),
        question(
            K::Bool,
            true,
            "I will follow the code of conduct",
            "Required: switch it on to send the form.",
        ),
    ];
    let mut work = vec![
        question(
            choice(&["Web client", "API server", "Workers", "Storage"], 1, 1),
            true,
            "Which part of the system would you like to own first?",
            "Pick the one you're most curious about; you can switch later.",
        ),
        question(
            K::RichText,
            true,
            "Describe a project you're proud of",
            "What it does, what you built, and anything you'd do differently.",
        ),
        question(
            number(1, "0", "40"),
            true,
            "Hours per week you can contribute",
            "",
        ),
        question(
            number(2, "-12", "14"),
            false,
            "Your time zone, in hours from UTC",
            "",
        ),
        question(
            choice(
                &["English", "German", "Spanish", "Japanese", "Russian"],
                2,
                2,
            ),
            false,
            "Pick the two languages you read best",
            "",
        ),
        question(K::Text, false, "Anything else we should know?", ""),
    ];
    if uploads {
        work.push(question(
            K::File,
            false,
            "Upload your CV",
            "A portfolio link in the previous answer works just as well.",
        ));
    }
    NewSurvey {
        name: "Contributor onboarding".into(),
        description: "Thanks for wanting to help out. Two short sections: who you are, \
                      and what you'd like to work on. Only the project maintainers see your answers."
            .into(),
        flags: SurveyFlags::empty(),
        password: None,
        sections: vec![
            NewSection {
                description: "## About you\n\nA few basics so maintainers know who's joining."
                    .into(),
                questions: about,
            },
            NewSection {
                description: "## Your work\n\nTell us what you'd like to work on. Long answers \
                              support [Markdown](https://commonmark.org/help/): **bold**, lists and `code`."
                    .into(),
                questions: work,
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_is_valid() {
        sample(true).validate().unwrap();
    }
}
