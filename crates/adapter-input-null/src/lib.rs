//! A dependency-free stand-in backend so the whole engine runs without touching
//! any OS input layer. It implements the same `InputSource` + `OutputSink` ports
//! a real evdev/uinput or SendInput backend will implement (architecture §7).

use domain::{InputBackend, InputEvent, Key, OutputCommand, OutputSink, InputSource};

/// Open the null backend, ready to be handed to `Engine::builder()`.
pub fn open() -> InputBackend {
    InputBackend {
        source: Box::new(ScriptedSource::new()),
        sink: Box::new(PrintingSink),
    }
}

/// Replays a short fixed script of input events, then stops (returns `None`),
/// which the engine treats as shutdown.
struct ScriptedSource {
    remaining: std::vec::IntoIter<InputEvent>,
}

impl ScriptedSource {
    fn new() -> Self {
        let script = vec![
            InputEvent::KeyDown(Key(30)), // 'a'
            InputEvent::KeyDown(Key(30)), // 'a' again
        ];
        Self {
            remaining: script.into_iter(),
        }
    }
}

impl InputSource for ScriptedSource {
    fn next_event(&mut self) -> Option<InputEvent> {
        self.remaining.next()
    }
}

/// Prints whatever the engine decides to inject, so you can see it working.
struct PrintingSink;

impl OutputSink for PrintingSink {
    fn emit(&mut self, command: OutputCommand) {
        println!("  emit  {command:?}");
    }
}
