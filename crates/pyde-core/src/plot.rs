//! The numbers the Plotter view draws: how each top-level number changed from
//! one run to the next.

use crate::report::ValueInfo;

/// The values of one name, oldest run first.
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    pub name: String,
    pub values: Vec<f64>,
}

/// The number a value's text shows, if it is a plain number.
///
/// The agent writes plain values as Python does, so a string keeps its quotes
/// and `True` stays a word. Neither can be drawn.
pub fn number_in(repr: &str) -> Option<f64> {
    repr.trim()
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}

/// One series for each name that was ever a number, in the order the names
/// first appeared. `runs` holds the final values of each run.
pub fn series(runs: &[Vec<ValueInfo>]) -> Vec<Series> {
    let mut all: Vec<Series> = Vec::new();
    for value in runs.iter().flatten() {
        let Some(number) = number_in(&value.repr) else {
            continue;
        };
        match all.iter_mut().find(|series| series.name == value.name) {
            Some(series) => series.values.push(number),
            None => all.push(Series {
                name: value.name.clone(),
                values: vec![number],
            }),
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(name: &str, repr: &str) -> ValueInfo {
        serde_json::from_value(serde_json::json!({
            "name": name,
            "type": "int",
            "repr": repr,
        }))
        .expect("a value")
    }

    #[test]
    fn only_plain_numbers_count() {
        assert_eq!(number_in("3"), Some(3.0));
        assert_eq!(number_in("-2.5"), Some(-2.5));
        assert_eq!(number_in("1e3"), Some(1000.0));
        for other in ["'3'", "True", "[1, 2]", "nan", "inf", ""] {
            assert_eq!(number_in(other), None, "{other}");
        }
    }

    #[test]
    fn each_run_adds_a_point() {
        let runs = vec![
            vec![value("total", "1"), value("name", "'Ada'")],
            vec![value("count", "7"), value("total", "4")],
        ];
        let found = series(&runs);
        assert_eq!(
            found,
            vec![
                Series {
                    name: "total".into(),
                    values: vec![1.0, 4.0]
                },
                Series {
                    name: "count".into(),
                    values: vec![7.0]
                },
            ]
        );
    }
}
