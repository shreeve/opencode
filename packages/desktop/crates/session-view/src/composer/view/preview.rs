//! A read-only composer. Use the same text field, viewport, and card layout without
//! binding an editor, requesting focus, or sharing a retained input with a live prompt.
use super::*;
use opencode_kit::{client::PathAttachment, model::Attachment};

pub struct ComposerPreview<'a> {
    pub scope: &'a str,
    pub edit: &'a TextEdit,
    pub ink: Option<Color>,
    pub placeholder: String,
    pub shell: bool,
    pub border_underlay: bool,
    pub busy: bool,
    pub ready: bool,
    pub files: &'a [Attachment],
    pub paths: &'a [PathAttachment],
    pub cards: Vec<El>,
    pub items: Vec<El>,
    pub trailing: Vec<El>,
}

pub fn preview<S: ComposerHost>(s: &S, p: &Pal, spec: ComposerPreview<'_>) -> El {
    composer_build(s, p, spec.scope, Some(spec), None, build_prompt_pad, build_submit_button)
}

pub(super) fn pad(p: &Pal, spec: &ComposerPreview<'_>, prompt_font: TextStyle, fade: bool) -> El {
    let edit = spec.edit;
    let prompt = prompt_field_face(p, PromptFieldSpec {
        edit, prompt_font, min_editor_h: editor_min_h(prompt_font), shell: spec.shell,
        assistive: false, active_popup: None, active_option: None,
        placeholder: (spec.placeholder.clone(), p.faint), spellcheck: false,
    }).key(format!("{}-prompt", spec.scope)).pill_style(composer_pill_style(p, edit, spec.files, spec.paths));
    let prompt = if let Some(color) = spec.ink.filter(|_| !spec.shell) { prompt.color(color) } else { prompt };
    prompt_pad_frame(p, prompt, fade, None, edit.text.is_empty())
}
