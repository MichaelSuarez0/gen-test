use crate::model::Exam;

#[derive(Clone, Debug, PartialEq)]
pub struct TopicStat {
    pub name: String,
    pub ok: usize,
    pub total: usize,
    pub pct: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CategoryStat {
    pub name: String,
    pub ok: usize,
    pub total: usize,
    pub pct: usize,
    pub topics: Vec<TopicStat>,
}

struct TopicAcc {
    name: String,
    ok: usize,
    total: usize,
}

struct CategoryAcc {
    name: String,
    ok: usize,
    total: usize,
    topics: Vec<TopicAcc>,
}

pub fn pct(ok: usize, total: usize) -> usize {
    if total == 0 {
        0
    } else {
        (ok as f64 / total as f64 * 100.0).round() as usize
    }
}

pub fn build_stats(exam: &Exam, picks: &[i32]) -> Vec<CategoryStat> {
    let mut cats: Vec<CategoryAcc> = Vec::new();

    for (i, q) in exam.questions.iter().enumerate() {
        let cat = if q.category.trim().is_empty() {
            "General"
        } else {
            q.category.as_str()
        };
        let topic = if q.topic.trim().is_empty() {
            "General"
        } else {
            q.topic.as_str()
        };
        let ok = picks.get(i).copied() == Some(q.correct as i32);

        let ci = match cats.iter().position(|c| c.name == cat) {
            Some(idx) => idx,
            None => {
                cats.push(CategoryAcc {
                    name: cat.to_string(),
                    ok: 0,
                    total: 0,
                    topics: Vec::new(),
                });
                cats.len() - 1
            }
        };
        let cat_acc = &mut cats[ci];
        cat_acc.total += 1;
        if ok {
            cat_acc.ok += 1;
        }

        let ti = match cat_acc.topics.iter().position(|t| t.name == topic) {
            Some(idx) => idx,
            None => {
                cat_acc.topics.push(TopicAcc {
                    name: topic.to_string(),
                    ok: 0,
                    total: 0,
                });
                cat_acc.topics.len() - 1
            }
        };
        let topic_acc = &mut cat_acc.topics[ti];
        topic_acc.total += 1;
        if ok {
            topic_acc.ok += 1;
        }
    }

    let mut out: Vec<CategoryStat> = cats
        .into_iter()
        .map(|c| {
            let mut topics: Vec<TopicStat> = c
                .topics
                .into_iter()
                .map(|t| TopicStat {
                    name: t.name,
                    ok: t.ok,
                    total: t.total,
                    pct: pct(t.ok, t.total),
                })
                .collect();
            topics.sort_by(|a, b| a.pct.cmp(&b.pct).then(b.total.cmp(&a.total)));
            CategoryStat {
                name: c.name,
                ok: c.ok,
                total: c.total,
                pct: pct(c.ok, c.total),
                topics,
            }
        })
        .collect();

    out.sort_by(|a, b| a.pct.cmp(&b.pct).then(b.total.cmp(&a.total)));
    out
}

pub fn weak_topics(stats: &[CategoryStat]) -> Vec<TopicStat> {
    let mut flat: Vec<TopicStat> = stats
        .iter()
        .flat_map(|c| c.topics.iter().cloned())
        .collect();
    flat.sort_by(|a, b| a.pct.cmp(&b.pct).then(b.total.cmp(&a.total)));
    flat.into_iter().filter(|t| t.pct < 100).take(3).collect()
}
