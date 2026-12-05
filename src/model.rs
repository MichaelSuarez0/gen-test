use serde::Deserialize;

#[derive(Clone, Debug)]
pub struct Exam {
    pub key: String,
    pub title: String,
    pub questions: Vec<Question>,
}

#[derive(Clone, Debug)]
pub struct Question {
    pub text: String,
    pub options: Vec<String>,
    pub correct: usize,
    pub explanation: String,
    pub category: String,
    pub topic: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawExam {
    WithMeta {
        #[serde(default)]
        titulo: Option<String>,
        preguntas: Vec<RawQuestion>,
    },
    Bare(Vec<RawQuestion>),
}

#[derive(Deserialize)]
struct RawQuestion {
    pregunta: String,
    opciones: Vec<String>,
    correcta: Correcta,
    #[serde(default)]
    explicacion: String,
    #[serde(default)]
    categoria: String,
    #[serde(default)]
    tema: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Correcta {
    Index(usize),
    Letter(String),
}

pub fn parse_exam(key: &str, text: &str) -> Result<Exam, String> {
    let raw: RawExam =
        serde_json::from_str(text).map_err(|e| format!("{key}: JSON inválido: {e}"))?;

    let (title, raw_questions) = match raw {
        RawExam::WithMeta { titulo, preguntas } => (titulo, preguntas),
        RawExam::Bare(preguntas) => (None, preguntas),
    };

    if raw_questions.is_empty() {
        return Err(format!("{key}: falta la lista «preguntas»."));
    }

    let title = title
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| title_from_key(key));

    let mut questions = Vec::with_capacity(raw_questions.len());
    for (i, q) in raw_questions.into_iter().enumerate() {
        if q.opciones.len() < 2 {
            return Err(format!(
                "{key}: pregunta {}: revisa «pregunta» y «opciones».",
                i + 1
            ));
        }

        let correct = match q.correcta {
            Correcta::Index(n) => n,
            Correcta::Letter(s) => match letter_index(&s) {
                Some(n) => n,
                None => {
                    return Err(format!(
                        "{key}: pregunta {}: «correcta» no es válida (usa 0, 1, 2 o a, b, c).",
                        i + 1
                    ))
                }
            },
        };

        if correct >= q.opciones.len() {
            return Err(format!(
                "{key}: pregunta {}: «correcta» no es válida (usa 0, 1, 2 o a, b, c).",
                i + 1
            ));
        }

        questions.push(Question {
            text: q.pregunta,
            options: q.opciones,
            correct,
            explanation: q.explicacion,
            category: q.categoria,
            topic: q.tema,
        });
    }

    Ok(Exam {
        key: key.to_string(),
        title,
        questions,
    })
}

fn letter_index(s: &str) -> Option<usize> {
    let s = s.trim().to_ascii_lowercase();
    let mut chars = s.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if ('a'..='j').contains(&c) => Some((c as u8 - b'a') as usize),
        _ => None,
    }
}

fn title_from_key(key: &str) -> String {
    let name = if key.to_ascii_lowercase().ends_with(".json") {
        &key[..key.len() - 5]
    } else {
        key
    };
    name.replace('-', " ").replace('_', " ")
}
