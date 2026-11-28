use super::Texts;

pub static TEXTS: Texts = Texts {
    page_not_found: "Страница не найдена.",
    sign_in: "Войти",
    sign_up: "Регистрация",
    sign_out: "Выйти",
    dark_mode: "Тёмная тема",
    light_mode: "Светлая тема",
    language: "Язык",

    home_title: "Задавайте людям вопросы.",
    home_lead: "Создайте опрос, поделитесь ссылкой, читайте ответы.",
    home_signed_in_before: "Вы вошли как ",
    home_signed_in_after: ".",
    home_create_account: "Создать аккаунт",
    home_points: [
        (
            "Любые вопросы",
            "Текст, форматированный текст, числа, один или несколько вариантов, да или нет, файлы.",
        ),
        (
            "Одна ссылка",
            "Работает на телефонах. Можно показывать по одному вопросу или встроить в другую страницу.",
        ),
        (
            "Ваш сервер",
            "Устанавливается у вас. Ответы хранятся в вашей базе данных.",
        ),
    ],

    username: "Имя пользователя",
    password: "Пароль",
    username_hint: "3–32 символа: латинские буквы, цифры, _ или -",
    password_hint: "Не меньше 8 символов",
    create_account: "Создать аккаунт",
    no_account: "Нет аккаунта? ",
    have_account: "Уже есть аккаунт? ",

    account: "Аккаунт",
    new_username: "Новое имя пользователя",
    save_username: "Сохранить имя",
    username_changed: "Имя пользователя изменено.",
    current_password: "Текущий пароль",
    new_password: "Новый пароль",
    signs_out_others: "Выполнит выход на всех других устройствах.",
    change_password: "Сменить пароль",
    password_changed: "Пароль изменён.",
    delete_account: "Удаление аккаунта",
    delete_warning: "Аккаунт будет удалён навсегда. Это нельзя отменить.",
    delete_my_account: "Удалить мой аккаунт",

    answered_before: "Вы уже отправляли ответы на этот опрос из этого браузера. \
                      Повторная отправка добавит второй ответ.",
    required_note: "Все вопросы обязательны, если не отмечены как необязательные.",
    submit: "Отправить",
    no_passwords: "Никогда не отправляйте пароли через эту форму.",
    question_missing: "На этот вопрос нужно ответить.",
    answer_missing: "Ответьте на отмеченные вопросы, чтобы отправить.",
    back: "Назад",
    next: "Далее",
    step_of: |n, of| format!("{n} из {of}"),
    thank_you: "Спасибо.",
    answers_sent: "Ваши ответы отправлены.",

    optional: "(необязательно)",
    your_answer: "Ваш ответ",
    choose_exactly: |n| format!("Выберите {n}"),
    choose_range: |a, b| format!("Выберите от {a} до {b}"),
    number_hint,
    decrease: "Уменьшить",
    increase: "Увеличить",
    no: "Нет",
    yes: "Да",
    editor_mode: "Режим редактора",
    write: "Текст",
    preview: "Просмотр",
    bold: "Жирный",
    italic: "Курсив",
    link: "Ссылка",
    bulleted_list: "Маркированный список",
    code: "Код",
    write_answer: "Напишите ответ…",
    markdown_supported: "Поддерживается Markdown",
    drop_file: "Перетащите файл сюда или ",
    browse: "выберите",
    up_to_mb: |n| format!("До {n} МБ"),
    sent_with_answers: "Отправится вместе с ответами",
    remove_file: "Убрать файл",
    file_badge: "ФАЙЛ",

    err_sign_in: "Войдите, чтобы продолжить.",
    err_internal: "Что-то пошло не так. Попробуйте ещё раз.",
    err_unreachable: "Не удалось связаться с сервером. Попробуйте ещё раз.",
    err_unreadable_answers: "Не удалось прочитать ответы. Возможно, файлы слишком большие.",
    err_username: |min, max| {
        format!(
            "Имя пользователя должно быть от {min} до {max} {}: латинские буквы, цифры, _ или -.",
            chars(max)
        )
    },
    err_password: |min, max| format!("Пароль должен быть от {min} до {max} {}.", chars(max)),
    err_username_taken: "Это имя пользователя уже занято.",
    err_wrong_credentials: "Неверное имя пользователя или пароль.",
    err_wrong_password: "Неверный пароль.",
    err_survey_not_found: "Опрос не найден.",
    err_survey_password: "Неверный пароль опроса.",
    err_uploads_off: "Загрузка файлов на этом сервере недоступна.",

    err_name: |max| format!("Название должно быть от 1 до {max} {}.", chars(max)),
    err_description_long: "Описание опроса слишком длинное.",
    err_survey_password_length: |max| {
        format!("Пароль опроса должен быть от 1 до {max} {}.", chars(max))
    },
    err_section_count: |max| {
        let w = genitive(max as u64, "раздела", "разделов");
        format!("В опросе должно быть от 1 до {max} {w}.")
    },
    err_question_count: |max| {
        let w = genitive(max as u64, "вопроса", "вопросов");
        format!("В опросе должно быть от 1 до {max} {w}.")
    },
    err_section_description_long: "Описание раздела слишком длинное.",
    err_question: |n, msg| format!("Вопрос {n}: {msg}"),
    q_text: |max| format!("текст должен быть от 1 до {max} {}.", chars(max)),
    q_description_long: "описание слишком длинное.",
    q_decimals: |max| format!("не больше {max} {} после запятой.", places(max)),
    q_bound_scale: |bound, d| {
        let w = count(u64::from(d), "знак", "знака", "знаков");
        format!("граница {bound} не укладывается в {d} {w} после запятой.")
    },
    q_min_above_max: "минимум больше максимума.",
    q_option_count: |min, max| {
        let w = genitive(max as u64, "варианта", "вариантов");
        format!("нужно от {min} до {max} {w}.")
    },
    q_option_text: |max| {
        format!(
            "варианты должны быть от 1 до {max} {} в одну строку.",
            chars(max)
        )
    },
    q_picks: |n| format!("можно выбрать от 1 до {n}, минимум не больше максимума."),
    q_show_if_source: "условие может зависеть только от более раннего вопроса с вариантами, переключателем или числом.",
    q_show_if_value: "условие никогда не выполнится.",
    q_show_if_count: |max| {
        format!(
            "не больше {max} {}.",
            genitive(max as u64, "условия", "условий")
        )
    },

    err_answered_twice: "На вопрос ответили дважды.",
    err_unknown_question: "Ответ на вопрос, которого нет в этом опросе.",
    err_required: |n| format!("Вопрос {n} обязателен."),
    err_must_be_on: |n| format!("Вопрос {n} нужно включить."),
    err_uploads_total: |mb| format!("Файлы вместе больше {mb} МБ."),
    err_answer: |n, msg| format!("Ответ {n}: {msg}"),
    a_text_long: |max| format!("не больше {max} {}.", chars(max)),
    a_file_large: |mb| format!("файл больше {mb} МБ."),
    a_wrong_type: "неверный тип.",
    a_not_text: "это не текст.",
    a_not_number: "введите число.",
    a_whole_number: "введите целое число.",
    a_decimals: |d| format!("не больше {d} {} после запятой.", places(d)),
    a_number_large: "слишком большое число.",
    a_range: |min, max| match (min, max) {
        (Some(a), Some(b)) => format!("должно быть от {a} до {b}."),
        (Some(a), None) => format!("должно быть не меньше {a}."),
        (None, Some(b)) => format!("должно быть не больше {b}."),
        (None, None) => "вне допустимого диапазона.".into(),
    },
    a_unknown_option: "неизвестный вариант.",
    a_picks: |min, max| match (min, max) {
        (1, 1) => "выберите один вариант.".into(),
        (a, b) if a == b => {
            let w = count(u64::from(a), "вариант", "варианта", "вариантов");
            format!("выберите {a} {w}.")
        }
        (a, b) => {
            let w = genitive(u64::from(b), "варианта", "вариантов");
            format!("выберите от {a} до {b} {w}.")
        }
    },

    // admin
    admin: "Управление",
    admin_title: "Управление сайтом",
    count_users: "Пользователи",
    count_surveys: "Опросы",
    count_responses: "Ответы",
    site_settings: "Настройки сайта",
    site_name: "Название сайта",
    site_name_hint: "Видно в шапке и во вкладке браузера.",
    allow_sign_up: "Разрешить регистрацию",
    allow_sign_up_hint: "Любой может создать аккаунт.",
    hide_from_search: "Скрыть от поисковиков",
    hide_from_search_hint: "Просит поисковые системы не показывать этот сайт.",
    theme: "Тема",
    theme_hint: "Внешний вид всех страниц. Светлый или тёмный режим посетители выбирают сами.",
    primary_color: "Основной цвет",
    primary_color_hint: "Кнопки, ссылки и выделения. Текст на нём сам становится тёмным или светлым.",
    preset_colors: [
        "Синий",
        "Бирюзовый",
        "Зелёный",
        "Янтарный",
        "Оранжевый",
        "Красный",
        "Розовый",
        "Фиолетовый",
        "Графитовый",
    ],
    custom_color: "Другой цвет",
    survey_colors: "Разрешить цвета опросов",
    survey_colors_hint: "Авторы опросов могут задать опросу свой основной цвет.",
    save_settings: "Сохранить настройки",
    settings_saved: "Настройки сохранены.",
    role_admin: "Администратор",
    role_user: "Пользователь",
    you: "(вы)",
    make_admin: "Сделать администратором",
    remove_admin: "Снять администратора",
    role_banned: "Заблокирован",
    ban: "Заблокировать",
    unban: "Разблокировать",
    admin_sections: "Разделы управления",
    admin_overview: "Обзор",
    database: "База данных",
    database_hint: "Копия всего, что есть в базе: аккаунты с хешами паролей, опросы и ответы. Загруженных файлов в ней нет. Храните её в тайне.",
    download_database: "Скачать базу данных",
    add_user: "Добавить пользователя",
    add_user_hint: "Работает и при закрытой регистрации. Передайте пароль человеку сами.",
    new_user_admin: "Администратор",
    new_user_admin_hint: "Может менять настройки сайта и пользователей.",
    user_added: "Пользователь добавлен.",
    pages: "Страницы",
    page_previous: "Назад",
    page_next: "Вперёд",
    page_of: |page, pages| format!("Страница {page} из {pages}"),
    sign_ups_closed: "Регистрация закрыта.",
    signed_in_before: "Вы вошли как ",
    signed_in_after: ". Выйдите, чтобы войти в другой аккаунт.",
    err_color: "Выберите цвет вида #2f5bea.",
    err_csrf: "Страница устарела. Обновите её и попробуйте снова.",
    err_theme: "Выберите тему из списка.",
    err_site_name: |max| {
        format!(
            "Название сайта должно быть от 1 до {max} {} в одну строку.",
            chars(max)
        )
    },
    err_demote_self: "Нельзя снять права администратора с себя.",
    err_last_admin: "На сайте должен остаться хотя бы один администратор.",
    err_banned: "Эта учётная запись заблокирована.",

    // editor
    my_surveys: "Мои опросы",
    new_survey: "Новый опрос",
    edit_survey: "Правка опроса",
    no_surveys: "Опросов пока нет.",
    surveys_sign_in: "Войдите",
    surveys_signed_out: ", чтобы создавать и править опросы.",
    edit: "Изменить",
    responses: |n| format!("{n} {}", count(n, "ответ", "ответа", "ответов")),
    open_survey: "Открыть опрос",
    survey_name: "Название",
    survey_description: "Описание",
    survey_own_color: "Свой цвет",
    survey_own_color_hint: "Показывать опрос в этом цвете вместо цвета сайта.",
    survey_color: "Цвет опроса",
    section_n: |n| format!("Раздел {n}"),
    section_intro: "Вступление к разделу",
    add_section: "Добавить раздел",
    remove_section: "Удалить раздел",
    question_n: |n| format!("Вопрос {n}"),
    question_text: "Вопрос",
    question_details: "Пояснение",
    question_kind: "Тип ответа",
    kind_text: "Короткий текст",
    kind_rich_text: "Длинный текст (Markdown)",
    kind_number: "Число",
    kind_choice: "Выбор",
    kind_bool: "Переключатель",
    kind_file: "Файл",
    required: "Обязательный",
    options_one_per_line: "Варианты, по одному в строке",
    fewest_picks: "Минимум выбрать",
    most_picks: "Максимум выбрать",
    decimal_places: "Знаков после запятой",
    minimum: "Минимум",
    maximum: "Максимум",
    no_limit_hint: "Оставьте пустым, если без ограничения.",
    show_if: "Показывать, только если",
    show_if_hint: "Должны выполняться все условия. Без условий вопрос показывается всегда. Скрытый вопрос не обязателен.",
    show_if_source: "Вопрос",
    pick_question: "Выберите вопрос",
    question_n_text: |n, text| format!("Вопрос {n}: {text}"),
    show_if_any_of: "Выбран любой из вариантов",
    switch_state: "Переключатель",
    switched_on: "Включён",
    switched_off: "Выключен",
    show_if_range_hint: "Ответ должен быть в этих пределах, включительно. Оставьте поле пустым, если без ограничения.",
    add_condition: "Добавить условие",
    remove_condition: "Удалить условие",
    add_question: "Добавить вопрос",
    remove_question: "Удалить вопрос",
    move_up: "Выше",
    move_down: "Ниже",
    save_survey: "Сохранить опрос",
    survey_saved: "Опрос сохранён.",
    delete_survey: "Удалить опрос",
    delete_survey_warning: "Опрос и все ответы на него будут удалены навсегда. Это нельзя отменить.",
    delete_for_good: "Удалить навсегда",
    cancel: "Отмена",
    edit_answered_warning: |n| {
        format!(
            "У этой версии {n} {}. Сохранение начнёт новую версию: эти ответы останутся отдельно, сравнить их с новыми не получится.",
            count(n, "ответ", "ответа", "ответов")
        )
    },
    err_survey_changed: "Опрос изменили, пока вы отвечали. Обновите страницу, чтобы ответить на новую версию.",
    q_bound_not_number: "границы должны быть числами.",
};

fn number_hint(decimals: u8, min: Option<&str>, max: Option<&str>) -> String {
    let range = match (min, max) {
        (Some(a), Some(b)) => Some(format!("от {a} до {b}")),
        (Some(a), None) => Some(format!("не меньше {a}")),
        (None, Some(b)) => Some(format!("не больше {b}")),
        (None, None) => None,
    };
    if decimals == 0 {
        return range.map_or("Целое число".into(), |r| {
            format!("Целое число, {r}")
        });
    }
    let rule = format!("{decimals} {} после запятой", places(decimals));
    match range {
        Some(r) => format!("{r}, до {rule}"),
        None => format!("До {rule}"),
    }
}

/// "символа"/"символов" after "до N", "не больше N".
fn chars(n: usize) -> &'static str {
    genitive(n as u64, "символа", "символов")
}

/// "знака"/"знаков" after "до N", "не больше N".
fn places(n: u8) -> &'static str {
    genitive(u64::from(n), "знака", "знаков")
}

/// Noun after a number: 1 вариант, 2 варианта, 5 вариантов.
fn count(n: u64, one: &'static str, few: &'static str, many: &'static str) -> &'static str {
    match (n % 10, n % 100) {
        (1, r) if r != 11 => one,
        (2..=4, r) if !(12..=14).contains(&r) => few,
        _ => many,
    }
}

/// Noun in genitive after "до N", "не больше N": до 1 варианта, до 5 вариантов.
fn genitive(n: u64, one: &'static str, many: &'static str) -> &'static str {
    match (n % 10, n % 100) {
        (1, r) if r != 11 => one,
        _ => many,
    }
}
