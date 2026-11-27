use crate::auth::{SignIn, SignOut, SignUp, User, current_user};
use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

type UserResource = Resource<Result<Option<User>, ServerFnError>>;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <link rel="icon" href="data:,"/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let sign_in = ServerAction::<SignIn>::new();
    let sign_up = ServerAction::<SignUp>::new();
    let sign_out = ServerAction::<SignOut>::new();
    // refetch user after any auth action
    let user: UserResource = Resource::new(
        move || {
            (
                sign_in.version().get(),
                sign_up.version().get(),
                sign_out.version().get(),
            )
        },
        |_| current_user(),
    );

    view! {
        <Stylesheet id="leptos" href="/pkg/tmq.css"/>
        <Title text="tmq"/>
        <Router>
            <Header user sign_out/>
            <main class="page">
                <Routes fallback=|| view! { <p class="page__empty">"Page not found."</p> }>
                    <Route path=path!("") view=move || view! { <HomePage user/> }/>
                    <Route path=path!("sign-in") view=move || view! { <SignInPage action=sign_in/> }/>
                    <Route path=path!("sign-up") view=move || view! { <SignUpPage action=sign_up/> }/>
                </Routes>
            </main>
        </Router>
    }
}

/// Server message for user-facing errors, generic text otherwise.
fn error_text(e: ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(msg) => msg,
        _ => "Something went wrong. Try again.".into(),
    }
}

#[component]
fn Header(user: UserResource, sign_out: ServerAction<SignOut>) -> impl IntoView {
    view! {
        <header class="header">
            <a href="/" class="header__brand">"tmq"</a>
            <nav class="header__nav">
                <Transition fallback=|| ()>
                    {move || Suspend::new(async move {
                        match user.await {
                            Ok(Some(u)) => view! {
                                <span class="header__user">{u.username}</span>
                                <ActionForm action=sign_out>
                                    <button type="submit" class="button button--link">"Sign out"</button>
                                </ActionForm>
                            }.into_any(),
                            _ => view! {
                                <a href="/sign-in" class="header__link">"Sign in"</a>
                                <a href="/sign-up" class="header__link">"Sign up"</a>
                            }.into_any(),
                        }
                    })}
                </Transition>
            </nav>
        </header>
    }
}

#[component]
fn HomePage(user: UserResource) -> impl IntoView {
    view! {
        <section class="home">
            <h1 class="home__title">"Ask people questions."</h1>
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    match user.await {
                        Ok(Some(u)) => view! {
                            <p class="home__text">
                                "Signed in as " <strong>{u.username}</strong> ". Surveys coming soon."
                            </p>
                        }.into_any(),
                        _ => view! {
                            <p class="home__text">
                                "Make a survey, share the link, read the answers. "
                                <a href="/sign-up">"Create an account"</a> " to start."
                            </p>
                        }.into_any(),
                    }
                })}
            </Transition>
        </section>
    }
}

#[component]
fn SignInPage(action: ServerAction<SignIn>) -> impl IntoView {
    let error = move || action.value().get().and_then(Result::err).map(error_text);
    view! {
        <section class="auth">
            <h1 class="auth__title">"Sign in"</h1>
            <ActionForm action>
                <div class="auth__form">
                    <label class="field">
                        <span class="field__label">"Username"</span>
                        <input class="field__input" type="text" name="username"
                            autocomplete="username" required/>
                    </label>
                    <label class="field">
                        <span class="field__label">"Password"</span>
                        <input class="field__input" type="password" name="password"
                            autocomplete="current-password" required/>
                    </label>
                    {move || error().map(|e| view! { <p class="auth__error" role="alert">{e}</p> })}
                    <button type="submit" class="button button--primary"
                        disabled=move || action.pending().get()>"Sign in"</button>
                </div>
            </ActionForm>
            <p class="auth__switch">"No account? " <a href="/sign-up">"Sign up"</a></p>
        </section>
    }
}

#[component]
fn SignUpPage(action: ServerAction<SignUp>) -> impl IntoView {
    let error = move || action.value().get().and_then(Result::err).map(error_text);
    view! {
        <section class="auth">
            <h1 class="auth__title">"Sign up"</h1>
            <ActionForm action>
                <div class="auth__form">
                    <label class="field">
                        <span class="field__label">"Username"</span>
                        <input class="field__input" type="text" name="username"
                            autocomplete="username" required minlength="3" maxlength="32"
                            pattern="[A-Za-z0-9_\\-]+"/>
                        <span class="field__hint">"3–32 letters, numbers, _ or -"</span>
                    </label>
                    <label class="field">
                        <span class="field__label">"Password"</span>
                        <input class="field__input" type="password" name="password"
                            autocomplete="new-password" required minlength="8" maxlength="128"/>
                        <span class="field__hint">"At least 8 characters"</span>
                    </label>
                    {move || error().map(|e| view! { <p class="auth__error" role="alert">{e}</p> })}
                    <button type="submit" class="button button--primary"
                        disabled=move || action.pending().get()>"Create account"</button>
                </div>
            </ActionForm>
            <p class="auth__switch">"Have an account? " <a href="/sign-in">"Sign in"</a></p>
        </section>
    }
}
