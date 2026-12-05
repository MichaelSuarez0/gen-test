use leptos::prelude::*;

use crate::components::exam_list::ExamList;
use crate::components::history::History;
use crate::components::quiz::Quiz;
use crate::data;
use crate::model::Exam;
use crate::storage::{self, ResultEntry};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Exams,
    Exam,
    History,
}

#[component]
pub fn App() -> impl IntoView {
    let (exams, errors) = data::load_exams();
    let has_errors = !errors.is_empty();
    let errors_text = errors.join(" · ");

    let tab = RwSignal::new(Tab::Exams);
    let current = RwSignal::new(Option::<Exam>::None);
    let results = RwSignal::new(storage::read_results());

    let open = Callback::new(move |exam: Exam| {
        current.set(Some(exam));
        tab.set(Tab::Exam);
        if let Some(window) = web_sys::window() {
            let _ = window.scroll_to_with_x_and_y(0.0, 0.0);
        }
    });

    let on_saved = Callback::new(move |_entry: ResultEntry| {
        results.set(storage::read_results());
    });

    view! {
        <main>
            <h1>"Generador de exámenes"</h1>
            <p class="sub">
                "Tus exámenes aparecen embebidos al abrir esta página. Selecciona uno para empezar."
            </p>

            <Show when=move || has_errors fallback=|| ()>
                <p class="err">{errors_text.clone()}</p>
            </Show>

            <div class="tabs">
                <button
                    class:on=move || tab.get() == Tab::Exams
                    on:click=move |_| tab.set(Tab::Exams)
                >
                    "1. Exámenes"
                </button>
                <button
                    class:on=move || tab.get() == Tab::Exam
                    on:click=move |_| {
                        if current.get_untracked().is_some() {
                            tab.set(Tab::Exam);
                        } else {
                            tab.set(Tab::Exams);
                        }
                    }
                >
                    "2. Examen"
                </button>
                <button
                    class:on=move || tab.get() == Tab::History
                    on:click=move |_| tab.set(Tab::History)
                >
                    "3. Resultados"
                </button>
            </div>

            <Show when=move || tab.get() == Tab::Exams fallback=|| ()>
                <ExamList exams=exams.clone() on_open=open />
            </Show>

            <Show when=move || tab.get() == Tab::Exam fallback=|| ()>
                {move || {
                    current
                        .get()
                        .map(|exam| view! { <Quiz exam=exam on_saved=on_saved /> })
                }}
            </Show>

            <Show when=move || tab.get() == Tab::History fallback=|| ()>
                <History results=results />
            </Show>
        </main>
    }
}
