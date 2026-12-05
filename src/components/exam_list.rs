use leptos::prelude::*;

use crate::model::Exam;

#[component]
pub fn ExamList(exams: Vec<Exam>, on_open: Callback<Exam>) -> impl IntoView {
    let count = exams.len();
    let status = if count == 0 {
        "No hay exámenes embebidos.".to_string()
    } else {
        format!("{count} examen(es) disponibles.")
    };

    let items = exams
        .into_iter()
        .map(|exam| {
            let title = exam.title.clone();
            let key = exam.key.clone();
            let questions = exam.questions.len();
            let exam_for_click = exam.clone();
            view! {
                <button class="item" on:click=move |_| on_open.run(exam_for_click.clone())>
                    <span>
                        <strong>{title}</strong>
                        <small>{format!("{key} · {questions} preguntas")}</small>
                    </span>
                    <span class="open">"Abrir >"</span>
                </button>
            }
        })
        .collect_view();

    view! {
        <p class="sub">{status}</p>
        <div class="list">{items}</div>
    }
}
