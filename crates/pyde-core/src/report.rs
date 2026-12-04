//! The facts a crash produces.
//!
//! The Python agent reports *facts*; the learner-facing wording is built by
//! [`crate::explain`]. Keeping the two apart means a change in Python's error
//! messages can never rewrite an explanation, and an explanation can never
//! make a fact wrong.

use serde::{Deserialize, Serialize};

/// The version of the report format.
pub const REPORT_VERSION: u32 = 1;

/// One value the learner can see.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValueInfo {
    pub name: String,
    #[serde(rename = "type")]
    pub type_name: String,
    pub repr: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<String>>,
}

/// One frame of the call stack.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameInfo {
    pub file: String,
    pub line: u32,
    pub function: String,
    pub code: Option<String>,
    #[serde(rename = "isUser")]
    pub is_user: bool,
}

/// The facts that only some error types have.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_line: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadowed_module: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<String>,
}

/// Everything known about a crash.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorReport {
    #[serde(default)]
    pub version: u32,
    /// `syntax`, `runtime` or `internal`.
    pub kind: String,
    #[serde(rename = "type")]
    pub error_type: String,
    pub message: String,
    pub file: String,
    #[serde(default)]
    pub line: Option<u32>,
    #[serde(default)]
    pub column: Option<u32>,
    #[serde(rename = "endLine", default)]
    pub end_line: Option<u32>,
    #[serde(rename = "endColumn", default)]
    pub end_column: Option<u32>,
    #[serde(rename = "sourceLine", default)]
    pub source_line: Option<String>,
    #[serde(default)]
    pub frames: Vec<FrameInfo>,
    #[serde(default)]
    pub values: Vec<ValueInfo>,
    #[serde(default)]
    pub locals: Vec<ValueInfo>,
    #[serde(default)]
    pub details: ErrorDetails,
    #[serde(default)]
    pub python: Option<String>,
}

/// The final top-level names of a finished program.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GlobalsSnapshot {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub variables: Vec<ValueInfo>,
}

/// One executed line of the bird's-eye trace.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TraceLine {
    pub line: u32,
    #[serde(default)]
    pub values: Vec<ValueInfo>,
}

/// The recorded trace of a run.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TraceSnapshot {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub lines: Vec<TraceLine>,
    #[serde(default)]
    pub skipped: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_report_as_the_agent_writes_it() {
        let json = r#"{
            "version": 1,
            "kind": "runtime",
            "type": "NameError",
            "message": "name 'nme' is not defined",
            "file": "untitled.py",
            "line": 2,
            "column": 5,
            "endLine": 2,
            "endColumn": 9,
            "sourceLine": "print(nme)",
            "frames": [{"file":"untitled.py","line":2,"function":"<module>","code":"print(nme)","isUser":true}],
            "values": [],
            "locals": [],
            "details": {"name":"nme","suggestion":"name"},
            "python": "3.12.4"
        }"#;
        let report: ErrorReport = serde_json::from_str(json).expect("parses");
        assert_eq!(report.error_type, "NameError");
        assert_eq!(report.line, Some(2));
        assert_eq!(report.details.suggestion.as_deref(), Some("name"));
        assert!(report.frames[0].is_user);
    }

    #[test]
    fn a_report_without_details_still_parses() {
        let json = r#"{"kind":"runtime","type":"ValueError","message":"x","file":"a.py"}"#;
        let report: ErrorReport = serde_json::from_str(json).expect("parses");
        assert!(report.details.name.is_none());
        assert!(report.frames.is_empty());
    }
}
