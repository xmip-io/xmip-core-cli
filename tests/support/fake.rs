//! A surface a test writes: its records, its figures, its run, its lists and
//! what an act comes to, every answer composed by the surface's own rules,
//! as the command line's tests have always read.

// `allow`, not `expect`: each test file mounts this module and uses its own
// part, so what is dead differs from one test crate to the next, and an
// `expect` would go unfulfilled in a crate that uses every part.
#![allow(dead_code, reason = "each test file uses its own part of the fake")]

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use action::ActionId;
use observe::{Count, Counted, EventSubscription, Health, HealthRecord, XmipDeadMessage};
use observe::{Subscription, WorkProcessInstances};
use operate::Refusal;
use operate::surface::acted::{ActOutcome, Acted, ScopeAction, ScopeOperation, SecretOperation};
use operate::surface::failed_message_list::XmipFailedMessageList;
use operate::surface::run_header::RunHeader;
use operate::surface::scope_tree;
use operate::surface::{Asked, OperatorSurface, SurfaceChange, stopped};
use runtime::plane::DebuggerAsk;
use serde_json::Value;
use xcore::lock::Locked;
use xcore::wake::Revision;
use xmip_core_cli::invocation::Invocation;
use xmip_core_cli::run::{self, Writers};
use xmip_core_cli::surface_open::Surface;

/// When every record a fake holds was observed: 2026-09-11T12:00:00Z.
pub(crate) const SEEN: i64 = 1_789_128_000 * 1_000_000_000;

/// What the fake says it is.
pub(crate) const SOURCE: &str = "FAKE — a test wrote these";

/// What a fake tells each read: its count, and the records about to be
/// read, which it may change.
pub(crate) type OnRead = Box<dyn Fn(usize, &Mutex<Vec<HealthRecord>>) + Send + Sync>;

/// A surface a test wrote.
pub(crate) struct FakeSurface {
    pub records: Mutex<Vec<HealthRecord>>,
    /// Each counted kind's figure, the last given standing.
    pub measurements: Vec<(Counted, u64)>,
    pub reads: AtomicUsize,
    pub started: RunHeader,
    pub failed: XmipFailedMessageList,
    pub listed: Vec<Subscription>,
    pub dead: Vec<XmipDeadMessage>,
    pub events: Vec<EventSubscription>,
    pub instances: Vec<WorkProcessInstances>,
    /// What each act of the fake comes to, for every object it is asked on.
    pub acted: (ActOutcome, String),
    /// Each act the fake was asked, in order: the action, its objects, who.
    pub asked: Mutex<Vec<(ActionId, Vec<Asked>, String)>>,
    /// Why the fake declines every act, as a snapshot says; `None`, as a
    /// node's door, by default.
    pub declines: Option<String>,
    /// Told each read, its count, before the records are read: a test
    /// changes them, or stops a follow, there.
    pub on_read: Option<OnRead>,
    /// What the debugger answers, call by call; refused once none is left.
    pub debugger: Mutex<VecDeque<Value>>,
    /// Each call on the debugger, in order.
    pub debugged: Mutex<Vec<(DebuggerAsk, Value)>>,
}

impl FakeSurface {
    /// A fake holding `records`.
    pub(crate) fn new(records: Vec<HealthRecord>) -> Self {
        Self {
            records: Mutex::new(records),
            measurements: Vec::new(),
            reads: AtomicUsize::new(0),
            started: RunHeader::default(),
            failed: XmipFailedMessageList::unlisted(),
            listed: Vec::new(),
            dead: Vec::new(),
            events: Vec::new(),
            instances: Vec::new(),
            acted: (ActOutcome::Refused, "a fake takes no act".to_string()),
            asked: Mutex::new(Vec::new()),
            declines: None,
            on_read: None,
            debugger: Mutex::default(),
            debugged: Mutex::default(),
        }
    }
}

impl OperatorSurface for FakeSurface {
    fn source(&self) -> String {
        SOURCE.to_string()
    }

    fn health(&self, scope: &str) -> Vec<HealthRecord> {
        let reads = self.reads.fetch_add(1, Ordering::AcqRel) + 1;
        if let Some(told) = &self.on_read {
            told(reads, &self.records);
        }
        let beneath: Vec<HealthRecord> = self
            .records
            .locked()
            .iter()
            .filter(|record| scope_tree::beneath(&record.scope, scope))
            .cloned()
            .collect();
        scope_tree::worst_first(&beneath)
    }

    fn measure(&self, scope: &str, counted: Counted) -> Option<Count> {
        let given = self
            .measurements
            .iter()
            .rev()
            .find(|(kind, _)| *kind == counted);
        given.map(|&(_, value)| Count {
            scope: scope.to_string(),
            counted,
            value,
            window_start_unix_nanos: SEEN - 60_000_000_000,
            window_end_unix_nanos: SEEN,
            observed_unix_nanos: SEEN,
        })
    }

    fn pause_scope(&self, _scope: &str, _who: &str) -> String {
        "a fake cannot be paused".to_string()
    }

    fn resume_scope(&self, _scope: &str) -> String {
        "a fake cannot be resumed".to_string()
    }

    // A fake answers a pause or a resume as its `acted` says, as a node
    // answers it at its door; by default it takes nothing.
    fn control(&self, scope: &str, action: ScopeAction, who: &str) -> ScopeOperation {
        let acted = match self.acted.0 {
            ActOutcome::Refused => Acted::declined(match action {
                ScopeAction::Pause => self.pause_scope(scope, who),
                ScopeAction::Resume => self.resume_scope(scope),
            }),
            outcome => Acted {
                outcome,
                said: self.acted.1.clone(),
            },
        };
        ScopeOperation::of(scope, action, &acted)
    }

    fn run(&self) -> RunHeader {
        self.started.clone()
    }

    fn watch(&self, stop: &Arc<Revision>, each: &mut dyn FnMut(&SurfaceChange)) {
        let mut revision = 0;
        while !stopped(stop) {
            each(&SurfaceChange {
                revision,
                source: SOURCE.to_string(),
            });
            revision += 1;
            std::thread::yield_now();
        }
    }

    fn subscriptions(&self) -> Vec<Subscription> {
        self.listed.clone()
    }

    fn event_subscriptions(&self) -> (Vec<EventSubscription>, Vec<observe::Unheard>) {
        (self.events.clone(), Vec::new())
    }

    fn dead_messages(&self) -> Vec<XmipDeadMessage> {
        self.dead.clone()
    }

    fn work_process_instances(&self) -> Vec<WorkProcessInstances> {
        self.instances.clone()
    }

    fn failed_messages(&self, _scope: &str, _from: u64, _most: u32) -> XmipFailedMessageList {
        self.failed.clone()
    }

    // Recorded, and what `acted` says for every object.
    fn act(&self, action: ActionId, objects: &[Asked], who: &str) -> Vec<Acted> {
        self.asked
            .locked()
            .push((action, objects.to_vec(), who.to_string()));
        let acted = Acted {
            outcome: self.acted.0,
            said: self.acted.1.clone(),
        };
        vec![acted; objects.len()]
    }

    // A fake keeps no secret; where its `acted` is no refusal it says that
    // of one set, as a node says it at its door.
    fn set_secret(
        &self,
        node: &str,
        name: &str,
        (_kind, _value): (&str, &str),
        _who: &str,
    ) -> SecretOperation {
        let acted = match self.acted.0 {
            ActOutcome::Refused => {
                Acted::declined(format!("{SOURCE} reaches no node to set a secret"))
            }
            outcome => Acted {
                outcome,
                said: self.acted.1.clone(),
            },
        };
        SecretOperation::of(node, name, &acted)
    }

    fn debugger(&self, ask: DebuggerAsk, asked: &Value) -> Result<Value, Refusal> {
        self.debugged.locked().push((ask, asked.clone()));
        let answer = self.debugger.locked().pop_front();
        answer.ok_or_else(|| Refusal::Unsupported(format!("{SOURCE} has no debugger")))
    }

    fn declines(&self) -> Option<String> {
        self.declines.clone()
    }
}

/// A leaf at `scope`, observed when every fake record was.
pub(crate) fn leaf(scope: &str, health: Health, severity: u8, evidence: &str) -> HealthRecord {
    HealthRecord {
        scope: scope.to_string(),
        health,
        severity,
        evidence: evidence.to_string(),
        observed_unix_nanos: SEEN,
    }
}

/// What a command answered: its exit, its output and its error.
pub(crate) struct Answered {
    pub exit: i32,
    pub output: String,
    pub error: String,
}

/// `line` answered over `surface`, as the executable answers it.
pub(crate) fn answered(line: &[&str], surface: impl Fn() -> Surface) -> Answered {
    let invocation = match Invocation::parse(line) {
        Ok(invocation) => invocation,
        Err(problem) => {
            return Answered {
                exit: 2,
                output: String::new(),
                error: problem.to_string(),
            };
        }
    };
    let (mut output, mut error, mut input) = (Vec::new(), Vec::new(), std::io::empty());
    let stop = Arc::new(Revision::new());
    let open = |_: &Invocation| Ok(surface());
    let exit = run::answer(
        &invocation,
        &open,
        &mut Writers {
            output: &mut output,
            error: &mut error,
            input: &mut input,
            stop: &stop,
        },
    );

    Answered {
        exit,
        output: String::from_utf8_lossy_owned(output),
        error: String::from_utf8_lossy_owned(error),
    }
}
