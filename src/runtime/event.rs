//! The events every background thread sends to the runtime loop, which is the only owner of
//! application state.

use crate::model::stream::RunId;
use crate::platform::ProcessSignal;
use crate::socket::protocol::{Notification, Reply, SocketFunction};
use crossbeam_channel::{Receiver, Sender};

#[derive(Debug)]
pub enum Event {
    /// A terminal event read by the input thread.
    Input(crossterm::event::Event),
    /// Terminal events that came together, from a console that reports a paste as key presses.
    Burst(Vec<crossterm::event::Event>),
    /// The input thread stopped because reading the terminal failed.
    InputFailed(String),
    /// A process signal (or the Windows console equivalent).
    Signal(ProcessSignal),
    /// A command from the control socket, answered through `reply`.
    Socket {
        function: SocketFunction,
        reply: Sender<Reply>,
    },
    /// A control socket connection subscribed to the events: `events` takes the queue it reads
    /// them from.
    Subscribe {
        events: Sender<Receiver<Notification>>,
    },
    /// Progress of a running script or PTY session.
    Run(RunEvent),
    /// A change to a file or folder a file box watches, as the platform reports it.
    Files(notify::Result<notify::Event>),
}

#[derive(Debug)]
pub enum RunEvent {
    /// Complete lines of output from a `Thread` run, as they arrive.
    Output { run: RunId, text: String },
    /// The screen of a PTY session changed.
    TerminalUpdated { run: RunId },
    /// The run ended. `output` holds the whole output of an `Immediate` run.
    Finished {
        run: RunId,
        output: Option<String>,
        outcome: RunOutcome,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOutcome {
    /// The process exited with this code.
    Exited(i32),
    /// The process was ended by this signal.
    Signaled(i32),
    /// The process could not be started or waited for.
    Failed(String),
}
