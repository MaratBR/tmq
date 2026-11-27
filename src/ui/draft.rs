//! Unsent survey answers, kept in this browser until the survey is submitted.
//! Values go to localStorage; picked files go to IndexedDB, which stores them as they
//! are and allows far more than localStorage's few megabytes.
//! Browser only: call from events and effects.

use js_sys::{Array, Promise};
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    DataTransfer, Event, EventInit, EventTarget, File, FormData, HtmlFormElement, HtmlInputElement,
    HtmlTextAreaElement, IdbDatabase, IdbKeyRange, IdbObjectStore, IdbRequest, IdbTransactionMode,
    Storage, UrlSearchParams,
};

/// IndexedDB database and its store of files, keyed `{survey}/{field}`.
const DB: &str = "tmq";
const FILES: &str = "files";

/// Saves after an edit. Bind to the form's `input` and `change` events.
pub fn save(survey: &str, form: &HtmlFormElement, ev: &Event) {
    let file_input = ev
        .target()
        .and_then(|t| t.dyn_into::<HtmlInputElement>().ok())
        .filter(|i| i.type_() == "file");
    match file_input {
        Some(input) if ev.type_() == "change" => save_file(survey, &input, ev.is_trusted()),
        Some(_) => {}
        None => save_values(survey, form),
    }
}

/// Puts a saved draft back into the form and fires the events its controls listen to.
pub fn restore(survey: &str, form: &HtmlFormElement) {
    let saved = storage()
        .and_then(|s| s.get_item(&storage_key(survey)).ok().flatten())
        .and_then(|s| UrlSearchParams::new_with_str(&s).ok());
    let mut file_inputs = Vec::new();
    let elements = form.elements();
    for i in 0..elements.length() {
        let Some(el) = elements.item(i) else { continue };
        if let Some(area) = el.dyn_ref::<HtmlTextAreaElement>() {
            if let Some(value) = saved.as_ref().and_then(|p| p.get(&area.name())) {
                area.set_value(&value);
                notify(area, "input");
            }
            continue;
        }
        let Some(input) = el.dyn_ref::<HtmlInputElement>() else {
            continue;
        };
        match (input.type_().as_str(), &saved) {
            ("file", _) => file_inputs.push(input.clone()),
            ("hidden", _) | (_, None) => {}
            ("checkbox" | "radio", Some(saved)) => {
                let on = saved
                    .get_all(&input.name())
                    .includes(&input.value().into(), 0);
                input.set_checked(on);
                notify(input, "change");
            }
            (_, Some(saved)) => {
                if let Some(value) = saved.get(&input.name()) {
                    input.set_value(&value);
                    notify(input, "input");
                }
            }
        }
    }
    restore_files(survey.to_owned(), file_inputs);
}

/// Forgets the draft, once the answers are sent.
pub fn clear(survey: &str) {
    if let Some(s) = storage() {
        _ = s.remove_item(&storage_key(survey));
    }
    // every key starting `{survey}/`; '0' sorts right after '/'
    let range = IdbKeyRange::bound_with_lower_open_and_upper_open(
        &format!("{survey}/").into(),
        &format!("{survey}0").into(),
        false,
        true,
    );
    if let Ok(range) = range {
        spawn_local(async move {
            _ = files(IdbTransactionMode::Readwrite, |s| s.delete(&range)).await;
        });
    }
}

/// Tells listeners a control's value changed, as the browser does after a user edit:
/// `input` for text, `change` for checks and files. Use after setting a value from code.
pub fn notify(el: &EventTarget, kind: &str) {
    let init = EventInit::new();
    init.set_bubbles(true);
    if let Ok(ev) = Event::new_with_event_init_dict(kind, &init) {
        _ = el.dispatch_event(&ev);
    }
}

fn storage_key(survey: &str) -> String {
    format!("tmq:draft:{survey}")
}

fn file_key(survey: &str, field: &str) -> JsValue {
    format!("{survey}/{field}").into()
}

/// This browser's localStorage, if allowed.
pub fn storage() -> Option<Storage> {
    window().local_storage().ok().flatten()
}

/// All text values of the form, url-encoded. Files are kept apart.
fn save_values(survey: &str, form: &HtmlFormElement) {
    let (Ok(data), Ok(params)) = (FormData::new_with_form(form), UrlSearchParams::new()) else {
        return;
    };
    for entry in js_sys::try_iter(&data).ok().flatten().into_iter().flatten() {
        let Ok(entry) = entry.map(JsCast::unchecked_into::<Array>) else {
            continue;
        };
        if let (Some(name), Some(value)) = (entry.get(0).as_string(), entry.get(1).as_string()) {
            params.append(&name, &value);
        }
    }
    if let Some(s) = storage() {
        // full storage just means no draft
        _ = s.set_item(&storage_key(survey), &String::from(params.to_string()));
    }
}

/// Stores a file the user picked, drops it when the input is emptied.
/// An untrusted change with a file comes from `restore`: that file is stored already.
fn save_file(survey: &str, input: &HtmlInputElement, trusted: bool) {
    let key = file_key(survey, &input.name());
    match input.files().and_then(|f| f.get(0)) {
        Some(file) if trusted => spawn_local(async move {
            _ = files(IdbTransactionMode::Readwrite, |s| {
                s.put_with_key(&file, &key)
            })
            .await;
        }),
        Some(_) => {}
        None => spawn_local(async move {
            _ = files(IdbTransactionMode::Readwrite, |s| s.delete(&key)).await;
        }),
    }
}

fn restore_files(survey: String, inputs: Vec<HtmlInputElement>) {
    spawn_local(async move {
        for input in inputs {
            let key = file_key(&survey, &input.name());
            let Ok(found) = files(IdbTransactionMode::Readonly, |s| s.get(&key)).await else {
                continue;
            };
            let Ok(file) = found.dyn_into::<File>() else {
                continue;
            };
            // the user picked another file meanwhile
            if input.files().is_some_and(|f| f.length() > 0) {
                continue;
            }
            let Ok(picked) = DataTransfer::new() else {
                continue;
            };
            if picked.items().add_with_file(&file).is_ok() {
                input.set_files(picked.files().as_ref());
                notify(&input, "change");
            }
        }
    });
}

/// Runs one request on the files store and waits for its result.
async fn files(
    mode: IdbTransactionMode,
    request: impl FnOnce(&IdbObjectStore) -> Result<IdbRequest, JsValue>,
) -> Result<JsValue, JsValue> {
    let open = window()
        .indexed_db()?
        .ok_or("IndexedDB is unavailable")?
        .open_with_u32(DB, 1)?;
    let upgrading = open.clone();
    let on_upgrade = Closure::once_into_js(move || {
        if let Ok(db) = upgrading.result() {
            _ = db
                .unchecked_into::<IdbDatabase>()
                .create_object_store(FILES);
        }
    });
    open.set_onupgradeneeded(Some(on_upgrade.unchecked_ref()));
    let db: IdbDatabase = done(&open).await?.unchecked_into();
    let result = match db
        .transaction_with_str_and_mode(FILES, mode)
        .and_then(|t| t.object_store(FILES))
        .and_then(|store| request(&store))
    {
        Ok(req) => done(&req).await,
        Err(e) => Err(e),
    };
    // closes once the transaction is done
    db.close();
    result
}

async fn done(req: &IdbRequest) -> Result<JsValue, JsValue> {
    let promise = Promise::new(&mut |resolve, reject| {
        let ok = req.clone();
        let on_success = Closure::once_into_js(move || {
            _ = resolve.call1(&JsValue::NULL, &ok.result().unwrap_or_default());
        });
        let on_error = Closure::once_into_js(move || _ = reject.call0(&JsValue::NULL));
        req.set_onsuccess(Some(on_success.unchecked_ref()));
        req.set_onerror(Some(on_error.unchecked_ref()));
    });
    JsFuture::from(promise).await
}
