//! First start: on an empty database, create the default admin and sample
//! surveys with every question kind, owned by them: `/s/0` in English,
//! `/s/1` in Chinese, `/s/2` in Russian; and `/s/3`, a short English one
//! with conditional questions.

use super::AppState;
use super::accounts::{DEFAULT_ADMIN, UserId};
use super::surveys::{
    AccessKey, ChoiceRules, Condition, Decimal, NewQuestion, NewSection, NewSurvey, NumberRules,
    QuestionKind as K, SurveyFlags, When,
};
use tracing::{error, info, warn};

/// Run on every start. Warns while the admin keeps the default password.
pub async fn run(state: &AppState) {
    match state.accounts.create_default_admin().await {
        Ok(Some(admin)) => {
            info!(
                user = DEFAULT_ADMIN,
                password = DEFAULT_ADMIN,
                "created default admin"
            );
            sample_surveys(state, admin).await;
        }
        Ok(None) => {}
        Err(e) => error!(error = %e, "create default admin"),
    }
    match state.accounts.default_admin_password_unchanged().await {
        Ok(true) => {
            warn!(
                user = DEFAULT_ADMIN,
                "default admin password unchanged: sign in and change it"
            )
        }
        Ok(false) => {}
        Err(e) => error!(error = %e, "check default admin password"),
    }
}

/// Link key and content of each sample survey.
const SAMPLES: [(&str, &SampleText); 3] = [("0", &EN), ("1", &ZH), ("2", &RU)];

/// Link key of the conditional sample.
const CONDITIONAL_KEY: &str = "3";

async fn sample_surveys(state: &AppState, owner: UserId) {
    let uploads = state.surveys.uploads_enabled();
    let samples = SAMPLES
        .iter()
        .map(|&(key, text)| (key, sample(text, uploads)))
        .chain([(CONDITIONAL_KEY, conditional_sample())]);
    for (key, survey) in samples {
        let access_key = AccessKey::parse(key).expect("valid key");
        match state
            .surveys
            .create_with_key(owner, survey, access_key)
            .await
        {
            Ok(_) => info!(path = %format_args!("/s/{key}"), "created sample survey"),
            Err(e) => error!(key, error = %e, "create sample survey"),
        }
    }
}

fn question(kind: K, required: bool, text: &str, description: &str) -> NewQuestion {
    NewQuestion {
        kind,
        required,
        text: text.into(),
        description: description.into(),
        show_if: Vec::new(),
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

/// Words of a sample survey. One shape, so every language shows every kind.
struct SampleText {
    name: &'static str,
    description: &'static str,
    about: &'static str,
    full_name: &'static str,
    github: &'static str,
    github_desc: &'static str,
    years: &'static str,
    areas: &'static str,
    area_options: [&'static str; 6],
    call: &'static str,
    call_desc: &'static str,
    conduct: &'static str,
    conduct_desc: &'static str,
    work: &'static str,
    part: &'static str,
    part_desc: &'static str,
    part_options: [&'static str; 4],
    project: &'static str,
    project_desc: &'static str,
    hours: &'static str,
    time_zone: &'static str,
    languages: &'static str,
    language_options: [&'static str; 5],
    anything_else: &'static str,
    cv: &'static str,
    cv_desc: &'static str,
}

/// Every kind, required and optional, single and multi choice.
fn sample(t: &SampleText, uploads: bool) -> NewSurvey {
    let about = vec![
        question(K::Text, true, t.full_name, ""),
        question(K::Text, false, t.github, t.github_desc),
        question(number(0, "0", "60"), true, t.years, ""),
        question(choice(&t.area_options, 1, 3), true, t.areas, ""),
        question(K::Bool, false, t.call, t.call_desc),
        question(K::Bool, true, t.conduct, t.conduct_desc),
    ];
    let mut work = vec![
        question(choice(&t.part_options, 1, 1), true, t.part, t.part_desc),
        question(K::RichText, true, t.project, t.project_desc),
        question(number(1, "0", "40"), true, t.hours, ""),
        question(number(2, "-12", "14"), false, t.time_zone, ""),
        question(choice(&t.language_options, 2, 2), false, t.languages, ""),
        question(K::Text, false, t.anything_else, ""),
    ];
    if uploads {
        work.push(question(K::File, false, t.cv, t.cv_desc));
    }
    NewSurvey {
        name: t.name.into(),
        description: t.description.into(),
        flags: SurveyFlags::WARN_DOUBLE_SUBMIT,
        color: None,
        password: None,
        sections: vec![
            NewSection {
                description: t.about.into(),
                questions: about,
            },
            NewSection {
                description: t.work.into(),
                questions: work,
            },
        ],
    }
}

/// Text, then a two-option choice; a switch shows for the first option,
/// a number for the second.
fn conditional_sample() -> NewSurvey {
    let picked = |mask| {
        vec![Condition {
            source: 1,
            when: When::Picked(mask),
        }]
    };
    let questions = vec![
        question(K::Text, true, "Your name", ""),
        question(choice(&["Cat", "Dog"], 1, 1), true, "Cat or dog?", ""),
        NewQuestion {
            show_if: picked(0b01),
            ..question(
                K::Bool,
                false,
                "Does your cat go outside?",
                "Shown only if you picked Cat.",
            )
        },
        NewQuestion {
            show_if: picked(0b10),
            ..question(
                number(0, "0", "10"),
                true,
                "How many walks a day?",
                "Shown only if you picked Dog. Required only then.",
            )
        },
    ];
    NewSurvey {
        name: "Pets".into(),
        description: "A short survey whose questions depend on earlier answers.".into(),
        flags: SurveyFlags::empty(),
        color: None,
        password: None,
        sections: vec![NewSection {
            description: String::new(),
            questions,
        }],
    }
}

const EN: SampleText = SampleText {
    name: "Contributor onboarding",
    description: "Thanks for wanting to help out. Two short sections: who you are, \
                  and what you'd like to work on. Only the project maintainers see your answers.",
    about: "## About you\n\nA few basics so maintainers know who's joining.",
    full_name: "Full name",
    github: "GitHub username",
    github_desc: "Used to add you to the `contributors` team.",
    years: "Years of programming experience",
    areas: "Which areas would you like to contribute to?",
    area_options: [
        "Documentation",
        "Frontend",
        "Backend / API",
        "Testing & QA",
        "Design",
        "Translations",
    ],
    call: "Happy to have a short intro call?",
    call_desc: "A maintainer will reach out by email to find a time.",
    conduct: "I will follow the code of conduct",
    conduct_desc: "Required: switch it on to send the form.",
    work: "## Your work\n\nTell us what you'd like to work on. Long answers \
           support [Markdown](https://commonmark.org/help/): **bold**, lists and `code`.",
    part: "Which part of the system would you like to own first?",
    part_desc: "Pick the one you're most curious about; you can switch later.",
    part_options: ["Web client", "API server", "Workers", "Storage"],
    project: "Describe a project you're proud of",
    project_desc: "What it does, what you built, and anything you'd do differently.",
    hours: "Hours per week you can contribute",
    time_zone: "Your time zone, in hours from UTC",
    languages: "Pick the two languages you read best",
    language_options: ["English", "German", "Spanish", "Japanese", "Russian"],
    anything_else: "Anything else we should know?",
    cv: "Upload your CV",
    cv_desc: "A portfolio link in the previous answer works just as well.",
};

const ZH: SampleText = SampleText {
    name: "贡献者入门",
    description: "感谢你愿意参与贡献。表单分两部分：你是谁，以及你想做什么。\
                  只有项目维护者能看到你的回答。",
    about: "## 关于你\n\n一些基本信息，方便维护者了解新成员。",
    full_name: "姓名",
    github: "GitHub 用户名",
    github_desc: "用于将你加入 `contributors` 团队。",
    years: "编程经验（年）",
    areas: "你想参与哪些方面的工作？",
    area_options: [
        "文档",
        "前端",
        "后端 / API",
        "测试与质量保证",
        "设计",
        "翻译",
    ],
    call: "愿意进行一次简短的介绍通话吗？",
    call_desc: "维护者会通过电子邮件与你约定时间。",
    conduct: "我会遵守行为准则",
    conduct_desc: "必填：打开开关才能提交表单。",
    work: "## 你的工作\n\n告诉我们你想做什么。较长的回答支持 \
           [Markdown](https://commonmark.org/help/)：**粗体**、列表和 `代码`。",
    part: "你最想先负责系统的哪个部分？",
    part_desc: "选你最感兴趣的那个，之后可以更换。",
    part_options: ["Web 客户端", "API 服务器", "后台任务", "存储"],
    project: "介绍一个你引以为豪的项目",
    project_desc: "它是做什么的，你做了哪些部分，如果重来你会怎么改。",
    hours: "每周可投入的小时数",
    time_zone: "你所在的时区（与 UTC 相差的小时数）",
    languages: "选出你阅读最流利的两种语言",
    language_options: ["中文", "英语", "德语", "日语", "俄语"],
    anything_else: "还有什么想让我们知道的吗？",
    cv: "上传你的简历",
    cv_desc: "在上一题中附上作品集链接也可以。",
};

const RU: SampleText = SampleText {
    name: "Анкета нового участника",
    description: "Спасибо, что хотите помочь. Два коротких раздела: кто вы и над чем \
                  хотите работать. Ваши ответы видят только мейнтейнеры проекта.",
    about: "## О вас\n\nНемного основных сведений, чтобы мейнтейнеры знали, кто к ним присоединяется.",
    full_name: "Имя и фамилия",
    github: "Имя пользователя на GitHub",
    github_desc: "Нужно, чтобы добавить вас в команду `contributors`.",
    years: "Опыт программирования, лет",
    areas: "В каких областях вы хотите участвовать?",
    area_options: [
        "Документация",
        "Фронтенд",
        "Бэкенд / API",
        "Тестирование и QA",
        "Дизайн",
        "Переводы",
    ],
    call: "Готовы коротко познакомиться по видеосвязи?",
    call_desc: "Мейнтейнер напишет вам на почту, чтобы договориться о времени.",
    conduct: "Я буду соблюдать кодекс поведения",
    conduct_desc: "Обязательно: включите, чтобы отправить форму.",
    work: "## Ваша работа\n\nРасскажите, над чем хотите работать. В длинных ответах \
           работает [Markdown](https://commonmark.org/help/): **жирный**, списки и `код`.",
    part: "За какую часть системы вы хотели бы отвечать в первую очередь?",
    part_desc: "Выберите ту, что интереснее всего; потом можно сменить.",
    part_options: ["Веб-клиент", "API-сервер", "Фоновые задачи", "Хранилище"],
    project: "Расскажите о проекте, которым гордитесь",
    project_desc: "Что он делает, что сделали вы и что сделали бы иначе.",
    hours: "Сколько часов в неделю вы готовы уделять",
    time_zone: "Ваш часовой пояс, часов от UTC",
    languages: "Выберите два языка, на которых читаете лучше всего",
    language_options: ["Русский", "Английский", "Немецкий", "Испанский", "Японский"],
    anything_else: "Что ещё нам стоит знать?",
    cv: "Загрузите резюме",
    cv_desc: "Ссылка на портфолио в предыдущем ответе тоже подойдёт.",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_are_valid() {
        for (key, text) in SAMPLES {
            assert!(AccessKey::parse(key).is_some(), "{key}");
            sample(text, true).validate().unwrap();
        }
        assert!(AccessKey::parse(CONDITIONAL_KEY).is_some());
        conditional_sample().validate().unwrap();
    }
}
