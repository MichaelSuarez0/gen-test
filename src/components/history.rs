use leptos::prelude::*;

use crate::storage::{self, ResultEntry};

#[component]
pub fn History(results: RwSignal<Vec<ResultEntry>>) -> impl IntoView {
    let clear = move |_| {
        if results.get_untracked().is_empty() {
            return;
        }
        let Some(window) = web_sys::window() else {
            return;
        };
        if window
            .confirm_with_message("¿Borrar todo el historial de resultados?")
            .unwrap_or(false)
        {
            storage::clear_results();
            results.set(Vec::new());
        }
    };

    let export = move |_| {
        let list = results.get_untracked();
        if !list.is_empty() {
            storage::export_results(&list);
        }
    };

    view! {
        <p class="sub">
            {move || {
                let count = results.get().len();
                if count == 0 {
                    "Aún no has terminado ningún examen.".to_string()
                } else {
                    format!("{count} resultado(s) guardado(s) en este navegador.")
                }
            }}
        </p>

        <div class="list">
            <For each=move || results.get() key=|entry| entry.id.clone() let:entry>
                {
                    let id = entry.id.clone();
                    let archivo = if entry.archivo.is_empty() {
                        String::new()
                    } else {
                        format!("{} · ", entry.archivo)
                    };
                    view! {
                        <div class="item static">
                            <span>
                                <strong>{entry.titulo.clone()}</strong>
                                <small>{format!("{archivo}{}", storage::fmt_date(&entry.fecha))}</small>
                            </span>
                            <span class="open">
                                {format!("{}/{} · {}%", entry.aciertos, entry.total, entry.pct)}
                            </span>
                            <button
                                class="del"
                                title="Eliminar este resultado"
                                on:click=move |_| {
                                    let mut list = results.get_untracked();
                                    list.retain(|item| item.id != id);
                                    storage::write_results(&list);
                                    results.set(list);
                                }
                            >
                                "✕"
                            </button>
                        </div>
                    }
                }
            </For>
        </div>

        <div class="row" style="margin-top:12px">
            <button
                class="btn"
                disabled=move || results.get().is_empty()
                on:click=export
            >
                "Exportar JSON"
            </button>
            <button
                class="btn"
                disabled=move || results.get().is_empty()
                on:click=clear
            >
                "Borrar historial"
            </button>
        </div>
    }
}
