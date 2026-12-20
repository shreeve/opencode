//! Apply a section's collapse state to its rows.

use std::rc::Rc;

use opencode_kit::model::SharedStr;
use opencode_kit::servers::ServerKey;
use rustc_hash::FxHashMap;

use super::{
    DateSection, DraftRow, FamilyRequest, HiddenMark, NavSession, Row, Section, SectionHeading, SessionEntry, Spec,
    Status, ViewInput,
};

pub(super) fn finish(
    item: Spec,
    drafts: Vec<DraftRow>,
    input: &ViewInput,
    requests: &FxHashMap<usize, FamilyRequest>,
    status_of: &dyn Fn(usize, &NavSession) -> Status,
    make_session_row: &dyn Fn(SessionEntry) -> Row,
) -> Section {
    // Today can't collapse: at midnight its sessions would slide into a collapsed Yesterday.
    let collapsible = item.heading.is_some() && !matches!(item.heading, Some(SectionHeading::Date(DateSection::Today)));
    // Hidden starts folded: its id in `collapsed` means it was opened.
    let collapsed = collapsible && input.collapsed.contains(&item.id) != (item.kind == super::SectionKind::Hidden);
    let selected_key = input.selected.as_deref();
    let vhdr_key = format!("nav-vhdr-{}", item.id);
    let mut unread: Vec<(ServerKey, SharedStr)> = Vec::new();
    let mut read: Vec<(ServerKey, SharedStr)> = Vec::new();
    let mut running = 0usize;
    let mut rows = Vec::with_capacity(if collapsed { 1 } else { drafts.len() + item.entries.len() });
    rows.extend(drafts.into_iter().filter(|d| !collapsed || selected_key == Some(d.draft.key.as_ref())).map(Row::Draft));

    // A collapsed section keeps only the selected row, except the Running tray, which folds away entirely.
    let keep_selected = item.kind != super::SectionKind::Working;
    let mut hidden_mark = None;
    let mut hidden_sessions = Vec::new();
    for mut e in item.entries {
        let ses = &input.sessions[e.idx];
        let st = status_of(e.idx, ses);
        match st {
            Status::Unread | Status::Failed => unread.push((ses.server.clone(), ses.id.clone())),
            Status::Idle => read.push((ses.server.clone(), ses.id.clone())),
            Status::Working => running += 1,
            Status::Approval | Status::Question => {}
        }
        if !collapsed {
            rows.push(make_session_row(e));
            continue;
        }
        if keep_selected && selected_key == Some(ses.key.as_ref()) {
            e.subagents = None;
            e.more.clear();
            rows.push(make_session_row(e));
            continue;
        }
        hidden_sessions.push((ses.server.clone(), ses.id.clone()));
        if requests.contains_key(&e.idx) {
            hidden_mark = Some(HiddenMark::Attention);
        } else if matches!(st, Status::Unread | Status::Failed) && hidden_mark != Some(HiddenMark::Attention) {
            hidden_mark = Some(HiddenMark::Unread);
        } else if st == Status::Working && hidden_mark.is_none() {
            hidden_mark = Some(HiddenMark::Working);
        }
    }
    Section {
        id: item.id, vhdr_key, kind: item.kind, heading: item.heading, collapsible, collapsed, rows, hidden_mark,
        hidden_sessions: Rc::from(hidden_sessions), unread: Rc::from(unread), read: Rc::from(read), running,
    }
}
