use include_dir::{include_dir, Dir};

use crate::model::{parse_exam, Exam};

static EXAMS_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/data/examenes");

pub fn load_exams() -> (Vec<Exam>, Vec<String>) {
    let mut exams = Vec::new();
    let mut errors = Vec::new();

    let mut files: Vec<_> = EXAMS_DIR
        .files()
        .filter(|file| {
            file.path()
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("json"))
                .unwrap_or(false)
        })
        .collect();

    files.sort_by(|a, b| {
        let name = |file: &&include_dir::File<'_>| {
            file.path()
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default()
        };
        name(a).cmp(&name(b))
    });

    for file in files {
        let key = file
            .path()
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();

        match std::str::from_utf8(file.contents()) {
            Ok(text) => match parse_exam(&key, text) {
                Ok(exam) => exams.push(exam),
                Err(err) => errors.push(err),
            },
            Err(_) => errors.push(format!("{key}: el archivo no es UTF-8 válido.")),
        }
    }

    (exams, errors)
}
