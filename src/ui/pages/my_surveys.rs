use crate::api::editor::{SurveyItem, my_surveys};
use crate::ui::auth::use_auth;
use crate::ui::lang_picker::texts;
use crate::ui::sign_in_prompt::SignInPrompt;
use leptos::prelude::*;
use leptos_meta::Title;

/// The signed-in user's surveys, newest first.
#[component]
pub fn MySurveysPage() -> impl IntoView {
    let auth = use_auth();
    let t = texts();
    view! {
        <Title text=t.my_surveys/>
        <div class="surveys">
            <h1 class="surveys__title">{t.my_surveys}</h1>
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    match auth.user.await {
                        Ok(Some(_)) => view! {
                            <a href="/surveys/new" class="button button--primary surveys__new">{t.new_survey}</a>
                            <SurveyList/>
                        }.into_any(),
                        Ok(None) => view! { <SignInPrompt/> }.into_any(),
                        Err(e) => view! { <p class="page__empty">{e.message(t)}</p> }.into_any(),
                    }
                })}
            </Transition>
        </div>
    }
}

#[component]
fn SurveyList() -> impl IntoView {
    let t = texts();
    let list = Resource::new(|| (), |_| my_surveys());
    view! {
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                match list.await {
                    Ok(list) if list.is_empty() => {
                        view! { <p class="page__empty">{t.no_surveys}</p> }.into_any()
                    }
                    Ok(list) => view! {
                        <ul class="surveys__list">
                            {list.into_iter().map(|item| view! { <SurveyRow item/> }).collect_view()}
                        </ul>
                    }.into_any(),
                    Err(e) => view! { <p class="page__empty">{e.message(t)}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}

#[component]
fn SurveyRow(item: SurveyItem) -> impl IntoView {
    let t = texts();
    let edit = format!("/surveys/{}/edit", item.key);
    let public = format!("/s/{}", item.key);
    view! {
        <li class="surveys__item card">
            <a href=edit.clone() class="surveys__name">{item.name}</a>
            <div class="surveys__meta">
                <a href=public.clone() class="surveys__link">{public.clone()}</a>
                <span>{(t.responses)(item.responses)}</span>
                <a href=edit class="surveys__link">{t.edit}</a>
            </div>
        </li>
    }
}
