//! The numbers the Plotter view draws, as Thonny's Plotter does: each line a
//! program prints that has numbers in it adds a point to a line of the chart,
//! while the program runs. `print(temp)` in a loop draws the temperature.
//!
//! The words before a number name its line, so `print("speed", speed)` and
//! `print(f"speed: {speed}")` both draw a line called "speed". A number with no
//! words before it is named by its place in the printed line.

/// The most points one line keeps; older points scroll off the left.
pub const MAX_POINTS: usize = 500;
/// The most lines one chart draws.
pub const MAX_SERIES: usize = 8;

/// The values of one line of the chart, oldest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    pub name: String,
    pub values: Vec<f64>,
}

/// What a running program has printed, as lines of the chart.
#[derive(Clone, Debug, Default)]
pub struct LivePlot {
    pub series: Vec<Series>,
    /// Printed text with no line break yet.
    partial: String,
}

impl LivePlot {
    /// Takes printed text. Only finished lines are read, so a number printed
    /// in two pieces counts once.
    pub fn push(&mut self, text: &str) {
        self.partial.push_str(text);
        while let Some(end) = self.partial.find('\n') {
            let line: String = self.partial.drain(..=end).collect();
            self.line(line.trim_end_matches(['\n', '\r']));
        }
        // A program that never ends a line must not fill memory.
        if self.partial.len() > 4096 {
            self.partial.clear();
        }
    }

    fn line(&mut self, line: &str) {
        for (name, value) in numbers_in(line) {
            let index = match self.series.iter().position(|series| series.name == name) {
                Some(index) => index,
                None if self.series.len() < MAX_SERIES => {
                    self.series.push(Series {
                        name,
                        values: Vec::new(),
                    });
                    self.series.len() - 1
                }
                None => continue,
            };
            let values = &mut self.series[index].values;
            values.push(value);
            if values.len() > MAX_POINTS {
                values.remove(0);
            }
        }
    }
}

/// The numbers of one printed line, each with the name of its chart line.
pub fn numbers_in(line: &str) -> Vec<(String, f64)> {
    let bytes = line.as_bytes();
    let mut found = Vec::new();
    let mut label_start = 0;
    let mut index = 0;
    while index < bytes.len() {
        let Some(end) = number_at(bytes, index) else {
            index += 1;
            continue;
        };
        let text = &line[index..end];
        if let Some(value) = text.parse::<f64>().ok().filter(|value| value.is_finite()) {
            let words = line[label_start..index]
                .trim_matches(|c: char| c.is_whitespace() || ":=,;()[]{}'\"".contains(c));
            let name = if words.is_empty() || words.len() > 40 {
                format!("value {}", found.len() + 1)
            } else {
                words.to_string()
            };
            found.push((name, value));
        }
        index = end;
        label_start = end;
    }
    found
}

/// Where a number that starts at `start` ends. A digit inside a word, such as
/// the 2 of `x2`, is not a number.
fn number_at(bytes: &[u8], start: usize) -> Option<usize> {
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'.';
    if start > 0 && word(bytes[start - 1]) {
        return None;
    }
    let mut at = start;
    if bytes[at] == b'-' || bytes[at] == b'+' {
        at += 1;
    }
    let digits = |at: &mut usize| {
        let from = *at;
        while *at < bytes.len() && bytes[*at].is_ascii_digit() {
            *at += 1;
        }
        *at > from
    };
    let whole = digits(&mut at);
    let mut fraction = false;
    if at < bytes.len() && bytes[at] == b'.' {
        let mut after = at + 1;
        fraction = digits(&mut after);
        if whole || fraction {
            at = after;
        }
    }
    if !whole && !fraction {
        return None;
    }
    if at < bytes.len() && (bytes[at] == b'e' || bytes[at] == b'E') {
        let mut after = at + 1;
        if after < bytes.len() && (bytes[after] == b'-' || bytes[after] == b'+') {
            after += 1;
        }
        if digits(&mut after) {
            at = after;
        }
    }
    if at < bytes.len() && (bytes[at].is_ascii_alphabetic() || bytes[at] == b'_') {
        return None;
    }
    // `3.14.10` is a version, not a number.
    if bytes.get(at) == Some(&b'.') && bytes.get(at + 1).is_some_and(u8::is_ascii_digit) {
        return None;
    }
    Some(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(line: &str) -> Vec<(String, f64)> {
        numbers_in(line)
    }

    #[test]
    fn a_bare_number_is_named_by_its_place() {
        assert_eq!(names("21.5"), [("value 1".to_string(), 21.5)]);
        assert_eq!(
            names("3 -4"),
            [("value 1".to_string(), 3.0), ("value 2".to_string(), -4.0)]
        );
    }

    #[test]
    fn the_words_before_a_number_name_it() {
        assert_eq!(
            names("speed: 12, height = 3.5"),
            [("speed".to_string(), 12.0), ("height".to_string(), 3.5)]
        );
        assert_eq!(names("temp 1e2"), [("temp".to_string(), 100.0)]);
    }

    #[test]
    fn numbers_inside_words_are_not_numbers() {
        assert!(names("x2 is player2").is_empty());
        assert!(names("Your name? Ada").is_empty());
        assert!(names("version 3.14.10").is_empty());
    }

    #[test]
    fn lines_are_read_once_they_end() {
        let mut plot = LivePlot::default();
        plot.push("1");
        assert!(plot.series.is_empty());
        plot.push("2\n3\r\n");
        assert_eq!(
            plot.series,
            [Series {
                name: "value 1".into(),
                values: vec![12.0, 3.0]
            }]
        );
    }

    #[test]
    fn a_long_run_keeps_the_newest_points() {
        let mut plot = LivePlot::default();
        for value in 0..MAX_POINTS + 10 {
            plot.push(&format!("{value}\n"));
        }
        let values = &plot.series[0].values;
        assert_eq!(values.len(), MAX_POINTS);
        assert_eq!(values.last(), Some(&((MAX_POINTS + 9) as f64)));
    }

    #[test]
    fn the_chart_has_a_few_lines_at_most() {
        let line: Vec<String> = (0..20).map(|n| format!("n{n}: {n}")).collect();
        let mut plot = LivePlot::default();
        plot.push(&(line.join(" ") + "\n"));
        assert_eq!(plot.series.len(), MAX_SERIES);
    }
}
