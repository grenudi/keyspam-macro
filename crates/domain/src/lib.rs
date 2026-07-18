//! The core. Pure domain: the vocabulary, the engine, and the PORT TRAITS the
//! engine depends on. It has zero dependencies, so the compiler forbids this
//! crate from importing any adapter — which is what makes the onion's
//! "dependencies point inward" rule mechanical rather than aspirational.

use std::time::Duration;

// ───────────────────────────── vocabulary ──────────────────────────────────

/// A physical key, identified by its canonical (evdev-style) code. Adapters
/// translate to and from OS-specific codes at the edges.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Key(pub u16);

/// Something that happened on an input device, stated in the engine's own terms.
#[derive(Clone, Copy, Debug)]
pub enum InputEvent {
    KeyDown(Key),
    KeyUp(Key),
}

/// Something the engine wants to make happen on an output device.
#[derive(Clone, Copy, Debug)]
pub enum OutputCommand {
    PressKey(Key),
    ReleaseKey(Key),
}

/// What activates a rule.
#[derive(Clone, Debug)]
pub enum Trigger {
    OnKeyDown(Key),
}

impl Trigger {
    fn matches_key_down(&self, key: Key) -> bool {
        matches!(self, Trigger::OnKeyDown(k) if *k == key)
    }
}

/// What a rule does when it fires.
#[derive(Clone, Debug)]
pub enum Action {
    Tap(Key),
    Spam { key: Key, times: u32 },
}

/// A single "when this, do that".
#[derive(Clone, Debug)]
pub struct Rule {
    pub trigger: Trigger,
    pub action: Action,
}

/// A named set of rules.
#[derive(Clone, Debug)]
pub struct Profile {
    pub name: String,
    pub rules: Vec<Rule>,
}

// ────────────────────────── ports (the seams) ──────────────────────────────

/// Inbound: where canonical input events come from.
pub trait InputSource {
    fn next_event(&mut self) -> Option<InputEvent>;
}

/// Outbound: where output commands go — i.e. the injection backend.
pub trait OutputSink {
    fn emit(&mut self, command: OutputCommand);
}

/// Outbound: querying the screen / session, for conditional rules.
pub trait Perception {
    fn active_window_title(&self) -> Option<String>;
}

/// Outbound: loading and saving profiles.
pub trait ProfileStore {
    fn load_active(&self) -> Result<Profile>;
}

/// Outbound: injected timing, so pacing is deterministic and testable.
pub trait Clock {
    fn sleep_for(&self, duration: Duration);
}

/// Inbound: imperative commands from any front-end (GUI, CLI, IPC).
pub trait ControlApi {
    fn poll_command(&mut self) -> Option<ControlCommand>;
}

#[derive(Clone, Copy, Debug)]
pub enum ControlCommand {
    Shutdown,
}

/// A chosen input backend: its capture half and its injection half, already
/// selected at runtime. Both are trait objects, so the concrete backend can
/// vary (architecture §7) without the engine ever knowing which one is active.
pub struct InputBackend {
    pub source: Box<dyn InputSource>,
    pub sink: Box<dyn OutputSink>,
}

// ───────────────────────────── errors ──────────────────────────────────────

#[derive(Debug)]
pub enum Error {
    ProfileLoad(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::ProfileLoad(why) => write!(f, "could not load the active profile: {why}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

// ──────────────────────────── the engine ───────────────────────────────────

/// The heart. Holds its ports as trait objects and does one thing: wire
/// input → rules → output on the injected clock. Construct via [`Engine::builder`].
pub struct Engine {
    input: Box<dyn InputSource>,
    output: Box<dyn OutputSink>,
    profiles: Box<dyn ProfileStore>,
    clock: Box<dyn Clock>,
    perception: Box<dyn Perception>,
    control: Box<dyn ControlApi>,
    active_profile: Option<Profile>,
}

impl Engine {
    pub fn builder() -> EngineBuilder<Missing, Missing, Missing, Missing> {
        EngineBuilder {
            input_source: Missing,
            output_sink: Missing,
            profiles: Missing,
            clock: Missing,
            perception: Box::new(NoPerception),
            control: Box::new(NoControl),
        }
    }

    pub fn load_active_profile(&mut self) -> Result<()> {
        let profile = self.profiles.load_active()?;
        println!("loaded profile: {}", profile.name);
        self.active_profile = Some(profile);
        Ok(())
    }

    pub fn run_until_shutdown(mut self) -> Result<()> {
        if let Some(title) = self.perception.active_window_title() {
            println!("focused window: {title}");
        }
        while let Some(event) = self.input.next_event() {
            if let Some(ControlCommand::Shutdown) = self.control.poll_command() {
                break;
            }
            self.handle(event);
        }
        println!("shutting down cleanly");
        Ok(())
    }

    fn handle(&mut self, event: InputEvent) {
        let InputEvent::KeyDown(key) = event else { return };
        let Some(profile) = self.active_profile.as_ref() else { return };
        // Collect the matching actions first so the immutable borrow of the
        // profile ends before we mutably drive the output sink below.
        let firing: Vec<Action> = profile
            .rules
            .iter()
            .filter(|rule| rule.trigger.matches_key_down(key))
            .map(|rule| rule.action.clone())
            .collect();
        for action in firing {
            self.perform(action);
        }
    }

    fn perform(&mut self, action: Action) {
        match action {
            Action::Tap(key) => {
                self.output.emit(OutputCommand::PressKey(key));
                self.output.emit(OutputCommand::ReleaseKey(key));
            }
            Action::Spam { key, times } => {
                for _ in 0..times {
                    self.output.emit(OutputCommand::PressKey(key));
                    self.output.emit(OutputCommand::ReleaseKey(key));
                    self.clock.sleep_for(Duration::from_millis(10));
                }
            }
        }
    }
}

// Default null-object ports, used unless the builder overrides them.
struct NoPerception;
impl Perception for NoPerception {
    fn active_window_title(&self) -> Option<String> {
        None
    }
}

struct NoControl;
impl ControlApi for NoControl {
    fn poll_command(&mut self) -> Option<ControlCommand> {
        None
    }
}

// ─────────────── typestate builder (compile-time completeness) ──────────────

/// A required slot that has not been filled yet.
pub struct Missing;
/// A required slot that has been filled with a `T`.
pub struct Set<T>(T);

/// Builds an [`Engine`]. Each required port is a type parameter that starts as
/// [`Missing`] and flips to [`Set`] once wired. `build` exists ONLY when all
/// four are `Set`, so forgetting one is a compile error, not a runtime panic.
/// A derive macro (e.g. `typed-builder`) can generate this; it is spelled out
/// here so the mechanism is visible.
pub struct EngineBuilder<S, K, P, C> {
    input_source: S,
    output_sink: K,
    profiles: P,
    clock: C,
    perception: Box<dyn Perception>,
    control: Box<dyn ControlApi>,
}

impl<S, K, P, C> EngineBuilder<S, K, P, C> {
    pub fn reading_input_from(
        self,
        source: Box<dyn InputSource>,
    ) -> EngineBuilder<Set<Box<dyn InputSource>>, K, P, C> {
        EngineBuilder {
            input_source: Set(source),
            output_sink: self.output_sink,
            profiles: self.profiles,
            clock: self.clock,
            perception: self.perception,
            control: self.control,
        }
    }

    pub fn injecting_output_through(
        self,
        sink: Box<dyn OutputSink>,
    ) -> EngineBuilder<S, Set<Box<dyn OutputSink>>, P, C> {
        EngineBuilder {
            input_source: self.input_source,
            output_sink: Set(sink),
            profiles: self.profiles,
            clock: self.clock,
            perception: self.perception,
            control: self.control,
        }
    }

    pub fn storing_profiles_in(
        self,
        store: impl ProfileStore + 'static,
    ) -> EngineBuilder<S, K, Set<Box<dyn ProfileStore>>, C> {
        EngineBuilder {
            input_source: self.input_source,
            output_sink: self.output_sink,
            profiles: Set(Box::new(store)),
            clock: self.clock,
            perception: self.perception,
            control: self.control,
        }
    }

    pub fn scheduled_by(
        self,
        clock: impl Clock + 'static,
    ) -> EngineBuilder<S, K, P, Set<Box<dyn Clock>>> {
        EngineBuilder {
            input_source: self.input_source,
            output_sink: self.output_sink,
            profiles: self.profiles,
            clock: Set(Box::new(clock)),
            perception: self.perception,
            control: self.control,
        }
    }

    // Optional ports — sane defaults are used unless these are called.
    pub fn querying_the_screen_with(mut self, perception: impl Perception + 'static) -> Self {
        self.perception = Box::new(perception);
        self
    }

    pub fn accepting_commands_over(mut self, control: impl ControlApi + 'static) -> Self {
        self.control = Box::new(control);
        self
    }
}

// `build` is implemented ONLY for the fully-wired shape.
impl
    EngineBuilder<
        Set<Box<dyn InputSource>>,
        Set<Box<dyn OutputSink>>,
        Set<Box<dyn ProfileStore>>,
        Set<Box<dyn Clock>>,
    >
{
    pub fn build(self) -> Engine {
        Engine {
            input: self.input_source.0,
            output: self.output_sink.0,
            profiles: self.profiles.0,
            clock: self.clock.0,
            perception: self.perception,
            control: self.control,
            active_profile: None,
        }
    }
}
