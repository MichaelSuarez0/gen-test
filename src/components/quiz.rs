use leptos::html;
use leptos::prelude::*;

use crate::model::Exam;
use crate::stats::{self, CategoryStat};
use crate::storage::{self, ResultEntry};

#[component]
pub fn Quiz(exam: Exam, on_saved: Callback<ResultEntry>) -> impl IntoView {
    let total = exam.questions.len();
    let picks = RwSignal::new(vec![-1i32; total]);
    let corrected = RwSignal::new(false);
    let score = RwSignal::new(0usize);
    let percent = RwSignal::new(0usize);
    let category_stats = RwSignal::new(Vec::<CategoryStat>::new());
    let result_ref = NodeRef::<html::Div>::new();

    let done = Signal::derive(move || {
        picks.with(|list| list.iter().filter(|&&pick| pick >= 0).count())
    });

    let do_correct = Callback::new({
        let exam = exam.clone();
        move |_: ()| {
            if corrected.get_untracked() {
                return;
            }

            let chosen = picks.get_untracked();
            let hits = exam
                .questions
                .iter()
                .enumerate()
                .filter(|(index, question)| {
                    chosen.get(*index).copied() == Some(question.correct as i32)
                })
                .count();
            let pct = stats::pct(hits, total);

            score.set(hits);
            percent.set(pct);
            category_stats.set(stats::build_stats(&exam, &chosen));
            corrected.set(true);

            let entry = ResultEntry {
                id: storage::new_id(),
                titulo: exam.title.clone(),
                archivo: exam.key.clone(),
                aciertos: hits,
                total,
                pct,
                fecha: storage::now_iso(),
            };
            storage::save_result(entry.clone());
            on_saved.run(entry);
        }
    });

    Effect::new(move |_| {
        if corrected.get() {
            if let Some(element) = result_ref.get() {
                element.scroll_into_view();
            }
        }
    });

    let question_views = exam
        .questions
        .iter()
        .enumerate()
        .map(|(qi, question)| {
            let correct = question.correct;
            let options = question
                .options
                .iter()
                .enumerate()
                .map(|(oi, option)| {
                    let label = format!("{}) {}", letter(oi), option);
                    view! {
                        <button
                            class="opt"
                            class:sel=move || {
                                picks.with(|list| list.get(qi).copied() == Some(oi as i32))
                            }
                            class:ok=move || corrected.get() && correct == oi
                            class:no=move || {
                                corrected.get()
                                    && picks.with(|list| list.get(qi).copied() == Some(oi as i32))
                                    && correct != oi
                            }
                            disabled=move || corrected.get()
                            on:click=move |_| {
                                if !corrected.get_untracked() {
                                    picks.update(|list| {
                                        if let Some(slot) = list.get_mut(qi) {
                                            *slot = oi as i32;
                                        }
                                    });
                                }
                            }
                        >
                            {label}
                        </button>
                    }
                })
                .collect_view();

            let explanation = question.explanation.clone();
            let exp_correct = StoredValue::new(format!("✔ Correcto. {explanation}"));
            let exp_wrong = StoredValue::new(format!("✘ Incorrecto. {explanation}"));
            let topic = question.topic.clone();
            let category = question.category.clone();
            let tag = StoredValue::new(if topic.is_empty() {
                String::new()
            } else if category.is_empty() {
                topic
            } else {
                format!("{category} › {topic}")
            });
            let has_tag = !tag.get_value().is_empty();
            let prompt = format!("{}. {}", qi + 1, question.text);

            view! {
                <div class="q">
                    <p>{prompt}</p>
                    {options}
                    <Show when=move || corrected.get() fallback=|| ()>
                        <div class="exp">
                            {move || {
                                let chosen = picks.with(|list| {
                                    list.get(qi).copied().unwrap_or(-1)
                                });
                                if chosen == correct as i32 {
                                    exp_correct.get_value()
                                } else {
                                    exp_wrong.get_value()
                                }
                            }}
                        </div>
                        <Show when=move || has_tag fallback=|| ()>
                            <div class="tag">{move || tag.get_value()}</div>
                        </Show>
                    </Show>
                </div>
            }
        })
        .collect_view();

    view! {
        <div class="bar">
            <i style:width=move || format!("{}%", progress(done.get(), total))></i>
        </div>
        <div>{question_views}</div>

        <p>
            <Show when=move || !corrected.get() fallback=|| ()>
                <button
                    class="btn pri"
                    disabled=move || done.get() != total
                    on:click=move |_| do_correct.run(())
                >
                    {move || format!("Corregir examen ({}/{})", done.get(), total)}
                </button>
            </Show>
        </p>

        <Show when=move || corrected.get() fallback=|| ()>
            <div class="res" node_ref=result_ref>
                <b>{move || format!("{} / {}", score.get(), total)}</b>
                <span>{move || format!("{}% de aciertos", percent.get())}</span>
                {move || result_stats_view(category_stats.get())}
            </div>
        </Show>

        <p>
            <button
                class="btn"
                on:click=move |_| {
                    picks.set(vec![-1; total]);
                    corrected.set(false);
                    score.set(0);
                    percent.set(0);
                    category_stats.set(Vec::new());
                    if let Some(window) = web_sys::window() {
                        let _ = window.scroll_to_with_x_and_y(0.0, 0.0);
                    }
                }
            >
                "Reintentar"
            </button>
        </p>
    }
}

fn result_stats_view(categories: Vec<CategoryStat>) -> impl IntoView {
    let categories = StoredValue::new(categories);

    view! {
        <Show when=move || !categories.get_value().is_empty() fallback=|| ()>
            {move || {
                let all = categories.get_value();
                let best_worst = if all.len() > 1 {
                    let best = all.last().unwrap().clone();
                    let worst = all.first().unwrap().clone();
                    Some((best, worst))
                } else {
                    None
                };
                let weak = stats::weak_topics(&all);

                view! {
                    <div class="stats">
                        <h2>"Por categoría"</h2>
                        {best_worst.map(|(best, worst)| {
                            view! {
                                <p class="stats-sum">
                                    "Mejor: "
                                    <b>{format!("{} ({}%)", best.name, best.pct)}</b>
                                    " · A reforzar: "
                                    <b>{format!("{} ({}%)", worst.name, worst.pct)}</b>
                                </p>
                            }
                        })}
                        <For
                            each=move || categories.get_value()
                            key=|category| category.name.clone()
                            let:category
                        >
                            {
                                let name = category.name.clone();
                                let value =
                                    format!("{}/{} · {}%", category.ok, category.total, category.pct);
                                let width = format!("{}%", category.pct);
                                let color = if category.pct >= 70 {
                                    "var(--ok)"
                                } else if category.pct >= 40 {
                                    "var(--ac)"
                                } else {
                                    "var(--no)"
                                };
                                let subs = category
                                    .topics
                                    .iter()
                                    .map(|topic| {
                                        format!("{} {}/{}", topic.name, topic.ok, topic.total)
                                    })
                                    .collect::<Vec<_>>()
                                    .join(" · ");

                                view! {
                                    <div class="stat">
                                        <div class="stat-top">
                                            <span>{name}</span>
                                            <span>{value}</span>
                                        </div>
                                        <div class="bar mini">
                                            <i style:width=width style:background=color></i>
                                        </div>
                                        <div class="subs">{subs}</div>
                                    </div>
                                }
                            }
                        </For>
                        {(!weak.is_empty()).then(|| {
                            view! {
                                <h2>"Temas a reforzar"</h2>
                                <p class="stats-sum">
                                    {weak
                                        .iter()
                                        .map(|topic| {
                                            format!("{} ({}/{})", topic.name, topic.ok, topic.total)
                                        })
                                        .collect::<Vec<_>>()
                                        .join(" · ")}
                                </p>
                            }
                        })}
                    </div>
                }
            }}
        </Show>
    }
}

fn progress(done: usize, total: usize) -> usize {
    if total == 0 {
        0
    } else {
        done * 100 / total
    }
}

fn letter(index: usize) -> String {
    char::from(b'a' + index.min(25) as u8)
        .to_ascii_uppercase()
        .to_string()
}
