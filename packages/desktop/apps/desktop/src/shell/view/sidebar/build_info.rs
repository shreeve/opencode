//! Optional Dev build provenance. Only the upstream comparison changes after launch.
use super::*;
use crate::popup::{self, Item, Menu, MenuButton as _};
use serde::Deserialize;
use std::sync::{Arc, Mutex, Once, OnceLock, Weak, atomic::{AtomicU64, Ordering}};
use std::time::Duration;

const REPO: &str = "https://github.com/anomalyco/opencode";
const ANCHOR: &str = "sidebar-build-info";
const INTERVAL: Duration = Duration::from_secs(10 * 60);
// All windows run the same binary. Share one upstream snapshot and one in-flight request.
static CHECK: Mutex<Check> = Mutex::new(Check { phase: Phase::Idle, latest: None });
static VERSION: AtomicU64 = AtomicU64::new(0);
static WINDOWS: Mutex<Vec<Weak<dyn Fn() + Send + Sync>>> = Mutex::new(Vec::new());

pub(super) fn version() -> u64 {
    if option_env!("OPENCODE_RUNE_DEV_INFO").is_some() { VERSION.load(Ordering::Acquire) } else { 0 }
}

#[derive(Deserialize)]
struct Build {
    version: String,
    built: String,
    head: String,
    dirty: bool,
    base: String,
    commits: u64,
    branches: Vec<String>,
    upstream: Upstream,
}

#[derive(Deserialize)]
struct Upstream {
    dev: String,
    ahead: u64,
    behind: u64,
    production: Option<String>,
    release: Option<String>,
    checked: Option<i64>,
}

impl Upstream {
    fn distance(&self) -> String {
        match (self.ahead, self.behind) {
            (0, 0) => "Up to date with dev".into(),
            (0, 1) => "1 commit behind dev".into(),
            (0, n) => format!("{n} commits behind dev"),
            (n, 0) => format!("{n} ahead of dev"),
            (a, b) => format!("{a} ahead · {b} behind dev"),
        }
    }

    fn compare(&self, base: &str) -> String {
        if self.dev == base {
            format!("{REPO}/commit/{base}")
        } else {
            format!("{REPO}/compare/{base}...{}", self.dev)
        }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    Idle,
    Checking,
    Failed,
}

#[derive(Clone)]
struct Check {
    phase: Phase,
    latest: Option<Arc<Upstream>>,
}

enum Event {
    Request,
    Finished(Option<Arc<Upstream>>),
}

fn snapshot() -> Check {
    CHECK.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn step(event: Event) -> bool {
    let mut check = CHECK.lock().unwrap_or_else(|e| e.into_inner());
    match (check.phase, event) {
        (Phase::Idle | Phase::Failed, Event::Request) => check.phase = Phase::Checking,
        (Phase::Checking, Event::Finished(Some(data))) => {
            check.latest = Some(data);
            check.phase = Phase::Idle;
        }
        (Phase::Checking, Event::Finished(None)) => check.phase = Phase::Failed,
        _ => return false,
    }
    VERSION.fetch_add(1, Ordering::Release);
    matches!(check.phase, Phase::Checking)
}

fn fetch(base: &str) -> Option<Upstream> {
    let agent = net_trust::build_agent(net_trust::agent_config()
        .timeout_global(Some(std::time::Duration::from_secs(8))).build());
    let get = |path: &str| -> Option<serde_json::Value> {
        let url = format!("https://api.github.com/repos/anomalyco/opencode/{path}");
        let mut response = agent.get(&url).header("User-Agent", "OpenCode-Dev").call().ok()?;
        let body = net_trust::read_body_string_lossy_limited(response.body_mut(), net_trust::DEFAULT_BODY_LIMIT).ok()?;
        serde_json::from_str(&body).ok()
    };
    let sha = |value: &serde_json::Value| {
        value.as_str().filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())).map(str::to_owned)
    };
    // Reverse the comparison: GitHub returns dev's exact SHA in base_commit and
    // counts ahead/behind from the perspective of the running build's base.
    let diff = get(&format!("compare/dev...{base}?per_page=1"))?;
    let dev = sha(&diff["base_commit"]["sha"])?;
    let production = get("git/ref/heads/production").and_then(|r| sha(&r["object"]["sha"]));
    let release = get("releases/latest").and_then(|r| {
        r["tag_name"].as_str().filter(|s| s.starts_with('v') && s[1..].bytes().all(|b| b.is_ascii_digit() || b == b'.')).map(str::to_owned)
    });
    Some(Upstream {
        dev, production, release, ahead: diff["ahead_by"].as_u64()?, behind: diff["behind_by"].as_u64()?,
        checked: Some(crate::wall_ms()),
    })
}

fn build() -> Option<&'static Build> {
    static BUILD: OnceLock<Option<Build>> = OnceLock::new();
    let raw = option_env!("OPENCODE_RUNE_DEV_INFO")?;
    BUILD.get_or_init(|| serde_json::from_str(raw).ok()).as_ref()
}

fn subscribe(s: &App) {
    if let Some(wake) = s.waker.as_ref() {
        let mut windows = WINDOWS.lock().unwrap_or_else(|e| e.into_inner());
        let current = Arc::downgrade(wake);
        windows.retain(|w| w.strong_count() > 0 && !w.ptr_eq(&current));
        windows.push(current);
    }
}

pub(crate) fn start(s: &App) {
    static START: Once = Once::new();
    let Some(build) = build() else { return };
    subscribe(s);
    START.call_once(|| periodic(&build.base));
}

fn periodic(base: &'static str) {
    // Rearm independently of the network result and any overlapping manual check.
    if let Err(err) = rune::task::spawn_after("build-info-timer", INTERVAL, move || periodic(base)) {
        eprintln!("Could not schedule the next build information check: {err}");
    }
    refresh(base);
}

fn refresh(base: &'static str) {
    if !step(Event::Request) { return; }
    if rune::task::spawn("build-info", move || {
        step(Event::Finished(fetch(base).map(Arc::new)));
        let windows = WINDOWS.lock().unwrap_or_else(|e| e.into_inner()).clone();
        for wake in windows.iter().filter_map(Weak::upgrade) { wake(); }
    }).is_err() {
        step(Event::Finished(None));
    }
}

fn open(s: &mut App, tx: &mut Tx, build: &'static Build) {
    let check = snapshot();
    let info = check.latest.as_deref().unwrap_or(&build.upstream);
    let checked = info.checked.map(|ms| {
        let moment = opencode_ui::style::moment(rune::LocalTime::at(ms));
        opencode_i18n::date::format(opencode_i18n::date::Style::MonthDayTime, moment)
    });
    let mut menu = Menu::new("OpenCode Dev").above().width(294.0).gap(6.0)
        .group(format!("OpenCode Dev · v{}", build.version))
        .item(Item::new("built", format!("Built {}", build.built)).detail())
        .item(Item::new("base", "Upstream base").note(&build.base[..10]))
        .item(Item::new("copy", "Copy local commit").note(&build.head[..10]));
    if build.dirty {
        menu = menu.item(Item::new("dirty", "Includes uncommitted edits").detail());
    }
    if build.commits > 0 {
        let count = if build.commits == 1 { "1 local commit".into() } else { format!("{} local commits", build.commits) };
        menu = menu.separator().group(count);
        for branch in &build.branches {
            menu = menu.item(Item::new(format!("branch:{branch}"), branch).detail());
        }
    }
    menu = menu.separator().group(checked.map_or_else(|| "Upstream · cached at build".into(), |time| format!("Checked {time}")))
        .item(Item::new("dev", "Development").note(&info.dev[..10]));
    if let Some(prod) = &info.production {
        menu = menu.item(Item::new("prod", "Production branch").note(&prod[..10]));
    }
    let release_label = if info.checked.is_some() { "Latest release" } else { "Cached release tag" };
    menu = menu.item(Item::new("release", release_label).note(info.release.as_deref().unwrap_or("View on GitHub")))
        .separator()
        .item(Item::new("compare", info.distance()).note("GitHub ↗"))
        .item(match check.phase {
            Phase::Idle => Item::new("check", "Check for updates"),
            Phase::Checking => Item::new("checking", "Checking GitHub…").detail(),
            Phase::Failed => Item::new("check", "Check failed · Retry"),
        });
    let dev = info.dev.clone();
    let prod = info.production.clone();
    let release = info.release.clone();
    let compare = info.compare(&build.base);
    popup::open_drawn(s, menu, ANCHOR.to_owned(), tx, move |s: &mut App, picked, tx| {
        let url = match picked {
            Some("base") => format!("{REPO}/commit/{}", build.base),
            Some("dev") => format!("{REPO}/commit/{dev}"),
            Some("prod") => format!("{REPO}/commit/{}", prod.as_deref().unwrap_or("production")),
            Some("release") => release.map_or_else(|| format!("{REPO}/releases/latest"), |v| format!("{REPO}/releases/tag/{v}")),
            Some("compare") => compare,
            Some("copy") => { tx.copy(build.head.clone()); return; }
            Some("check") => {
                subscribe(s);
                return refresh(&build.base);
            }
            _ => return,
        };
        crate::open_in::open_external(tx, &url);
    });
}

pub(super) fn footer(p: &Pal) -> Option<El> {
    let build = build()?;
    let check = snapshot();
    let info = check.latest.as_deref().unwrap_or(&build.upstream);
    let mut title = format!("v{} · {}", build.version, &build.base[..10]);
    if build.commits > 0 { title.push_str(&format!(" · +{} local", build.commits)); }
    if build.dirty { title.push('*'); }
    let font = TextStyle::new(11.0, 440.0).lh(16.0);
    let line = || row().w_full().h(20.0).px(8.0).gap(4.0).center_y().radius(4.0)
        .role("button").focusable(true).focus_inset(p).hover(p.hover).hover_group();
    let detail = line().key(ANCHOR).label(format!("Build information: {title}")).help("Build information")
        .menu_button(ANCHOR, move |s: &mut App, tx: &mut Tx| open(s, tx, build))
        .child(text(title).font(font).color(p.muted).group_color(p.text).shrink().min_w(0.0).truncate())
        .child(icon(&ic::CHEVRON_DOWN, 12.0).icon_rotation(std::f32::consts::PI).color(p.icon_muted));
    let label = info.distance();
    let url = info.compare(&build.base);
    let help = match check.phase {
        Phase::Checking => "Checking GitHub… · Open previous comparison",
        Phase::Failed => "Check failed · Open previous comparison",
        Phase::Idle if info.checked.is_some() => "Open on GitHub · Checked every 10 minutes",
        Phase::Idle => "Open comparison on GitHub · cached at build",
    };
    let status = line().key("build-compare").label(format!("{label} · GitHub")).help(help)
        .on_press(move |_: &mut App, tx: &mut Tx| { crate::open_in::open_external(tx, &url); })
        .child(text(label).font(font).color(p.muted).group_color(p.text).shrink().min_w(0.0).truncate())
        .child(icon(&ic::OUTLINE_ARROW_UP_RIGHT, 12.0).color(p.icon_muted));
    Some(col().key("build-footer").w_full().mt(6.0).child(detail).child(status))
}
