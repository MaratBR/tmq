use crate::api::appearance::{ColorMode, SetColorMode};
use leptos::prelude::*;
use leptos_meta::Html;

/// Light/dark switch. Puts the chosen mode on `<html data-mode>`; without one the OS decides.
/// Renders both options and css shows the one not in use,
/// since before a choice only the browser knows the OS mode.
#[component]
pub fn ModeSwitch() -> impl IntoView {
    let action = ServerAction::<SetColorMode>::new();
    let chosen = chosen_mode();
    // a failed switch keeps the last good mode
    let mode = Memo::new(
        move |prev: Option<&Option<ColorMode>>| match action.value().get() {
            Some(Ok(mode)) => Some(mode),
            _ => prev.copied().unwrap_or(chosen),
        },
    );

    view! {
        <Html {..} data-mode=move || mode.get().map(ColorMode::as_str)/>
        <ActionForm action attr:class="mode">
            <button type="submit" name="mode" value="dark"
                class="mode__option mode__option--dark button button--link">"Dark mode"</button>
            <button type="submit" name="mode" value="light"
                class="mode__option mode__option--light button button--link">"Light mode"</button>
        </ActionForm>
    }
}

/// The server reads the cookie; the client reads what the server rendered.
fn chosen_mode() -> Option<ColorMode> {
    #[cfg(feature = "ssr")]
    {
        crate::api::appearance::chosen_color_mode()
    }
    #[cfg(not(feature = "ssr"))]
    {
        document()
            .document_element()?
            .get_attribute("data-mode")?
            .parse()
            .ok()
    }
}
