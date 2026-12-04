//! The completion list and the parameter hint.
//!
//! Names come from the file and from Python's keywords and builtins. The
//! names inside a standard-library module, and the signatures of builtins,
//! come from the Python helper. Every answer is worked out away from the
//! interface, because the helper is a separate process.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use gpui_kit::component::input::{
    CompletionProvider, EditorState, HoverProvider, Rope, RopeExt as _,
};
use gpui_kit::*;
use lsp_types::{
    CompletionContext, CompletionItem, CompletionItemKind, CompletionResponse, CompletionTextEdit,
    CompletionTriggerKind, Hover, HoverContents, MarkupContent, MarkupKind, TextEdit,
};
use pyde_core::complete;
use pyde_core::runner::ToolsServer;
use pyde_core::syntax::{BUILTINS, KEYWORDS};

/// The fewest letters typed before the list opens by itself.
const MIN_PREFIX: usize = 2;
/// The most names one list shows.
const MAX_ITEMS: usize = 200;

/// The Python helper, once Python has been found.
#[derive(Default)]
pub struct Tools(Option<Arc<ToolsServer>>);

impl Global for Tools {}

/// Sets the helper the lists ask about modules and builtins.
pub fn set_tools(server: Option<Arc<ToolsServer>>, cx: &mut App) {
    cx.set_global(Tools(server));
}

fn tools(cx: &App) -> Option<Arc<ToolsServer>> {
    cx.try_global::<Tools>().and_then(|tools| tools.0.clone())
}

/// Gives an editor the completion list and the parameter hint.
pub fn attach(editor: &mut EditorState) {
    let lsp = editor.lsp_mut();
    lsp.completion_provider = Some(Rc::new(Completions));
    lsp.hover_provider = Some(Rc::new(ParameterHint));
}

/// Asks the helper one question, unless it is still busy with another.
///
/// The helper answers one question at a time and has no time limit. Every
/// key press asks again, so waiting in line would pile up tasks behind a slow
/// answer and starve the live check, which shares the background threads. A
/// question asked while the helper is busy gets no answer instead; the next
/// key press asks again.
fn ask(tools: &ToolsServer, request: &serde_json::Value) -> Option<serde_json::Value> {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::Acquire) {
        return None;
    }
    let answer = tools.ask(request).ok();
    BUSY.store(false, Ordering::Release);
    answer
}

/// A module's names never change while the app runs, so each is asked once.
fn members(tools: &ToolsServer, module: &str) -> Vec<String> {
    static CACHE: Mutex<BTreeMap<String, Vec<String>>> = Mutex::new(BTreeMap::new());
    let cached = CACHE
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .get(module)
        .cloned();
    if let Some(names) = cached {
        return names;
    }
    // The cache is not held while the helper works.
    let Some(answer) = ask(
        tools,
        &serde_json::json!({ "kind": "members", "module": module }),
    ) else {
        return Vec::new();
    };
    let names: Vec<String> = serde_json::from_value(answer).unwrap_or_default();
    CACHE
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .insert(module.to_string(), names.clone());
    names
}

fn kind_of(name: &str, from_module: bool) -> CompletionItemKind {
    if from_module {
        CompletionItemKind::PROPERTY
    } else if KEYWORDS.contains(&name) {
        CompletionItemKind::KEYWORD
    } else if BUILTINS.contains(&name) {
        CompletionItemKind::FUNCTION
    } else {
        CompletionItemKind::VARIABLE
    }
}

/// The names to offer at `offset`. `asked` is true when the learner asked for
/// the list; while typing, it opens only after a dot or a few letters.
fn suggestions(
    text: &Rope,
    offset: usize,
    asked: bool,
    tools: Option<&ToolsServer>,
) -> Vec<CompletionItem> {
    let source = text.to_string();
    if !complete::is_code_at(&source, offset) {
        return Vec::new();
    }
    let typing = complete::typing_at(&source, offset);
    let (names, from_module) = match &typing.object {
        Some(object) => {
            let Some(module) = complete::module_named(&source, object) else {
                return Vec::new();
            };
            let Some(tools) = tools else {
                return Vec::new();
            };
            (members(tools, &module), true)
        }
        None => {
            if !asked && typing.prefix.chars().count() < MIN_PREFIX {
                return Vec::new();
            }
            (complete::words(&source), false)
        }
    };
    let wanted = typing.prefix.to_lowercase();
    let range = lsp_types::Range {
        start: text.offset_to_position(typing.start),
        end: text.offset_to_position(offset),
    };
    names
        .into_iter()
        .filter(|name| *name != typing.prefix && name.to_lowercase().starts_with(&wanted))
        .take(MAX_ITEMS)
        .map(|name| CompletionItem {
            label: name.clone(),
            kind: Some(kind_of(&name, from_module)),
            text_edit: Some(CompletionTextEdit::Edit(TextEdit {
                range,
                new_text: name,
            })),
            ..CompletionItem::default()
        })
        .collect()
}

struct Completions;

impl CompletionProvider for Completions {
    fn completions(
        &self,
        text: &Rope,
        offset: usize,
        trigger: CompletionContext,
        _: &mut Window,
        cx: &mut App,
    ) -> Task<Result<CompletionResponse>> {
        let text = text.clone();
        let asked = trigger.trigger_kind == CompletionTriggerKind::INVOKED;
        let tools = tools(cx);
        cx.background_spawn(async move {
            let items = suggestions(&text, offset, asked, tools.as_deref());
            Ok(CompletionResponse::Array(items))
        })
    }

    fn is_completion_trigger(&self, _: usize, new_text: &str, _: &mut App) -> bool {
        new_text == "."
            || (!new_text.is_empty()
                && new_text
                    .chars()
                    .all(|character| character == '_' || character.is_alphanumeric()))
    }
}

/// The signature to show for the call at `offset`, as a Markdown code block.
fn hint(source: &str, offset: usize, tools: Option<&ToolsServer>) -> Option<String> {
    if !complete::is_code_at(source, offset) {
        return None;
    }
    let call = complete::hint_call(source, offset)?;
    let signature = complete::signature_in_file(source, &call.name).or_else(|| {
        let builtin = !call.name.contains('.') && BUILTINS.contains(&call.name.as_str());
        let tools = tools.filter(|_| builtin)?;
        let answer = ask(
            tools,
            &serde_json::json!({ "kind": "signature", "name": call.name }),
        )?;
        Some(format!("{}{}", call.name, answer.as_str()?))
    })?;
    Some(format!("```python\n{signature}\n```"))
}

struct ParameterHint;

impl HoverProvider for ParameterHint {
    fn hover(
        &self,
        text: &Rope,
        offset: usize,
        _: &mut Window,
        cx: &mut App,
    ) -> Task<Result<Option<Hover>>> {
        let source = text.to_string();
        let tools = tools(cx);
        cx.background_spawn(async move {
            Ok(hint(&source, offset, tools.as_deref()).map(|value| Hover {
                contents: HoverContents::Markup(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value,
                }),
                range: None,
            }))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` brings GPUI's own `test` macro; these are plain tests.
    use core::prelude::v1::test;

    fn labels(source: &str, asked: bool) -> Vec<String> {
        let text = Rope::from(source);
        suggestions(&text, source.len(), asked, None)
            .into_iter()
            .map(|item| item.label)
            .collect()
    }

    #[test]
    fn typing_two_letters_opens_the_list() {
        let found = labels("total = 1\nprint(to", false);
        assert!(found.contains(&"total".to_string()), "{found:?}");
        assert!(labels("total = 1\nt", false).is_empty());
        assert!(!labels("total = 1\nt", true).is_empty());
    }

    #[test]
    fn the_list_replaces_only_the_word_being_typed() {
        let text = Rope::from("x = pri");
        let items = suggestions(&text, 7, false, None);
        let print = items.iter().find(|item| item.label == "print").unwrap();
        let Some(CompletionTextEdit::Edit(edit)) = &print.text_edit else {
            panic!("a replacing edit");
        };
        assert_eq!(edit.range.start.character, 4);
        assert_eq!(edit.range.end.character, 7);
    }

    #[test]
    fn comments_and_strings_get_no_list() {
        assert!(labels("# pri", true).is_empty());
        assert!(labels("x = 'pri", true).is_empty());
    }

    #[test]
    fn a_function_in_the_file_shows_its_signature() {
        let source = "def area(w, h=1):\n    return w * h\narea(";
        let shown = hint(source, source.len(), None).unwrap();
        assert!(shown.contains("area(w, h=1)"), "{shown}");
        assert_eq!(hint("x = 1", 2, None), None);
    }
}
