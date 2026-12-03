//! Event mode end to end (Plan 2d Task 10): a whole event on the case
//! fixtures, in process, with 12 tables and 40 learners, each on their
//! own session.
//!
//! A seeded script plays every table: 1–4 members; the clues in the play
//! scope (lesson 1 of `01-the-case` included, P5) answered from each
//! lesson's **solution** files, read at test time, so no answer is
//! written here; 0–4 wrong answers first (some blank), the hint asked for
//! after each; 0–4 failed accusations before the pass; the debrief after
//! the reveal. The facilitator adds a latecomer, moves a member, gives a
//! prize and cancels another, pauses (submissions are refused), reveals
//! and closes.
//!
//! Asserted: each table's total, wrong answers and solve places equal an
//! independent tally from the script's own record (the Task 5 rules and
//! both bonus modes of Task 5b); the hint opens exactly when the script's
//! own count of non-blank wrong answers reaches N; no member response
//! before the reveal holds the reveal's words; no member's own progress
//! moves during the event; after the close nothing lands under a table.
//!
//! Measured and printed (not asserted): check latency (p50, p95), refused
//! and retried checks, and the cost of the member screens' 3 s polls.
//!
//! Runs: case 0 and case 1, `02-without-sql`, assigned and self-select,
//! first and fastest. With the sandbox (`--features sandbox`), the same
//! with `01-the-case` as the play chapter, on the shared test sandbox:
//! a smaller default, and the full 12 tables with `EVENT_E2E_FULL=1`.
//! `EVENT_E2E_SEED=<n>` replays a seed. The case modules are read in
//! place and never changed (`case_fixtures_untouched`).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{Clock, User};
use trainer::check::CheckSpec;
use trainer::module::{Lesson, Module, WorkArea};

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

#[path = "support/events.rs"]
mod events;
use events::{module, repo, Ev, Server, LAN, LAN_ORIGIN};

const PAUSED: &str = "Paused by the facilitator";
const CASE_CLOSED: &str = "The case is closed";
const GATED_CHAPTER: &str = "03-case-closed";

// ------------------------------------------------------------ the plan

/// One simulated event.
#[derive(Clone, Copy)]
struct Plan {
    case: &'static str,
    play: &'static str,
    tables: usize,
    learners: usize,
    self_select: bool,
    fastest: bool,
    seed: u64,
    sandbox: bool,
    /// A test event (Plan 2d.1): no member response, before or after the
    /// reveal, carries a score, a rank or the board.
    test: bool,
}

/// The Task 5 points (the plan's rules table), written out so the tally
/// doesn't read them from the code it checks.
const CLUE: i64 = 100;
const CLUE_BONUS: [i64; 3] = [50, 30, 20];
const ACCUSATION: i64 = 300;
const ACCUSATION_BONUS: [i64; 3] = [300, 200, 100];
const OPTIONAL_GOAL: i64 = 50;
const DEBRIEF: i64 = 150;

// --------------------------------------------------------------- seeded

/// SplitMix64: small, seeded, the same on every machine.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// `lo..=hi`.
    fn range(&mut self, lo: u64, hi: u64) -> u64 {
        lo + self.next() % (hi - lo + 1)
    }

    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[self.next() as usize % xs.len()]
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.range(1, 100) <= percent
    }

    fn shuffle<T>(&mut self, xs: &mut [T]) {
        for i in (1..xs.len()).rev() {
            let j = self.range(0, i as u64) as usize;
            xs.swap(i, j);
        }
    }
}

fn seed_or(default: u64) -> u64 {
    std::env::var("EVENT_E2E_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

// ------------------------------------------------------------- lessons

/// How a lesson is answered, read from the module and its solutions.
#[derive(Clone)]
enum Work {
    /// An `answer` box: the solution's `answer.txt`.
    Answer(String),
    /// `answers` boxes: the solution's `answers.toml`, and the first
    /// required box (the one a wrong try spoils).
    Answers(Vec<String>, usize),
    /// Editor files: (name, solution, starter) for each editable file.
    Editor(Vec<(String, String, String)>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role {
    Clue,
    Accusation,
    Debrief,
}

#[derive(Clone)]
struct L {
    key: String,
    role: Role,
    work: Work,
    /// Stretch goals in the accusation's check (each met by the solution).
    optional: i64,
}

fn solution_path(m: &Module, l: &Lesson, file: &str) -> PathBuf {
    m.root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(&l.lesson_dir)
        .join(file)
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn work_of(m: &Module, l: &Lesson) -> Work {
    match (&l.work_area, &l.check) {
        (WorkArea::Answer, CheckSpec::Answers { items }) => {
            let answers = trainer::check::answer::parse_answers_file(&read(&solution_path(
                m,
                l,
                "answers.toml",
            )))
            .unwrap();
            let first = items.iter().position(|i| !i.optional).unwrap();
            Work::Answers(answers, first)
        }
        (WorkArea::Answer, _) => {
            Work::Answer(read(&solution_path(m, l, "answer.txt")).trim().to_string())
        }
        _ => Work::Editor(
            l.editable
                .iter()
                .map(|f| {
                    (
                        f.clone(),
                        read(&solution_path(m, l, f)),
                        read(&l.dir.join(f)),
                    )
                })
                .collect(),
        ),
    }
}

fn optional_goals(l: &Lesson) -> i64 {
    match &l.check {
        CheckSpec::Answers { items } => items.iter().filter(|i| i.optional).count() as i64,
        CheckSpec::Criteria { items } => items.iter().filter(|i| i.optional).count() as i64,
        _ => 0,
    }
}

/// The play scope, worked out here from the module (P5): the play
/// chapter's lessons, then those they build on outside the gated chapter,
/// in module order; then the gated lessons.
fn lessons(m: &Module, play: &str) -> Vec<L> {
    let built_on: Vec<&str> = m
        .lessons()
        .filter(|l| l.chapter_dir == play)
        .flat_map(|l| l.builds_on.iter().map(String::as_str))
        .collect();
    let mut out = Vec::new();
    for l in m.lessons() {
        let in_play = l.chapter_dir == play
            || (built_on.contains(&l.key.as_str()) && l.chapter_dir != GATED_CHAPTER);
        let role = if in_play {
            if l.chapter_dir == play && l.project {
                Role::Accusation
            } else {
                Role::Clue
            }
        } else if l.chapter_dir == GATED_CHAPTER {
            Role::Debrief
        } else {
            continue;
        };
        out.push(L {
            key: l.key.clone(),
            role,
            work: work_of(m, l),
            optional: if role == Role::Accusation {
                optional_goals(l)
            } else {
                0
            },
        });
    }
    // Play first, then the debrief (module order within each).
    out.sort_by_key(|l| l.role == Role::Debrief);
    assert_eq!(
        out.iter().filter(|l| l.role == Role::Accusation).count(),
        1,
        "one accusation"
    );
    out
}

/// Plain words (letters and digits only, at most six) from `text`: they
/// read the same in markdown, HTML and JSON.
fn plain_words(text: &str) -> String {
    let mut best: Vec<&str> = Vec::new();
    let mut run: Vec<&str> = Vec::new();
    for w in text.split_whitespace() {
        if w.chars().all(|c| c.is_ascii_alphanumeric()) {
            run.push(w);
            if run.len() > best.len() {
                best = run.clone();
            }
        } else {
            run.clear();
        }
    }
    assert!(best.len() >= 3, "no plain words in {text:?}");
    best.truncate(6);
    best.join(" ")
}

/// Words of the gated lesson's `## The reveal`, read at test time.
fn reveal_probe(m: &Module) -> String {
    let l = m
        .lessons()
        .find(|l| l.chapter_dir == GATED_CHAPTER)
        .expect("a gated lesson");
    let body = &l.body_md;
    let start = body.find("## The reveal").expect("a reveal section");
    let section = &body[start + "## The reveal".len()..];
    plain_words(&section[..section.find("\n## ").unwrap_or(section.len())])
}

// ------------------------------------------------------------ requests

struct Resp {
    status: StatusCode,
    body: Value,
    retry_after: Option<i64>,
    took: Duration,
}

/// One request, timed in process (the server's own time).
async fn call(
    app: Router,
    cookie: String,
    method: Method,
    path: String,
    body: Option<Value>,
) -> Resp {
    let req = Request::builder()
        .method(method)
        .uri(&path)
        .header("host", LAN)
        .header("origin", LAN_ORIGIN)
        .header("cookie", cookie);
    let req = match body {
        Some(b) => req
            .header("content-type", "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let started = Instant::now();
    let res = app.oneshot(req).await.unwrap();
    let status = res.status();
    let retry_after = res
        .headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let took = started.elapsed();
    Resp {
        status,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        retry_after,
        took,
    }
}

fn lesson_path(case: &str, key: &str) -> String {
    format!("/api/lessons/{case}/{key}")
}

/// A wrong answer: plain words and letters from q to z, so no digit,
/// date or day name the case's patterns accept can appear in it.
fn wrong_text(n: usize) -> String {
    let tag: String = n
        .to_string()
        .bytes()
        .map(|d| char::from(b'q' + (d - b'0')))
        .collect();
    format!("wrong guess {tag}")
}

/// The requests one try sends: an editor's files first, then the check.
fn check_requests(
    case: &str,
    l: &L,
    right: bool,
    blank: bool,
    n: usize,
) -> Vec<(Method, String, Option<Value>)> {
    let base = lesson_path(case, &l.key);
    let check = format!("{base}/check");
    match &l.work {
        Work::Answer(a) => {
            let answer = if right {
                a.clone()
            } else if blank {
                ["", "  "][n % 2].to_string()
            } else {
                wrong_text(n)
            };
            vec![(Method::POST, check, Some(json!({ "answer": answer })))]
        }
        Work::Answers(answers, first) => {
            let mut answers = answers.clone();
            if blank {
                answers.iter_mut().for_each(|a| a.clear());
            } else if !right {
                answers[*first] = wrong_text(n);
            }
            vec![(Method::POST, check, Some(json!({ "answers": answers })))]
        }
        Work::Editor(files) => {
            let mut out: Vec<_> = files
                .iter()
                .map(|(name, solution, starter)| {
                    let content = if right {
                        solution.clone()
                    } else if blank {
                        starter.clone()
                    } else {
                        format!("SELECT '{}';\n", wrong_text(n))
                    };
                    (
                        Method::PUT,
                        format!("{base}/files/{name}"),
                        Some(json!({ "content": content })),
                    )
                })
                .collect();
            out.push((Method::POST, check, None));
            out
        }
    }
}

// -------------------------------------------------------------- script

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Wrong { blank: bool },
    Hint,
    Pass,
}

#[derive(Clone, Copy, Debug)]
struct Step {
    lesson: usize,
    kind: Kind,
    /// Seconds after the previous step.
    gap: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Play,
    WaitReveal,
    Debrief,
    Done,
}

/// What the script itself recorded for a table: the tally's input.
#[derive(Default)]
struct Record {
    /// Non-blank wrong answers per lesson (the hint rule's count).
    wrong: HashMap<usize, usize>,
    /// Passes: lesson, server second, global order of execution.
    passes: Vec<(usize, i64, u64)>,
}

struct Table {
    team: String,
    learner_id: String,
    play: Vec<Step>,
    debrief: Vec<Step>,
    cur: usize,
    phase: Phase,
    next_at: i64,
    members: Vec<usize>,
    record: Record,
}

impl Table {
    fn steps(&self) -> &[Step] {
        match self.phase {
            Phase::Debrief => &self.debrief,
            _ => &self.play,
        }
    }

    fn step(&self) -> Option<Step> {
        match self.phase {
            Phase::Play | Phase::Debrief => self.steps().get(self.cur).copied(),
            _ => None,
        }
    }
}

/// 0–4 tries before the pass, a hint asked for after each, some blank.
fn lesson_steps(rng: &mut Rng, lesson: usize, out: &mut Vec<Step>) {
    let gap = |rng: &mut Rng| rng.range(1, 18) as i64 * 10;
    for _ in 0..rng.range(0, 4) {
        let blank = rng.chance(25);
        out.push(Step {
            lesson,
            kind: Kind::Wrong { blank },
            gap: gap(rng),
        });
        out.push(Step {
            lesson,
            kind: Kind::Hint,
            gap: rng.range(0, 3) as i64 * 10,
        });
    }
    out.push(Step {
        lesson,
        kind: Kind::Pass,
        gap: gap(rng),
    });
}

/// One table's step as sent: the table, the member, the requests, and
/// a pass's order among the solves.
type Planned = (
    usize,
    usize,
    Vec<(Method, String, Option<Value>)>,
    Option<u64>,
);
/// A solve as the bonus mode ranks it: `(key, order)`, then the table.
type Ranked = ((i64, u64), usize);

// ------------------------------------------------------------ measures

#[derive(Default)]
struct Measures {
    check_ms: Vec<f64>,
    /// The most checks run at once.
    widest: usize,
    refused_paused: usize,
    refused_busy: usize,
    refused_quota: usize,
    retried: usize,
    status_ms: Vec<f64>,
    lesson_ms: Vec<f64>,
    module_ms: Vec<f64>,
    board_ms: Vec<f64>,
    requests: usize,
}

fn pct(xs: &[f64], p: f64) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    let mut v = xs.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() as f64 - 1.0) * p).round() as usize]
}

fn mean(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        0.0
    } else {
        xs.iter().sum::<f64>() / xs.len() as f64
    }
}

// ----------------------------------------------------------- the event

struct Sim {
    s: Server,
    m: Module,
    plan: Plan,
    lessons: Vec<L>,
    rng: Rng,
    ev: Ev,
    users: Vec<User>,
    cookies: Vec<String>,
    tables: Vec<Table>,
    /// Unix seconds the event first ran.
    start: i64,
    pause: Option<(i64, i64)>,
    revealed_at: Option<i64>,
    closed_at: Option<i64>,
    order: u64,
    probe: String,
    hint_after: usize,
    has_hint: HashMap<usize, bool>,
    awarded: HashMap<usize, i64>,
    measures: Measures,
}

impl Sim {
    fn now(&self) -> i64 {
        trainer::accounts::unix_seconds(self.s.clock.now())
    }

    fn advance_to(&self, at: i64) {
        let now = self.now();
        if at > now {
            self.s.clock.advance(Duration::from_secs((at - now) as u64));
        }
    }

    fn paused_now(&self) -> bool {
        matches!(self.pause, Some((p0, p1)) if self.now() >= p0 && self.now() < p1)
    }

    /// A member response before the reveal must not hold the reveal; in
    /// a test event no member response ever holds a score, a rank or the
    /// board.
    fn scan(&self, what: &str, body: &Value) {
        if self.revealed_at.is_none() {
            assert!(
                !body.to_string().contains(&self.probe),
                "seed {}: {what} shows the reveal before it",
                self.plan.seed
            );
        }
        if self.plan.test {
            assert_no_board(what, body);
        }
    }

    async fn member(
        &mut self,
        who: usize,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Resp {
        let r = call(
            self.s.app.clone(),
            self.cookies[who].clone(),
            method,
            path.to_string(),
            body,
        )
        .await;
        self.measures.requests += 1;
        self.scan(path, &r.body);
        r
    }

    fn team_events(&self, t: usize) -> usize {
        self.s.events_by_id(&self.tables[t].learner_id).len()
    }

    async fn setup(plan: Plan) -> Sim {
        let m = module(&format!("modules/{}", plan.case));
        let lessons = lessons(&m, plan.play);
        let probe = reveal_probe(&m);
        let mut rng = Rng(plan.seed);
        let s = Server::with_modules(vec![m.clone()], |_st| {
            #[cfg(feature = "sandbox")]
            if plan.sandbox {
                _st.sandbox = Some(events::shared_sandbox());
            }
        });
        let users: Vec<User> = (0..plan.learners)
            .map(|i| s.learner(&format!("learner{i:02}")))
            .collect();
        let cookies: Vec<String> = users.iter().map(|u| s.cookie(u)).collect();
        let hint_after = rng.range(1, 3) as usize;
        let ev = s
            .event(
                plan.case,
                plan.tables,
                json!({
                    "play_chapters": [plan.play],
                    "gated_chapters": [GATED_CHAPTER],
                    "team_mode": if plan.self_select { "self_select" } else { "assigned" },
                    "bonus_mode": if plan.fastest { "fastest" } else { "first" },
                    "hint_unlock_after": hint_after,
                    "test": plan.test,
                }),
            )
            .await;
        // The points the tally uses are the event's.
        let (_, detail) = s
            .fac(
                Method::GET,
                &format!("/api/facilitator/events/{}", ev.id),
                None,
            )
            .await;
        assert_eq!(
            detail["settings"]["points"],
            json!({"clue": CLUE, "clue_bonus": CLUE_BONUS, "accusation": ACCUSATION,
                   "accusation_bonus": ACCUSATION_BONUS, "optional_goal": OPTIONAL_GOAL,
                   "debrief": DEBRIEF}),
            "{detail}"
        );

        // Table sizes 1–4, one learner kept back as the latecomer.
        let seated = plan.learners - 1;
        let mut sizes = vec![4usize; plan.tables];
        assert!(seated <= 4 * plan.tables && seated >= plan.tables);
        while sizes.iter().sum::<usize>() > seated {
            let i = rng.range(0, plan.tables as u64 - 1) as usize;
            if sizes[i] > 1 {
                sizes[i] -= 1;
            }
        }
        let mut order: Vec<usize> = (0..seated).collect();
        rng.shuffle(&mut order);
        let mut next = order.into_iter();
        let mut tables = Vec::new();
        for (i, size) in sizes.iter().enumerate() {
            let mut play = Vec::new();
            let mut clues: Vec<usize> = (0..lessons.len())
                .filter(|&j| lessons[j].role == Role::Clue)
                .collect();
            rng.shuffle(&mut clues);
            for j in clues {
                lesson_steps(&mut rng, j, &mut play);
            }
            let acc = lessons
                .iter()
                .position(|l| l.role == Role::Accusation)
                .unwrap();
            lesson_steps(&mut rng, acc, &mut play);
            let mut debrief = Vec::new();
            for j in (0..lessons.len()).filter(|&j| lessons[j].role == Role::Debrief) {
                lesson_steps(&mut rng, j, &mut debrief);
            }
            tables.push(Table {
                team: ev.teams[i].clone(),
                learner_id: ev.team_learner(i),
                play,
                debrief,
                cur: 0,
                phase: Phase::Play,
                next_at: 0,
                members: (0..*size).map(|_| next.next().unwrap()).collect(),
                record: Record::default(),
            });
        }
        Sim {
            s,
            m,
            plan,
            lessons,
            rng,
            ev,
            users,
            cookies,
            tables,
            start: 0,
            pause: None,
            revealed_at: None,
            closed_at: None,
            order: 0,
            probe,
            hint_after,
            has_hint: HashMap::new(),
            awarded: HashMap::new(),
            measures: Measures::default(),
        }
    }

    /// Seats everyone: the facilitator in an assigned event; in a
    /// self-select one, each member picks, and a few switch in the lobby.
    async fn seat(&mut self) {
        if !self.plan.self_select {
            for t in 0..self.tables.len() {
                let users: Vec<&User> = self.tables[t]
                    .members
                    .iter()
                    .map(|&u| &self.users[u])
                    .collect();
                self.s.seat_at(&self.ev, &users, t).await;
            }
            self.s.go(&self.ev, "lobby").await;
            return;
        }
        let everyone: Vec<&str> = self
            .tables
            .iter()
            .flat_map(|t| t.members.iter().map(|&u| self.users[u].id.as_str()))
            .collect();
        self.s.add(&self.ev, json!({ "user_ids": everyone })).await;
        self.s.go(&self.ev, "lobby").await;
        let switchers: Vec<usize> = (0..3)
            .map(|_| self.rng.range(0, self.tables.len() as u64 - 1) as usize)
            .collect();
        for t in 0..self.tables.len() {
            for k in 0..self.tables[t].members.len() {
                let u = self.tables[t].members[k];
                let mut picks = vec![t];
                if switchers.contains(&t) && k == 0 {
                    picks.insert(0, (t + 1) % self.tables.len());
                }
                for pick in picks {
                    let team = self.tables[pick].team.clone();
                    let r = self
                        .member(
                            u,
                            Method::POST,
                            "/api/event/team",
                            Some(json!({ "team": team })),
                        )
                        .await;
                    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
                    assert_eq!(r.body["team"]["id"], json!(team));
                }
            }
        }
    }

    fn random_member(&mut self, t: usize) -> usize {
        let ms = self.tables[t].members.clone();
        self.rng.pick(&ms)
    }

    /// Runs the current step of each table in `due` at the current second,
    /// all at once, as tables press Check together; only passes of the same
    /// lesson go one after another, in table order, so the order of solves
    /// in one second (broken by `seq`) is known to the tally.
    async fn run_steps(&mut self, due: Vec<usize>) {
        let now = self.now();
        // Each group: (table, member, requests, pass order), run in turn.
        let mut groups: Vec<Vec<Planned>> = Vec::new();
        let mut by_lesson: HashMap<usize, usize> = HashMap::new();
        let checks = due
            .iter()
            .filter(|&&t| self.tables[t].step().unwrap().kind != Kind::Hint)
            .count();
        self.measures.widest = self.measures.widest.max(checks);
        for t in due {
            let step = self.tables[t].step().unwrap();
            let who = self.random_member(t);
            let reqs = self.requests_for(t, step);
            if step.kind == Kind::Pass {
                self.order += 1;
                let g = *by_lesson.entry(step.lesson).or_insert_with(|| {
                    groups.push(Vec::new());
                    groups.len() - 1
                });
                groups[g].push((t, who, reqs, Some(self.order)));
            } else {
                groups.push(vec![(t, who, reqs, None)]);
            }
        }
        let mut handles = Vec::new();
        for group in groups {
            let app = self.s.app.clone();
            let cookies = self.cookies.clone();
            handles.push(tokio::spawn(async move {
                let mut out = Vec::new();
                for (t, who, reqs, order) in group {
                    let mut rs = Vec::new();
                    for (method, path, body) in reqs {
                        let r = call(app.clone(), cookies[who].clone(), method, path, body).await;
                        let stop = !r.status.is_success();
                        rs.push(r);
                        if stop {
                            break;
                        }
                    }
                    out.push((t, rs, order));
                }
                out
            }));
        }
        let mut done = Vec::new();
        for h in handles {
            done.extend(h.await.unwrap());
        }
        done.sort_by_key(|(t, ..)| *t);
        for (t, rs, order) in done {
            self.settle(t, now, rs, order).await;
        }
    }

    fn requests_for(&mut self, t: usize, step: Step) -> Vec<(Method, String, Option<Value>)> {
        let l = &self.lessons[step.lesson];
        match step.kind {
            Kind::Hint => vec![(
                Method::POST,
                format!("{}/hint", lesson_path(self.plan.case, &l.key)),
                None,
            )],
            Kind::Wrong { blank } => {
                let n = self.tables[t].cur;
                check_requests(self.plan.case, l, false, blank, n)
            }
            Kind::Pass => check_requests(self.plan.case, l, true, false, 0),
        }
    }

    /// Records a step's answers, or schedules its retry when refused.
    async fn settle(&mut self, t: usize, now: i64, rs: Vec<Resp>, order: Option<u64>) {
        let step = self.tables[t].step().unwrap();
        let seed = self.plan.seed;
        let key = self.lessons[step.lesson].key.clone();
        for r in &rs {
            self.measures.requests += 1;
            self.scan(&key, &r.body);
        }
        let last = rs.last().unwrap();
        if step.kind != Kind::Hint {
            self.measures
                .check_ms
                .push(last.took.as_secs_f64() * 1000.0);
        }

        // Refusals: nothing is recorded; the table screen tries again.
        let refused = match last.status {
            StatusCode::LOCKED if last.body["error"] == PAUSED => {
                assert!(self.paused_now(), "seed {seed}: paused while running");
                self.measures.refused_paused += 1;
                Some(self.pause.unwrap().1 + self.rng.range(0, 1) as i64 * 3)
            }
            StatusCode::SERVICE_UNAVAILABLE => {
                self.measures.refused_busy += 1;
                Some(now + last.retry_after.unwrap_or(5).max(1))
            }
            StatusCode::TOO_MANY_REQUESTS => {
                self.measures.refused_quota += 1;
                Some(now + last.retry_after.unwrap_or(3).max(1))
            }
            _ => None,
        };
        assert!(
            !self.paused_now() || refused.is_some(),
            "seed {seed}: {key} {:?} went through during the pause: {} {}",
            step.kind,
            last.status,
            last.body
        );
        if let Some(at) = refused {
            self.tables[t].next_at = at;
            self.measures.retried += 1;
            return;
        }
        let rec = &mut self.tables[t].record;
        match step.kind {
            Kind::Wrong { blank } => {
                assert_eq!(
                    last.status,
                    StatusCode::OK,
                    "seed {seed}: {key}: {}",
                    last.body
                );
                assert_eq!(
                    last.body["passed"], false,
                    "seed {seed}: {key}: {}",
                    last.body
                );
                if !blank {
                    *rec.wrong.entry(step.lesson).or_default() += 1;
                }
            }
            Kind::Pass => {
                assert_eq!(
                    last.status,
                    StatusCode::OK,
                    "seed {seed}: {key}: {}",
                    last.body
                );
                assert_eq!(
                    last.body["passed"], true,
                    "seed {seed}: the solution of {key} didn't pass: {}",
                    last.body
                );
                let l = &self.lessons[step.lesson];
                if l.role == Role::Accusation {
                    assert_eq!(
                        last.body["optional_met"].as_i64(),
                        Some(l.optional),
                        "seed {seed}: the solution meets every stretch goal: {}",
                        last.body
                    );
                }
                rec.passes.push((step.lesson, now, order.unwrap()));
            }
            Kind::Hint => {
                let wrong = rec.wrong.get(&step.lesson).copied().unwrap_or(0);
                let exists = match self.has_hint.get(&step.lesson) {
                    Some(e) => *e,
                    None => {
                        let who = self.tables[t].members[0];
                        let path = lesson_path(self.plan.case, &key);
                        let r = self.member(who, Method::GET, &path, None).await;
                        let e = r.body["hint"]["exists"] == true;
                        self.has_hint.insert(step.lesson, e);
                        e
                    }
                };
                if exists {
                    let open = wrong >= self.hint_after;
                    if open {
                        assert_eq!(
                            last.status,
                            StatusCode::OK,
                            "seed {seed}: {key} after {wrong} wrong: {}",
                            last.body
                        );
                        assert!(last.body["hint_html"].is_string(), "{}", last.body);
                    } else {
                        assert_eq!(
                            last.status,
                            StatusCode::LOCKED,
                            "seed {seed}: {key} after {wrong} wrong: {}",
                            last.body
                        );
                        let msg = last.body["error"].as_str().unwrap();
                        assert!(
                            msg.ends_with(&format!("({wrong} so far)")),
                            "seed {seed}: {key}: the server counts otherwise: {msg}"
                        );
                    }
                }
            }
        }
        // On to the next step.
        let tb = &mut self.tables[t];
        tb.cur += 1;
        if tb.cur >= tb.steps().len() {
            tb.cur = 0;
            tb.phase = match tb.phase {
                Phase::Play => Phase::WaitReveal,
                _ => Phase::Done,
            };
            tb.next_at = i64::MAX;
        } else {
            tb.next_at = now + tb.steps()[tb.cur].gap.max(0);
        }
    }

    /// One round of the member screens' 3 s polls, timed: each seated
    /// member's status and the lesson (or module) they're on, and the
    /// facilitator's board with its token.
    async fn poll_round(&mut self, token: &mut Option<String>) {
        for t in 0..self.tables.len() {
            let lesson = match self.tables[t].step() {
                Some(s) => s.lesson,
                None => self.lessons.len() - 1,
            };
            let key = self.lessons[lesson].key.clone();
            for k in 0..self.tables[t].members.len() {
                let u = self.tables[t].members[k];
                let r = self.member(u, Method::GET, "/api/event/status", None).await;
                assert_eq!(r.status, StatusCode::OK, "{}", r.body);
                self.measures.status_ms.push(r.took.as_secs_f64() * 1000.0);
                let r = self
                    .member(u, Method::GET, &lesson_path(self.plan.case, &key), None)
                    .await;
                assert_eq!(r.status, StatusCode::OK, "{}", r.body);
                self.measures.lesson_ms.push(r.took.as_secs_f64() * 1000.0);
                if k == 0 {
                    let r = self
                        .member(
                            u,
                            Method::GET,
                            &format!("/api/modules/{}", self.plan.case),
                            None,
                        )
                        .await;
                    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
                    self.measures.module_ms.push(r.took.as_secs_f64() * 1000.0);
                }
            }
        }
        let path = match token {
            Some(tk) => format!("/api/facilitator/events/{}/board?since={tk}", self.ev.id),
            None => format!("/api/facilitator/events/{}/board", self.ev.id),
        };
        let r = call(
            self.s.app.clone(),
            self.s.fay_cookie.clone(),
            Method::GET,
            path,
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
        if let Some(tk) = r.body["token"].as_str() {
            *token = Some(tk.to_string());
        }
        self.measures.board_ms.push(r.took.as_secs_f64() * 1000.0);
    }

    async fn award(&mut self, t: usize, points: i64, label: &str) -> i64 {
        let (status, body) = self
            .s
            .fac(
                Method::POST,
                &format!("/api/facilitator/events/{}/awards", self.ev.id),
                Some(json!({"team": self.tables[t].team, "points": points, "label": label})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        body["award"].as_i64().unwrap()
    }

    /// The whole event, from seating to the close.
    async fn run(&mut self) {
        let seed = self.plan.seed;
        self.seat().await;
        self.s.go(&self.ev, "running").await;
        self.start = self.now();
        let s0 = self.start;
        for t in &mut self.tables {
            t.next_at = s0 + 10;
        }
        let late_at = s0 + 300;
        let move_at = s0 + 600;
        let award_at = s0 + 700;
        let (pause_at, resume_at) = (s0 + 900, s0 + 1140);
        let mut late_done = false;
        let mut move_done = false;
        let mut award_done = false;
        let mut paused = false;
        let mut resumed = false;
        let mut next_poll = s0 + 5;
        let mut token = None;
        loop {
            let due_table = self
                .tables
                .iter()
                .map(|t| t.next_at)
                .min()
                .unwrap_or(i64::MAX);
            let mut marks = vec![due_table, next_poll];
            for (done, at) in [
                (late_done, late_at),
                (move_done, move_at),
                (award_done, award_at),
                (paused, pause_at),
                (resumed, resume_at),
            ] {
                if !done {
                    marks.push(at);
                }
            }
            let all_waiting = self
                .tables
                .iter()
                .all(|t| matches!(t.phase, Phase::WaitReveal | Phase::Done));
            if all_waiting && self.revealed_at.is_none() && resumed {
                // Every table has accused: the reveal, after a moment.
                let at = self.now() + 30;
                self.advance_to(at);
                self.reveal().await;
                continue;
            }
            if self.tables.iter().all(|t| t.phase == Phase::Done) && self.revealed_at.is_some() {
                break;
            }
            let at = *marks.iter().min().unwrap();
            assert!(at < s0 + 6 * 3600, "seed {seed}: the event never ended");
            self.advance_to(at);
            let now = self.now();
            if !late_done && now >= late_at {
                late_done = true;
                self.latecomer().await;
            }
            if !move_done && now >= move_at {
                move_done = true;
                self.move_member().await;
            }
            if !award_done && now >= award_at {
                award_done = true;
                let a = self.rng.range(0, self.tables.len() as u64 - 1) as usize;
                let b = (a + 1 + self.rng.range(0, self.tables.len() as u64 - 2) as usize)
                    % self.tables.len();
                self.award(a, 75, "Clear thinking").await;
                *self.awarded.entry(a).or_default() += 75;
                let gone = self.award(b, 40, "Tidy desk").await;
                let (status, body) = self
                    .s
                    .fac(
                        Method::POST,
                        &format!("/api/facilitator/events/{}/awards/{gone}/void", self.ev.id),
                        None,
                    )
                    .await;
                assert_eq!(status, StatusCode::OK, "{body}");
            }
            if !paused && now >= pause_at {
                paused = true;
                self.s.go(&self.ev, "paused").await;
                self.pause = Some((now, resume_at));
            }
            if paused && !resumed && now >= resume_at {
                resumed = true;
                self.s.go(&self.ev, "running").await;
                self.pause = Some((self.pause.unwrap().0, now));
            }
            if now >= next_poll {
                self.poll_round(&mut token).await;
                next_poll = now + 300;
            }
            let due: Vec<usize> = (0..self.tables.len())
                .filter(|&t| self.tables[t].next_at <= now && self.tables[t].step().is_some())
                .collect();
            if !due.is_empty() {
                self.run_steps(due).await;
            }
        }
        self.close().await;
    }

    async fn latecomer(&mut self) {
        let u = self.users.len() - 1;
        let t = (0..self.tables.len())
            .find(|&t| self.tables[t].members.len() < 4)
            .expect("a table with room");
        let user = &self.users[u];
        self.s.seat_at(&self.ev, &[user], t).await;
        self.tables[t].members.push(u);
        let r = self.member(u, Method::GET, "/api/event/status", None).await;
        assert_eq!(r.body["team"]["id"], json!(self.tables[t].team));
    }

    async fn move_member(&mut self) {
        let from = (0..self.tables.len())
            .find(|&t| self.tables[t].members.len() >= 2)
            .unwrap();
        let to = (0..self.tables.len())
            .find(|&t| t != from && self.tables[t].members.len() < 4)
            .unwrap();
        let u = self.tables[from].members.pop().unwrap();
        let (status, body) = self
            .s
            .seat(&self.ev, &self.users[u], json!(self.tables[to].team))
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        self.tables[to].members.push(u);
    }

    /// The members' own progress: nothing during the event.
    fn assert_own_progress_untouched(&self, when: &str) {
        for u in &self.users {
            assert!(
                self.s.events_by_id(&u.id).is_empty(),
                "seed {}: {} has their own progress {when}",
                self.plan.seed,
                u.username
            );
        }
    }

    async fn reveal(&mut self) {
        self.assert_own_progress_untouched("before the reveal");
        self.s.go(&self.ev, "revealed").await;
        let now = self.now();
        self.revealed_at = Some(now);
        // A play lesson can't be answered any more, and records nothing.
        let who = self.tables[0].members[0];
        let clue = self
            .lessons
            .iter()
            .position(|l| l.role == Role::Clue)
            .unwrap();
        let before = self.team_events(0);
        let reqs = check_requests(self.plan.case, &self.lessons[clue], true, false, 0);
        let (method, path, body) = reqs.last().unwrap().clone();
        let r = self.member(who, method, &path, body).await;
        assert_eq!(r.status, StatusCode::LOCKED, "{}", r.body);
        assert_eq!(r.body["error"], CASE_CLOSED);
        assert_eq!(self.team_events(0), before);
        for t in &mut self.tables {
            t.phase = Phase::Debrief;
            t.cur = 0;
            t.next_at = now + t.debrief[0].gap.max(10);
        }
    }

    async fn close(&mut self) {
        self.assert_own_progress_untouched("before the close");
        self.advance_to(self.now() + 30);
        self.s.go(&self.ev, "closed").await;
        self.closed_at = Some(self.now());
        self.advance_to(self.now() + 10);
        // After the close each table's members try again: their work is
        // their own now, and nothing lands under a table.
        let ids: Vec<String> = self.tables.iter().map(|t| t.learner_id.clone()).collect();
        let before = self.s.state.store.max_seq(&ids).unwrap();
        let answer = self
            .lessons
            .iter()
            .position(|l| matches!(l.work, Work::Answer(_)))
            .unwrap();
        let key = self.lessons[answer].key.clone();
        let rev = self.m.lesson(&key).unwrap().revision;
        let team_file = |sim: &Sim, t: usize| {
            sim.s
                .server()
                .files
                .get(
                    &sim.tables[t].learner_id,
                    sim.plan.case,
                    &key,
                    i64::from(rev),
                    "answer.txt",
                )
                .unwrap()
                .map(|f| f.content)
        };
        let files_before: Vec<_> = (0..self.tables.len()).map(|t| team_file(self, t)).collect();
        for t in 0..self.tables.len() {
            let who = self.tables[t].members[0];
            for (method, path, body) in [
                (
                    Method::POST,
                    format!("{}/check", lesson_path(self.plan.case, &key)),
                    Some(json!({"answer": "after the close"})),
                ),
                (
                    Method::PUT,
                    format!("{}/files/answer.txt", lesson_path(self.plan.case, &key)),
                    Some(json!({"content": "mine now"})),
                ),
                (
                    Method::POST,
                    format!("{}/hint", lesson_path(self.plan.case, &key)),
                    None,
                ),
            ] {
                let r = self.member(who, method, &path, body).await;
                assert!(r.status.is_success(), "{path}: {} {}", r.status, r.body);
            }
            assert!(
                !self.s.events_by_id(&self.users[who].id).is_empty(),
                "the try after the close is the member's own"
            );
        }
        assert_eq!(
            self.s.state.store.max_seq(&ids).unwrap(),
            before,
            "seed {}: a write landed under a table after the close",
            self.plan.seed
        );
        let files_after: Vec<_> = (0..self.tables.len()).map(|t| team_file(self, t)).collect();
        assert_eq!(
            files_before, files_after,
            "a table's file changed after the close"
        );
    }

    // ------------------------------------------------------- the tally

    /// Running seconds from `a` to `b`, the pause left out.
    fn running(&self, a: i64, b: i64) -> i64 {
        let paused = match self.pause {
            Some((p0, p1)) => (b.min(p1) - a.max(p0)).max(0),
            None => 0,
        };
        (b - a) - paused
    }

    /// Each table's total, wrong answers and places, from the script's
    /// own record and the rules table.
    fn tally(&self) -> Vec<(i64, usize, BTreeMap<String, usize>)> {
        let (from, revealed, closed) = (
            self.start,
            self.revealed_at.unwrap(),
            self.closed_at.unwrap(),
        );
        let in_window = |l: &L, at: i64| match l.role {
            Role::Debrief => at >= revealed && at < closed,
            _ => at >= from && at < revealed,
        };
        // Places on each play lesson, by the event's bonus mode.
        let mut places: HashMap<(usize, usize), usize> = HashMap::new();
        let mut keys: HashMap<usize, Vec<Ranked>> = HashMap::new();
        for (t, table) in self.tables.iter().enumerate() {
            let mut mine: Vec<&(usize, i64, u64)> = table
                .record
                .passes
                .iter()
                .filter(|(l, at, _)| {
                    self.lessons[*l].role != Role::Debrief && in_window(&self.lessons[*l], *at)
                })
                .collect();
            mine.sort_by_key(|(_, at, order)| (*at, *order));
            let mut prev = from;
            for &&(l, at, order) in &mine {
                let rank_key = if self.plan.fastest {
                    self.running(prev, at)
                } else {
                    at
                };
                prev = at;
                keys.entry(l).or_default().push(((rank_key, order), t));
            }
        }
        for (l, mut v) in keys {
            v.sort();
            for (i, (_, t)) in v.into_iter().enumerate() {
                places.insert((l, t), i + 1);
            }
        }
        self.tables
            .iter()
            .enumerate()
            .map(|(t, table)| {
                let mut total = self.awarded.get(&t).copied().unwrap_or(0);
                let mut shown = BTreeMap::new();
                for &(l, at, _) in &table.record.passes {
                    let lesson = &self.lessons[l];
                    if !in_window(lesson, at) {
                        continue;
                    }
                    let place = places.get(&(l, t)).copied();
                    let bonus = |table: &[i64; 3]| place.and_then(|p| table.get(p - 1)).copied();
                    match lesson.role {
                        Role::Clue => total += CLUE + bonus(&CLUE_BONUS).unwrap_or(0),
                        Role::Accusation => {
                            total += ACCUSATION
                                + bonus(&ACCUSATION_BONUS).unwrap_or(0)
                                + OPTIONAL_GOAL * lesson.optional
                        }
                        Role::Debrief => total += DEBRIEF,
                    }
                    if let Some(p) = place {
                        shown.insert(lesson.key.clone(), p);
                    }
                }
                let wrong = table.record.wrong.values().sum();
                (total, wrong, shown)
            })
            .collect()
    }

    async fn check_board(&self) {
        let seed = self.plan.seed;
        let (status, board) = self
            .s
            .fac(
                Method::GET,
                &format!("/api/facilitator/events/{}/leaderboard", self.ev.id),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{board}");
        assert_eq!(
            board["bonus_mode"],
            if self.plan.fastest {
                "fastest"
            } else {
                "first"
            }
        );
        let tally = self.tally();
        let rows = board["rows"].as_array().unwrap();
        assert_eq!(rows.len(), self.tables.len());
        for (t, (total, wrong, places)) in tally.iter().enumerate() {
            let row = rows
                .iter()
                .find(|r| r["team_id"] == json!(self.tables[t].team))
                .unwrap();
            let seen: BTreeMap<String, usize> = row["solves"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|s| {
                    Some((
                        s["lesson"].as_str()?.to_string(),
                        s["place"].as_u64()? as usize,
                    ))
                })
                .collect();
            assert_eq!(&seen, places, "seed {seed}: table {} places", t + 1);
            assert_eq!(
                row["total"].as_i64(),
                Some(*total),
                "seed {seed}: table {} total: {}",
                t + 1,
                row["breakdown"]
            );
            assert_eq!(
                row["wrong_answers"].as_u64(),
                Some(*wrong as u64),
                "seed {seed}: table {} wrong answers",
                t + 1
            );
        }
        // Members see the same board after the close; in a test event no
        // member sees it, the status included.
        for who in self.tables.iter().flat_map(|t| t.members.clone()) {
            let r = call(
                self.s.app.clone(),
                self.cookies[who].clone(),
                Method::GET,
                "/api/event/leaderboard".into(),
                None,
            )
            .await;
            self.scan("/api/event/leaderboard", &r.body);
            if self.plan.test {
                assert_eq!(r.status, StatusCode::FORBIDDEN, "{}", r.body);
                assert_eq!(r.body["error"], "Results are hidden for a test event");
                let st = call(
                    self.s.app.clone(),
                    self.cookies[who].clone(),
                    Method::GET,
                    "/api/event/status".into(),
                    None,
                )
                .await;
                self.scan("/api/event/status", &st.body);
                assert_eq!(st.body["leaderboard_visible"], false, "{}", st.body);
            } else {
                assert_eq!(r.status, StatusCode::OK, "{}", r.body);
                assert_eq!(r.body["rows"], board["rows"]);
                break;
            }
        }
    }

    /// Same-second passes of one lesson by different tables (broken by
    /// seq), and how many play lessons' winners differ between the two
    /// bonus modes.
    fn diagnostics(&self) -> (usize, usize) {
        let mut by: HashMap<(usize, i64), usize> = HashMap::new();
        for t in &self.tables {
            for &(l, at, _) in &t.record.passes {
                *by.entry((l, at)).or_default() += 1;
            }
        }
        let ties = by.values().filter(|&&n| n > 1).map(|n| n - 1).sum();
        let winners = |fastest: bool| {
            let mut best: HashMap<usize, ((i64, u64), usize)> = HashMap::new();
            for (t, table) in self.tables.iter().enumerate() {
                let mut mine: Vec<(usize, i64, u64)> = table
                    .record
                    .passes
                    .iter()
                    .copied()
                    .filter(|(l, ..)| self.lessons[*l].role != Role::Debrief)
                    .collect();
                mine.sort_by_key(|(_, at, o)| (*at, *o));
                let mut prev = self.start;
                for (l, at, o) in mine {
                    let k = if fastest { self.running(prev, at) } else { at };
                    prev = at;
                    let e = best.entry(l).or_insert(((k, o), t));
                    if (k, o) < e.0 {
                        *e = ((k, o), t);
                    }
                }
            }
            best
        };
        let (a, b) = (winners(false), winners(true));
        let differ = a.iter().filter(|(l, (_, t))| b[*l].1 != *t).count();
        (ties, differ)
    }

    fn report(&self, took: Duration) {
        let m = &self.measures;
        let (ties, differ) = self.diagnostics();
        let members: usize = self.tables.iter().map(|t| t.members.len()).sum();
        let checks = m.check_ms.len();
        eprintln!(
            "event_e2e {} play {} {} {} seed {}: {} tables, {} members, {} checks, {} requests, \
             wall {:.1} s",
            self.plan.case,
            self.plan.play,
            if self.plan.self_select {
                "self-select"
            } else {
                "assigned"
            },
            if self.plan.fastest {
                "fastest"
            } else {
                "first"
            },
            self.plan.seed,
            self.tables.len(),
            members,
            checks,
            m.requests,
            took.as_secs_f64()
        );
        eprintln!(
            "  check latency ms: p50 {:.1}, p95 {:.1}, max {:.1}; refused: paused {}, busy (503) {}, \
             quota (429) {}; retried {}; same-second solves {ties}; winners first vs fastest differ \
             on {differ} lessons",
            pct(&m.check_ms, 0.5),
            pct(&m.check_ms, 0.95),
            pct(&m.check_ms, 1.0),
            m.refused_paused,
            m.refused_busy,
            m.refused_quota,
            m.retried
        );
        eprintln!("  at most {} tables' checks at once", m.widest);
        // The member screens poll every 3 s: status and the lesson (or the
        // module) each time; the console polls the board.
        let (st, le, mo, bo) = (
            mean(&m.status_ms),
            mean(&m.lesson_ms),
            mean(&m.module_ms),
            mean(&m.board_ms),
        );
        let at48 = 48.0 / 3.0;
        eprintln!(
            "  poll ms (mean / p95): status {st:.2} / {:.2}, lesson {le:.2} / {:.2}, module \
             {mo:.2} / {:.2}, board {bo:.2} / {:.2}",
            pct(&m.status_ms, 0.95),
            pct(&m.lesson_ms, 0.95),
            pct(&m.module_ms, 0.95),
            pct(&m.board_ms, 0.95),
        );
        eprintln!(
            "  at 12 tables x 4 members: {:.1} requests/s, server time {:.0} ms per second \
             (status {:.0}, lesson {:.0}, board {:.0})",
            2.0 * at48 + 1.0 / 3.0,
            at48 * (st + le) + bo / 3.0,
            at48 * st,
            at48 * le,
            bo / 3.0
        );
    }
}

async fn simulate(plan: Plan) {
    let fixtures = fixtures_digest();
    let started = Instant::now();
    let mut sim = Sim::setup(plan).await;
    eprintln!(
        "event_e2e: seed {} (EVENT_E2E_SEED={} replays it), hint after {}, sandbox {}",
        plan.seed, plan.seed, sim.hint_after, plan.sandbox
    );
    sim.run().await;
    sim.check_board().await;
    sim.report(started.elapsed());
    assert_eq!(fixtures_digest(), fixtures, "the case modules changed");
}

/// Fails when a member's `body` holds a board's keys (a score, a rank or
/// rows), or says the board is visible: a test event's rule (Plan 2d.1).
fn assert_no_board(what: &str, body: &Value) {
    fn walk(v: &Value, what: &str, body: &Value) {
        match v {
            Value::Object(o) => {
                for (k, child) in o {
                    assert!(
                        !["score", "rank", "rows", "breakdown", "bonus_mode", "solves"]
                            .contains(&k.as_str()),
                        "{what}: a test event's member sees {k:?}: {body}"
                    );
                    walk(child, what, body);
                }
            }
            Value::Array(a) => a.iter().for_each(|c| walk(c, what, body)),
            _ => {}
        }
    }
    walk(body, what, body);
    assert_ne!(
        body.get("leaderboard_visible"),
        Some(&json!(true)),
        "{what}: {body}"
    );
}

// ------------------------------------------------------------ fixtures

/// Every file of both case modules, by path, with its bytes' hash.
fn fixtures_digest() -> BTreeMap<String, (u64, u64)> {
    use std::hash::{Hash, Hasher};
    fn walk(dir: &Path, out: &mut BTreeMap<String, (u64, u64)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap())
            .collect();
        entries.sort_by_key(|e| e.path());
        for e in entries {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else {
                let bytes = std::fs::read(&p).unwrap();
                let mut h = std::collections::hash_map::DefaultHasher::new();
                bytes.hash(&mut h);
                out.insert(p.display().to_string(), (bytes.len() as u64, h.finish()));
            }
        }
    }
    let mut out = BTreeMap::new();
    for case in ["modules/case-0", "modules/case-1"] {
        walk(&repo(case), &mut out);
    }
    out
}

/// The case modules are read in place, never changed: their files hash
/// the same before and after an event on each, and Git sees no change
/// under `modules/` since the 2c base but R4's (Plan 2f Task 5).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn case_fixtures_untouched() {
    let before = fixtures_digest();
    assert!(before.len() > 40, "{} files", before.len());
    for case in ["case-0", "case-1"] {
        simulate(Plan {
            case,
            play: "02-without-sql",
            tables: 3,
            learners: 7,
            self_select: false,
            fastest: false,
            seed: seed_or(7),
            sandbox: false,
            test: false,
        })
        .await;
    }
    assert_eq!(fixtures_digest(), before);
    // Only R4's helpers and version bumps (Plan 2f Task 5) have changed.
    // A module folder that didn't exist at 23b040c is new, not a fixture,
    // and ignored; any change inside one that did, an added file too, counts.
    const R4: [&str; 7] = [
        "modules/case-0/_lib/casecheck.py",
        "modules/case-0/module.toml",
        "modules/case-1/_lib/casecheck.py",
        "modules/case-1/module.toml",
        "modules/sql/_lib/sqlcheck.py",
        "modules/sql/_lib/test_sqlcheck.py",
        "modules/sql/module.toml",
    ];
    // Phase 10 Task 6: the Vim and Neovim-config checks lost their shell.
    // Exactly these paths; any other edit to those modules trips the guard.
    const P10_T6: [&str; 22] = [
        "modules/neovim-config/01-your-config-file/04-run-some-lua/lesson.md",
        "modules/neovim-config/01-your-config-file/06-options/lesson.md",
        "modules/neovim-config/01-your-config-file/07-first-config/lesson.md",
        "modules/neovim-config/02-keymaps-and-autocommands/02-keymaps/lesson.md",
        "modules/neovim-config/02-keymaps-and-autocommands/03-leader-key/lesson.md",
        "modules/neovim-config/02-keymaps-and-autocommands/05-insert-mappings/lesson.md",
        "modules/neovim-config/02-keymaps-and-autocommands/07-autocommands/lesson.md",
        "modules/neovim-config/02-keymaps-and-autocommands/08-keys-and-autocmds/lesson.md",
        "modules/neovim-config/03-plugins-and-packages/02-require-a-file/lesson.md",
        "modules/neovim-config/03-plugins-and-packages/04-pack-start/lesson.md",
        "modules/neovim-config/03-plugins-and-packages/05-setup/lesson.md",
        "modules/neovim-config/03-plugins-and-packages/06-packadd/lesson.md",
        "modules/neovim-config/03-plugins-and-packages/08-small-config/lesson.md",
        "modules/neovim-config/module.toml",
        "modules/vim/01-moving/12-tidy-the-file/check.py",
        "modules/vim/01-moving/12-tidy-the-file/check.sh",
        "modules/vim/01-moving/12-tidy-the-file/lesson.md",
        "modules/vim/02-changing/08-tidy-the-config/check.py",
        "modules/vim/02-changing/08-tidy-the-config/check.sh",
        "modules/vim/02-changing/08-tidy-the-config/lesson.md",
        "modules/vim/_lib/checkkit.py",
        "modules/vim/module.toml",
    ];
    // Phase 10 Task 9: the "Get set up" chapters, their solutions, the
    // `needs_setup` lines and the version bumps. Exactly these paths.
    const P10_T9: [&str; 51] = [
        "modules/neovim-config/00-get-set-up/01-which-neovim/lesson.md",
        "modules/neovim-config/00-get-set-up/02-install-neovim/lesson.md",
        "modules/neovim-config/00-get-set-up/03-ask-the-version/lesson.md",
        "modules/neovim-config/00-get-set-up/04-prove-your-setup/lesson.md",
        "modules/neovim-config/00-get-set-up/_chapter.md",
        "modules/neovim-config/01-your-config-file/04-run-some-lua/lesson.md",
        "modules/neovim-config/02-keymaps-and-autocommands/02-keymaps/lesson.md",
        "modules/neovim-config/03-plugins-and-packages/02-require-a-file/lesson.md",
        "modules/neovim-config/solutions/00-get-set-up/01-which-neovim/answer.txt",
        "modules/neovim-config/solutions/00-get-set-up/02-install-neovim/answer.txt",
        "modules/neovim-config/solutions/00-get-set-up/03-ask-the-version/answer.txt",
        "modules/neovim-config/solutions/00-get-set-up/04-prove-your-setup/answers.toml",
        "modules/python/00-get-set-up/01-what-python-does/lesson.md",
        "modules/python/00-get-set-up/02-install-python/lesson.md",
        "modules/python/00-get-set-up/03-python-prompt/lesson.md",
        "modules/python/00-get-set-up/04-prove-your-setup/lesson.md",
        "modules/python/00-get-set-up/_chapter.md",
        "modules/python/01-values/02-hello/lesson.md",
        "modules/python/02-calculations/02-arithmetic/lesson.md",
        "modules/python/03-decisions/02-comparisons/lesson.md",
        "modules/python/04-lists-and-loops/02-build-a-list/lesson.md",
        "modules/python/05-more-loops/02-while-loops/lesson.md",
        "modules/python/06-functions/02-def-and-call/lesson.md",
        "modules/python/module.toml",
        "modules/python/solutions/00-get-set-up/01-what-python-does/answer.txt",
        "modules/python/solutions/00-get-set-up/02-install-python/answer.txt",
        "modules/python/solutions/00-get-set-up/03-python-prompt/answer.txt",
        "modules/python/solutions/00-get-set-up/04-prove-your-setup/answers.toml",
        "modules/shell/00-get-set-up/01-where-commands-run/lesson.md",
        "modules/shell/00-get-set-up/02-set-up-your-shell/lesson.md",
        "modules/shell/00-get-set-up/03-first-command/lesson.md",
        "modules/shell/00-get-set-up/04-prove-your-setup/lesson.md",
        "modules/shell/00-get-set-up/_chapter.md",
        "modules/shell/01-finding-your-way/05-redirect/lesson.md",
        "modules/shell/02-files-and-folders/02-cp/lesson.md",
        "modules/shell/module.toml",
        "modules/shell/solutions/00-get-set-up/01-where-commands-run/answer.txt",
        "modules/shell/solutions/00-get-set-up/02-set-up-your-shell/answer.txt",
        "modules/shell/solutions/00-get-set-up/03-first-command/answer.txt",
        "modules/shell/solutions/00-get-set-up/04-prove-your-setup/answers.toml",
        "modules/vim/00-get-set-up/01-what-neovim-does/lesson.md",
        "modules/vim/00-get-set-up/02-install-neovim/lesson.md",
        "modules/vim/00-get-set-up/03-start-screen/lesson.md",
        "modules/vim/00-get-set-up/04-prove-your-setup/lesson.md",
        "modules/vim/00-get-set-up/_chapter.md",
        "modules/vim/01-moving/02-save-and-quit/lesson.md",
        "modules/vim/02-changing/02-word-objects/lesson.md",
        "modules/vim/solutions/00-get-set-up/01-what-neovim-does/answer.txt",
        "modules/vim/solutions/00-get-set-up/02-install-neovim/answer.txt",
        "modules/vim/solutions/00-get-set-up/03-start-screen/answer.txt",
        "modules/vim/solutions/00-get-set-up/04-prove-your-setup/answers.toml",
    ];
    // Phase 10 CI fix 2: Neovim 0.10's chunk-error wording, Windows paths in
    // start-up errors, and checkkit's exit status on Windows. Exactly these paths.
    const P10_CI2: [&str; 4] = [
        "modules/neovim-config/01-your-config-file/04-run-some-lua/check.lua",
        "modules/neovim-config/_lib/cfg.lua",
        "modules/neovim-config/_lib/nvimcheck.lua",
        "modules/python/_lib/checkkit.py",
    ];
    // 0.10.1 (Windows CI): pack-start's check reads Windows script names,
    // whose parts may be separated by `\`. Exactly this path (the version
    // bump is in module.toml, already listed).
    const V0_10_1: [&str; 1] =
        ["modules/neovim-config/03-plugins-and-packages/04-pack-start/check.lua"];
    // Phase 16, shell 0.3.0 and 0.4.0: two edited helper files, exactly, plus the new
    // generator and the new chapters 3 to 5 and their solutions, which are new
    // folders (their own content, as a new module would be). Chapters 0 to 2
    // stay pinned: any other edit to them trips the guard. Chapter 6 (its
    // folder, and its solutions folder with the `.modes` lists in it) follows
    // on the same branch, on the same terms, and so do chapters 7 and 8.
    // Go public prep 2: vendor-neutral Foundations 0.1.1 and the Case 0 seed-customer rename.
    const P19_PUBLIC: [&str; 23] = [
        "modules/case-0/02-without-sql/03-counted-twice/lesson.md",
        "modules/case-0/_data/boardpack.sql",
        "modules/foundations/02-metrics-and-data-products/02-one-name-one-definition/lesson.md",
        "modules/foundations/02-metrics-and-data-products/03-definition-fields/lesson.md",
        "modules/foundations/02-metrics-and-data-products/04-what-is-a-data-product/lesson.md",
        "modules/foundations/02-metrics-and-data-products/05-product-contract/lesson.md",
        "modules/foundations/02-metrics-and-data-products/06-product-scope/lesson.md",
        "modules/foundations/03-metadata-and-the-catalogue/03-what-a-catalogue-does/lesson.md",
        "modules/foundations/03-metadata-and-the-catalogue/04-owner-steward-custodian/lesson.md",
        "modules/foundations/03-metadata-and-the-catalogue/05-term-vs-column/lesson.md",
        "modules/foundations/03-metadata-and-the-catalogue/07-trust-flags/lesson.md",
        "modules/foundations/04-lineage/01-what-is-lineage/lesson.md",
        "modules/foundations/04-lineage/02-upstream-downstream/lesson.md",
        "modules/foundations/04-lineage/03-table-vs-column/lesson.md",
        "modules/foundations/04-lineage/05-impact-analysis/lesson.md",
        "modules/foundations/04-lineage/06-root-cause/lesson.md",
        "modules/foundations/04-lineage/07-lineage-gaps/lesson.md",
        "modules/foundations/05-data-quality/08-rule-and-threshold/lesson.md",
        "modules/foundations/05-data-quality/09-monitor-owner-schedule/lesson.md",
        "modules/foundations/06-governance/01-policy-and-standard/lesson.md",
        "modules/foundations/06-governance/04-critical-data-elements/lesson.md",
        "modules/foundations/06-governance/05-domains/lesson.md",
        "modules/foundations/module.toml",
    ];
    const P16_SHELL: [&str; 3] = [
        "modules/shell/_lib/make_fixtures.py",
        "modules/shell/_lib/shellcheck.sh",
        "modules/shell/_lib/test_shellcheck.sh",
    ];
    const P16_SHELL_NEW: [&str; 12] = [
        "modules/shell/03-reading-and-redirecting/",
        "modules/shell/04-pipes-and-filters/",
        "modules/shell/05-finding-things/",
        "modules/shell/06-permissions-and-environment/",
        "modules/shell/07-shell-scripts/",
        "modules/shell/08-text-power-tools/",
        "modules/shell/solutions/03-reading-and-redirecting/",
        "modules/shell/solutions/04-pipes-and-filters/",
        "modules/shell/solutions/05-finding-things/",
        "modules/shell/solutions/06-permissions-and-environment/",
        "modules/shell/solutions/07-shell-scripts/",
        "modules/shell/solutions/08-text-power-tools/",
    ];
    // Content Wave 5, python 0.3.0: chapters 7 to 14 and their solutions are new
    // folders, and runkit.py (with its tests) is a new helper beside checkkit, which
    // stays untouched. The version bump is in module.toml, already listed.
    const WAVE5_PYTHON_NEW: [&str; 18] = [
        "modules/python/07-collections/",
        "modules/python/08-text/",
        "modules/python/09-files/",
        "modules/python/10-errors-and-cli/",
        "modules/python/11-modules-and-the-standard-library/",
        "modules/python/12-testing/",
        "modules/python/13-classes/",
        "modules/python/14-python-for-data/",
        "modules/python/solutions/07-collections/",
        "modules/python/solutions/08-text/",
        "modules/python/solutions/09-files/",
        "modules/python/solutions/10-errors-and-cli/",
        "modules/python/solutions/11-modules-and-the-standard-library/",
        "modules/python/solutions/12-testing/",
        "modules/python/solutions/13-classes/",
        "modules/python/solutions/14-python-for-data/",
        "modules/python/_lib/runkit.py",
        "modules/python/_lib/test_runkit.py",
    ];
    // Content Wave 6: new SQL and Vim chapters and their solutions, which are
    // new folders (their own content). The edited helper files are in R4;
    // the chapters already there stay pinned.
    const CW6_NEW: [&str; 16] = [
        "modules/sql/09-changing-data/",
        "modules/sql/10-window-functions/",
        "modules/sql/11-modelling-and-performance/",
        "modules/sql/solutions/09-changing-data/",
        "modules/sql/solutions/10-window-functions/",
        "modules/sql/solutions/11-modelling-and-performance/",
        "modules/vim/03-copy-paste-and-visual/",
        "modules/vim/solutions/03-copy-paste-and-visual/",
        "modules/vim/04-search-and-substitute/",
        "modules/vim/solutions/04-search-and-substitute/",
        "modules/vim/05-repeat-and-macros/",
        "modules/vim/solutions/05-repeat-and-macros/",
        "modules/vim/06-jumps-buffers-and-windows/",
        "modules/vim/solutions/06-jumps-buffers-and-windows/",
        "modules/vim/07-formatting-and-ex-power/",
        "modules/vim/solutions/07-formatting-and-ex-power/",
    ];
    // Phase 20: the worked example of should-fail lists, new files beside
    // Python chapter 2's solution folders (no lesson changes). The version
    // bump is in module.toml, already listed.
    const P20_SHOULD_FAIL: [&str; 3] = [
        "modules/python/solutions/02-calculations/01-what-is-arithmetic.should-fail.toml",
        "modules/python/solutions/02-calculations/02-arithmetic.should-fail.toml",
        "modules/python/solutions/02-calculations/04-division.should-fail.toml",
    ];
    if repo(".git").exists() {
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .args(args)
                .current_dir(repo("."))
                .output()
        };
        // A shallow clone (CI's default checkout) lacks the base commit:
        // nothing to compare against, so say so and stop.
        match git(&["cat-file", "-e", "23b040c^{commit}"]) {
            Ok(o) if o.status.success() => {}
            _ => {
                eprintln!(
                    "case_fixtures_untouched: commit 23b040c is not in this clone; not checked"
                );
                return;
            }
        }
        let (Ok(out), Ok(then)) = (
            git(&["diff", "--name-only", "23b040c", "--", "modules/"]),
            git(&["ls-tree", "--name-only", "23b040c", "modules/"]),
        ) else {
            return;
        };
        assert!(out.status.success() && then.status.success());
        let then = String::from_utf8_lossy(&then.stdout);
        let existed: Vec<&str> = then.lines().collect();
        assert!(existed.contains(&"modules/case-0"), "{existed:?}");
        let module_of = |path: &str| path.split('/').take(2).collect::<Vec<_>>().join("/");
        let text = String::from_utf8_lossy(&out.stdout);
        let changed: Vec<&str> = text
            .lines()
            .filter(|l| existed.contains(&module_of(l).as_str()))
            .filter(|l| !R4.contains(l))
            .filter(|l| !P10_T6.contains(l))
            .filter(|l| !P10_T9.contains(l))
            .filter(|l| !P10_CI2.contains(l))
            .filter(|l| !V0_10_1.contains(l))
            .filter(|l| !P16_SHELL.contains(l))
            .filter(|l| !P19_PUBLIC.contains(l))
            .filter(|l| !P16_SHELL_NEW.iter().any(|p| l.starts_with(p)))
            .filter(|l| !WAVE5_PYTHON_NEW.iter().any(|p| l.starts_with(p)))
            .filter(|l| !CW6_NEW.iter().any(|p| l.starts_with(p)))
            .filter(|l| !P20_SHOULD_FAIL.contains(l))
            .collect();
        assert!(
            changed.is_empty(),
            "modules/ changed since 23b040c beyond R4, Phase 10 Tasks 6 and 9, CI fix 2, 0.10.1, Phase 16 shell, Go public prep 2, Content Wave 5, Content Wave 6 and Phase 20: {changed:?}"
        );
    }
}

// ----------------------------------------------------------------- runs

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn case_0_assigned_first() {
    simulate(Plan {
        case: "case-0",
        play: "02-without-sql",
        tables: 12,
        learners: 40,
        self_select: false,
        fastest: false,
        seed: seed_or(20_261_020),
        sandbox: false,
        test: false,
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn case_0_self_select_fastest() {
    simulate(Plan {
        case: "case-0",
        play: "02-without-sql",
        tables: 12,
        learners: 40,
        self_select: true,
        fastest: true,
        seed: seed_or(20_261_021),
        sandbox: false,
        test: false,
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn case_1_assigned_fastest() {
    simulate(Plan {
        case: "case-1",
        play: "02-without-sql",
        tables: 12,
        learners: 40,
        self_select: false,
        fastest: true,
        seed: seed_or(20_261_022),
        sandbox: false,
        test: false,
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn case_1_self_select_first() {
    simulate(Plan {
        case: "case-1",
        play: "02-without-sql",
        tables: 12,
        learners: 40,
        self_select: true,
        fastest: false,
        seed: seed_or(20_261_023),
        sandbox: false,
        test: false,
    })
    .await;
}

/// A test event (Plan 2d.1), played whole: it scores exactly as a real one
/// (the facilitator's board equals the tally), and no member response,
/// before or after the reveal, carries a score, a rank or the board.
#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn case_0_test_event_hides_results() {
    simulate(Plan {
        case: "case-0",
        play: "02-without-sql",
        tables: 6,
        learners: 20,
        self_select: true,
        fastest: false,
        seed: seed_or(20_261_024),
        sandbox: false,
        test: true,
    })
    .await;
}

/// `01-the-case` played in 2c's sandbox (P8): every clue is a SQL editor
/// lesson checked by `casecheck`. The full 12 tables with
/// `EVENT_E2E_FULL=1`; by default fewer, asserting the same things.
#[cfg(feature = "sandbox")]
fn sandbox_plan(case: &'static str, self_select: bool, fastest: bool, seed: u64) -> Plan {
    let full = std::env::var("EVENT_E2E_FULL").is_ok_and(|v| v == "1");
    let (tables, learners) = if full { (12, 40) } else { (4, 12) };
    Plan {
        case,
        play: "01-the-case",
        tables,
        learners,
        self_select,
        fastest,
        seed: seed_or(seed),
        sandbox: true,
        test: false,
    }
}

#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn sandbox_case_0_assigned_first() {
    simulate(sandbox_plan("case-0", false, false, 20_261_030)).await;
}

#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn sandbox_case_1_self_select_fastest() {
    simulate(sandbox_plan("case-1", true, true, 20_261_031)).await;
}
