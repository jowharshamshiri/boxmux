//! Starting runs for boxes, choices and key handlers, and applying their output to streams.

use super::confirm::OPTION_VARIABLE;
use super::event::{RunEvent, RunOutcome};
use super::executor::{ActiveRun, RunSpec};
use super::{terminal_size, Runtime};
use crate::model::choice::{Choice, ChoiceOutput};
use crate::model::common::ExecutionMode;
use crate::model::stream::{RunId, RunOrigin, Stream, StreamStatus};
use crate::runtime::display::Display;
use crate::socket::protocol::{Notification, ProcessEnd};

impl<D: Display> Runtime<D> {
    /// Starts a run whose output goes to the stream for `spec.origin` in `spec.target_box`.
    ///
    /// A terminal (`Pty`) run, or a run whose tab is already open, writes to its tab from the
    /// start. Any other run opens its tab only when its first output arrives, so a run that
    /// prints nothing leaves the box as it was. `reveal` makes the tab the visible one: at once
    /// when it is open from the start, otherwise when it opens. A terminal takes the size of its
    /// box in the box's own layout, shown or not, at the screen's current size. Fails when the
    /// target box is in no layout or a run for the same origin is still active.
    pub(super) fn start_run(
        &mut self,
        mut spec: RunSpec,
        label: &str,
        reveal: bool,
        append: bool,
    ) -> Result<RunId, String> {
        if let Some(active) = self.executor.run_for_origin(&spec.origin) {
            return Err(format!("{} is still running", active));
        }
        let no_box = || format!("there is no box '{}'", spec.target_box);
        let terminal = spec.mode == ExecutionMode::Pty;
        if terminal {
            let box_bounds = self
                .ctx
                .app
                .box_bounds(&spec.target_box)
                .ok_or_else(no_box)?;
            spec.terminal_size = Some(terminal_size(&box_bounds).ok_or_else(|| {
                format!("box '{}' is too small to show a terminal", spec.target_box)
            })?);
        }
        let target = self
            .ctx
            .app
            .get_muxbox_by_id(&spec.target_box)
            .ok_or_else(no_box)?;
        let stream_id = spec.origin.stream_id(&spec.target_box);
        let tab_open = terminal || target.streams.contains_key(&stream_id);
        let run = self.executor.start(spec.clone(), stream_id.clone())?;

        let pending = PendingTab {
            label: label.to_string(),
            reveal,
        };
        if tab_open {
            let active = self.executor.get(run).expect("the run was just started");
            let stream = open_run_tab(&mut self.ctx.app, run, active, &pending)
                .expect("the target box was found above");
            if spec.mode == ExecutionMode::Thread && !append || terminal {
                stream.content.clear();
            }
        } else {
            self.untabbed.insert(run, pending);
        }
        self.set_choice_waiting(&spec.origin, true);
        self.last_spec.insert(stream_id, spec);
        self.dirty = true;
        Ok(run)
    }

    /// Runs the box's own `script` into its output tab.
    pub(super) fn start_box_script(&mut self, box_id: &str, reveal: bool) -> Result<RunId, String> {
        let muxbox = self
            .ctx
            .app
            .get_muxbox_by_id(box_id)
            .ok_or_else(|| format!("there is no box '{}'", box_id))?;
        let script = muxbox
            .script
            .clone()
            .ok_or_else(|| format!("box '{}' has no script", box_id))?;
        let target_box = muxbox
            .redirect_output
            .clone()
            .unwrap_or_else(|| box_id.to_string());
        let label = if target_box == box_id {
            muxbox
                .streams
                .get(
                    &RunOrigin::BoxScript {
                        box_id: box_id.to_string(),
                    }
                    .stream_id(box_id),
                )
                .map(|s| s.label.clone())
                .unwrap_or_else(|| "Output".to_string())
        } else {
            muxbox.title.clone().unwrap_or_else(|| box_id.to_string())
        };
        let append = muxbox.append_output.unwrap_or(false);
        let mode = muxbox.execution_mode;
        self.start_run(
            RunSpec {
                origin: RunOrigin::BoxScript {
                    box_id: box_id.to_string(),
                },
                target_box,
                script,
                mode,
                terminal_size: None,
                environment: Vec::new(),
                input: None,
            },
            &label,
            reveal,
            append,
        )
    }

    /// Activates a choice of `box_id`: selects it, tells the subscribers, and copies its text, if
    /// it is a copy choice, or runs its script, if it has one, or first asks its confirmation,
    /// when it declares one. A choice whose previous run is still active is not started again,
    /// nor asked about; a PTY choice brings its session into view instead.
    pub(super) fn activate_choice(&mut self, box_id: &str, choice_id: &str) {
        let Some(muxbox) = self.ctx.app.get_muxbox_by_id_mut(box_id) else {
            return;
        };
        if let Some(choices) = muxbox
            .choices_stream_mut()
            .and_then(|stream| stream.choices.as_mut())
        {
            for choice in choices.iter_mut() {
                choice.selected = choice.id == choice_id;
            }
        }
        self.dirty = true;
        let Some(choice) = muxbox.choice_mut(choice_id).map(|c| c.clone()) else {
            return;
        };
        self.publish(Notification::ChoiceSelected {
            box_id: box_id.to_string(),
            choice_id: choice_id.to_string(),
            emit: choice.emit.clone(),
        });
        if let Some(text) = choice.copied_text() {
            self.copy_text(&text);
            return;
        }
        if choice.script.is_none() {
            return;
        }
        let origin = RunOrigin::Choice {
            box_id: box_id.to_string(),
            choice_id: choice_id.to_string(),
        };
        let target_box = choice
            .redirect_output
            .clone()
            .unwrap_or_else(|| box_id.to_string());
        let terminal = choice.execution_mode.is_pty();
        if let Some(run) = self.executor.run_for_origin(&origin) {
            // Already running: not started a second time. A terminal is a session to type
            // into, so it is brought into view.
            if terminal {
                let stream_id = origin.stream_id(&target_box);
                if let Some(target) = self.ctx.app.get_muxbox_by_id_mut(&target_box) {
                    target.switch_to_stream(&stream_id);
                }
            }
            log::debug!("choice '{}' is still running as {}", choice_id, run);
            return;
        }
        match &choice.confirm {
            Some(confirm) => self.open_confirmation(box_id, &choice, confirm),
            None => self.start_choice(box_id, &choice, None),
        }
    }

    /// Runs the script of `choice` of `box_id`, with `option`, the answer its confirmation was
    /// given, in `BOXMUX_OPTION`. The tab of a text run opens when output arrives and is not
    /// shown; a PTY choice's terminal opens and is shown at once; the output of a choice with
    /// `output: none` is discarded.
    pub(super) fn start_choice(&mut self, box_id: &str, choice: &Choice, option: Option<&str>) {
        let Some(script) = choice.script.clone() else {
            return;
        };
        let choice_id = choice.id.as_str();
        let origin = RunOrigin::Choice {
            box_id: box_id.to_string(),
            choice_id: choice_id.to_string(),
        };
        let environment = option
            .map(|option| vec![(OPTION_VARIABLE.to_string(), option.to_string())])
            .unwrap_or_default();
        if choice.output == ChoiceOutput::None {
            match self.start_discarded_run(origin.clone(), script, environment) {
                Ok(_) => self.set_choice_waiting(&origin, true),
                Err(e) => self.notify(format!("choice '{}': {}", choice_id, e), true),
            }
            return;
        }
        let target_box = choice
            .redirect_output
            .clone()
            .unwrap_or_else(|| box_id.to_string());
        let terminal = choice.execution_mode.is_pty();
        let label = choice.label().to_string();
        let result = self.start_run(
            RunSpec {
                origin,
                target_box,
                script,
                mode: choice.execution_mode,
                terminal_size: None,
                environment,
                input: None,
            },
            &label,
            // A choice's output never takes the box's view; its terminal does.
            terminal,
            choice.append_output.unwrap_or(false),
        );
        if let Err(e) = result {
            self.notify(format!("choice '{}': {}", choice_id, e), true);
        }
    }

    /// Runs an `on_keypress` handler of a box into the box (or its `redirect_output`).
    pub(super) fn start_box_keypress(&mut self, box_id: &str, key: &str, script: Vec<String>) {
        let Some(muxbox) = self.ctx.app.get_muxbox_by_id(box_id) else {
            return;
        };
        let target_box = muxbox
            .redirect_output
            .clone()
            .unwrap_or_else(|| box_id.to_string());
        let append = muxbox.append_output.unwrap_or(false);
        let result = self.start_run(
            RunSpec {
                origin: RunOrigin::Keypress {
                    box_id: box_id.to_string(),
                    key: key.to_string(),
                },
                target_box,
                script,
                mode: ExecutionMode::Thread,
                terminal_size: None,
                environment: Vec::new(),
                input: None,
            },
            key,
            true,
            append,
        );
        if let Err(e) = result {
            self.notify(format!("key {} in box '{}': {}", key, box_id, e), true);
        }
    }

    /// Runs an app- or layout-level `on_keypress` handler, its output discarded.
    pub(super) fn start_global_keypress(&mut self, scope: &str, key: &str, script: Vec<String>) {
        let origin = RunOrigin::GlobalKeypress {
            scope: scope.to_string(),
            key: key.to_string(),
        };
        if self.executor.run_for_origin(&origin).is_some() {
            return;
        }
        if let Err(e) = self.start_discarded_run(origin, script, Vec::new()) {
            self.notify(format!("key {}: {}", key, e), true);
        }
    }

    /// Starts a run whose output is discarded: it opens no tab anywhere, and a failure is told in
    /// a notice when it ends.
    fn start_discarded_run(
        &mut self,
        origin: RunOrigin,
        script: Vec<String>,
        environment: Vec<(String, String)>,
    ) -> Result<RunId, String> {
        let spec = RunSpec {
            origin,
            target_box: String::new(),
            script,
            mode: ExecutionMode::Immediate,
            terminal_size: None,
            environment,
            input: None,
        };
        self.executor.start(spec, String::new())
    }

    /// Marks the choice `origin` names as running, or no longer running, when its box still has it.
    fn set_choice_waiting(&mut self, origin: &RunOrigin, waiting: bool) {
        if let RunOrigin::Choice { box_id, choice_id } = origin {
            if let Some(choice) = self
                .ctx
                .app
                .get_muxbox_by_id_mut(box_id)
                .and_then(|b| b.choice_mut(choice_id))
            {
                choice.waiting = waiting;
            }
        }
        self.dirty = true;
    }

    pub(super) fn handle_run_event(&mut self, event: RunEvent) {
        match event {
            RunEvent::Output { run, text } => {
                let Some((box_id, stream_id)) = self.run_target(run) else {
                    return;
                };
                if let Some(tab) = self.untabbed.remove(&run) {
                    if let Some(active) = self.executor.get(run) {
                        open_run_tab(&mut self.ctx.app, run, active, &tab);
                    }
                }
                let lines = crate::text::sanitize_output(&text);
                let held = self.holds_still(&box_id);
                if let Some(muxbox) = self.ctx.app.get_muxbox_by_id_mut(&box_id) {
                    if let Some(stream) = muxbox.streams.get_mut(&stream_id) {
                        stream.content.extend(lines);
                    }
                    follow_output(muxbox, &stream_id, held);
                }
                self.dirty = true;
            }
            RunEvent::TerminalUpdated { run } => self.refresh_terminal(run),
            RunEvent::Finished {
                run,
                output,
                outcome,
            } => self.finish_run(run, output, outcome),
        }
    }

    /// The box and stream a run writes to, while both exist.
    fn run_target(&self, run: RunId) -> Option<(String, String)> {
        let active = self.executor.get(run)?;
        if active.target_box.is_empty() {
            return None;
        }
        Some((active.target_box.clone(), active.stream_id.clone()))
    }

    /// Copies a PTY session's screen into its stream.
    fn refresh_terminal(&mut self, run: RunId) {
        let Some(active) = self.executor.get(run) else {
            return;
        };
        let Some(session) = active.pty() else {
            return;
        };
        let snapshot = session.snapshot();
        let (box_id, stream_id) = (active.target_box.clone(), active.stream_id.clone());
        let held = self.holds_still(&box_id);
        if let Some(muxbox) = self.ctx.app.get_muxbox_by_id_mut(&box_id) {
            if let Some(stream) = muxbox.streams.get_mut(&stream_id) {
                stream.content = snapshot.lines;
                stream.origins = snapshot.origins;
                if let Some(title) = snapshot.title.filter(|t| !t.trim().is_empty()) {
                    stream.label = title;
                }
            }
            follow_output(muxbox, &stream_id, held);
        }
        for write in snapshot.clipboard {
            let copied = write.and_then(|text| {
                self.display
                    .copy_to_clipboard(&text)
                    .map(|()| text)
                    .map_err(|e| e.to_string())
            });
            match copied {
                Ok(text) => self.notify(
                    format!("{} copied {}", box_id, what_was_copied(&text)),
                    false,
                ),
                Err(why) => self.notify(
                    format!("{} cannot copy to the clipboard: {}", box_id, why),
                    true,
                ),
            }
        }
        self.dirty = true;
    }

    fn finish_run(&mut self, run: RunId, output: Option<String>, outcome: RunOutcome) {
        // The final screen of a PTY session is copied before the session is dropped.
        self.refresh_terminal(run);
        let Some(active) = self.executor.finish(run) else {
            return;
        };
        let status = if active.stop_requested {
            StreamStatus::Killed
        } else {
            match &outcome {
                RunOutcome::Exited(code) => StreamStatus::Exited(*code),
                RunOutcome::Signaled(signal) => {
                    StreamStatus::Failed(format!("ended by signal {}", signal))
                }
                RunOutcome::Failed(reason) => StreamStatus::Failed(reason.clone()),
            }
        };
        self.set_choice_waiting(&active.origin, false);
        if let Some(box_id) = active.origin.source_box() {
            let choice_id = match &active.origin {
                RunOrigin::Choice { choice_id, .. } => Some(choice_id.clone()),
                _ => None,
            };
            let end = if active.stop_requested {
                ProcessEnd::Stopped
            } else {
                match &outcome {
                    RunOutcome::Exited(code) => ProcessEnd::Exited { code: *code },
                    RunOutcome::Signaled(signal) => ProcessEnd::Signaled { signal: *signal },
                    RunOutcome::Failed(reason) => ProcessEnd::Failed {
                        error: reason.clone(),
                    },
                }
            };
            self.publish(Notification::ProcessEnded {
                box_id: box_id.to_string(),
                choice_id,
                end,
            });
        }
        if let RunOrigin::TextField { box_id } = &active.origin {
            self.finish_sending(run, box_id, &status, output);
            return;
        }
        if active.target_box.is_empty() {
            // The output was discarded: only a failure is told.
            if status.is_error() {
                self.notify(
                    format!(
                        "{} {}",
                        describe_origin(&active.origin),
                        describe_failure(&status)
                    ),
                    true,
                );
            }
            return;
        }

        let append = self.append_mode(&active.origin);
        // A run that has printed nothing has no tab: output at its end opens one, and a
        // failure with nothing printed is told in a notice instead.
        let mut has_tab = true;
        let mut saved_content = None;
        if let Some(tab) = self.untabbed.remove(&run) {
            if output.as_ref().is_some_and(|output| !output.is_empty()) {
                open_run_tab(&mut self.ctx.app, run, &active, &tab);
            } else {
                has_tab = false;
                if matches!(active.origin, RunOrigin::BoxScript { .. }) {
                    // `save_in_file` holds what the run printed: nothing.
                    saved_content = Some(String::new());
                }
                if status.is_error() {
                    self.notify(
                        format!(
                            "{} printed nothing and {}",
                            describe_origin(&active.origin),
                            describe_failure(&status)
                        ),
                        true,
                    );
                }
            }
        }
        let held = self.holds_still(&active.target_box);
        if let Some(muxbox) = self
            .ctx
            .app
            .get_muxbox_by_id_mut(&active.target_box)
            .filter(|_| has_tab)
        {
            if let Some(stream) = muxbox.streams.get_mut(&active.stream_id) {
                if let Some(output) = output {
                    let lines = crate::text::sanitize_output(&output);
                    if append {
                        stream.content.extend(lines);
                    } else {
                        stream.content = lines;
                    }
                }
                stream.status = status;
                if stream.run == Some(run) {
                    stream.run = None;
                }
                if matches!(active.origin, RunOrigin::BoxScript { .. }) && !stream.terminal {
                    saved_content = Some(stream.content.join("\n"));
                }
            }
            follow_output(muxbox, &active.stream_id, held);
        }
        if let (Some(content), RunOrigin::BoxScript { box_id }) = (saved_content, &active.origin) {
            self.save_output_to_file(box_id, &content);
        }
        if let Some(spec) = self.restart_after_stop.remove(&active.stream_id) {
            let label = self.stream_label(&spec.target_box, &active.stream_id);
            if let Err(e) = self.start_run(spec, &label, true, append) {
                self.notify(format!("cannot restart: {}", e), true);
            }
        }
        self.dirty = true;
    }

    fn stream_label(&self, box_id: &str, stream_id: &str) -> String {
        self.ctx
            .app
            .get_muxbox_by_id(box_id)
            .and_then(|b| b.streams.get(stream_id))
            .map(|s| s.label.clone())
            .unwrap_or_else(|| "Output".to_string())
    }

    /// Whether output of runs for `origin` is appended to (rather than replacing) the stream.
    fn append_mode(&self, origin: &RunOrigin) -> bool {
        match origin {
            RunOrigin::BoxScript { box_id } | RunOrigin::Keypress { box_id, .. } => self
                .ctx
                .app
                .get_muxbox_by_id(box_id)
                .and_then(|b| b.append_output)
                .unwrap_or(false),
            RunOrigin::Choice { box_id, choice_id } => self
                .ctx
                .app
                .get_muxbox_by_id(box_id)
                .and_then(|b| b.choices.as_ref())
                .and_then(|choices| choices.iter().find(|c| &c.id == choice_id))
                .and_then(|c| c.append_output)
                .unwrap_or(false),
            RunOrigin::SocketSpawn { .. }
            | RunOrigin::TextField { .. }
            | RunOrigin::GlobalKeypress { .. } => false,
        }
    }

    /// Writes a box's script output to its `save_in_file`, relative to the configuration file.
    fn save_output_to_file(&mut self, box_id: &str, content: &str) {
        let Some(target) = self
            .ctx
            .app
            .get_muxbox_by_id(box_id)
            .and_then(|b| b.save_in_file.clone())
        else {
            return;
        };
        let mut path = std::path::PathBuf::from(&target);
        if path.is_relative() {
            if let Some(dir) = self.ctx.yaml_file_path.as_ref().and_then(|p| p.parent()) {
                path = dir.join(path);
            }
        }
        let mut text = content.to_string();
        text.push('\n');
        if let Err(e) = std::fs::write(&path, crate::utils::strip_ansi_codes(&text)) {
            self.notify(
                format!(
                    "box '{}': cannot save output to '{}': {}",
                    box_id,
                    path.display(),
                    e
                ),
                true,
            );
        }
    }

    /// Stops every run that targets or was started by `box_id`: the box is gone.
    pub(super) fn stop_runs_of_box(&mut self, box_id: &str) {
        let runs: Vec<RunId> = self
            .executor
            .runs()
            .filter(|(_, run)| run.target_box == box_id || run.origin.source_box() == Some(box_id))
            .map(|(id, _)| *id)
            .collect();
        for run in runs {
            self.executor.stop(run);
        }
    }

    /// Stops the runs that belong to `box_id`'s definition, as a box replaced by a new one of the same id: its own
    /// script's runs, and every terminal shown in it, whose screen is sized to the box. The runs its choices and key
    /// handlers started are the user's acts and go on (`runs_kept_by_replacing`).
    pub(super) fn stop_definition_runs_of_box(&mut self, box_id: &str) {
        let runs: Vec<RunId> = self
            .executor
            .runs()
            .filter(|(_, run)| belongs_to_definition(run, box_id))
            .map(|(id, _)| *id)
            .collect();
        for run in runs {
            self.executor.stop(run);
        }
    }

    /// The runs that go on when `box_id` is replaced by a new box of the same id, each with its origin and the stream
    /// it writes to: every run that targets or was started by the box but its definition's
    /// (`stop_definition_runs_of_box`) — a choice pressed, a key handled —, whose output reaches the replacement.
    pub(super) fn runs_kept_by_replacing(
        &self,
        box_id: &str,
    ) -> Vec<(RunId, RunOrigin, String, String)> {
        self.executor
            .runs()
            .filter(|(_, run)| run.target_box == box_id || run.origin.source_box() == Some(box_id))
            .filter(|(_, run)| !belongs_to_definition(run, box_id))
            .map(|(id, run)| {
                (
                    *id,
                    run.origin.clone(),
                    run.target_box.clone(),
                    run.stream_id.clone(),
                )
            })
            .collect()
    }
}

/// Whether `run` belongs to the definition of box `box_id`: the box's own script, or a terminal shown in it.
fn belongs_to_definition(run: &ActiveRun, box_id: &str) -> bool {
    matches!(&run.origin, RunOrigin::BoxScript { box_id: source } if source == box_id)
        || (run.mode == ExecutionMode::Pty && run.target_box == box_id)
}

/// The tab a text run opens when its first output arrives.
pub(super) struct PendingTab {
    pub label: String,
    /// Whether the tab becomes the box's visible tab when it opens.
    pub reveal: bool,
}

/// Opens the tab of run `run`, or takes over the one its origin already has, and marks it
/// running; with `tab.reveal` it becomes the visible tab. `None` when the run's box is gone.
fn open_run_tab<'a>(
    app: &'a mut crate::model::app::App,
    run: RunId,
    active: &ActiveRun,
    tab: &PendingTab,
) -> Option<&'a mut Stream> {
    let terminal = active.mode == ExecutionMode::Pty;
    let target = app.get_muxbox_by_id_mut(&active.target_box)?;
    target.stream_for_origin(&active.origin, &tab.label, terminal);
    if tab.reveal {
        target.selected_stream_id = Some(active.stream_id.clone());
        // Scroll the tab bar so the revealed tab is the first one shown; the renderer keeps
        // the offset within the bar's range.
        target.tab_scroll_offset = target.get_active_tab_index();
    }
    let stream = target
        .streams
        .get_mut(&active.stream_id)
        .expect("the stream was created above");
    stream.run = Some(run);
    stream.status = StreamStatus::Running;
    stream.terminal = terminal;
    stream.emulator = active.pty().map(|session| session.emulator().clone());
    Some(stream)
}

/// What started a run, as a notice names it.
fn describe_origin(origin: &RunOrigin) -> String {
    match origin {
        RunOrigin::BoxScript { box_id } => format!("the script of box '{}'", box_id),
        RunOrigin::Choice { box_id, choice_id } => {
            format!("choice '{}' of box '{}'", choice_id, box_id)
        }
        RunOrigin::Keypress { box_id, key } => {
            format!("the {} handler of box '{}'", key, box_id)
        }
        RunOrigin::SocketSpawn { box_id } => format!("the process spawned in box '{}'", box_id),
        RunOrigin::TextField { box_id } => format!("the script of text field '{}'", box_id),
        RunOrigin::GlobalKeypress { key, .. } => format!("the {} handler", key),
    }
}

/// How a failed run ended, as a notice says it.
fn describe_failure(status: &StreamStatus) -> String {
    match status {
        StreamStatus::Exited(code) => format!("exited with code {}", code),
        StreamStatus::Failed(reason) => format!("failed: {}", reason),
        StreamStatus::Idle | StreamStatus::Running | StreamStatus::Killed => {
            unreachable!("only a failed status is described, not {:?}", status)
        }
    }
}

/// How a run ended that did not do what it was for, whatever its status.
pub(super) fn describe_end(status: &StreamStatus) -> String {
    match status {
        StreamStatus::Killed => "its script was stopped".to_string(),
        status => format!("its script {}", describe_failure(status)),
    }
}

/// Keeps the newest output in view: boxes with `auto_scroll_bottom`, and terminal streams,
/// scroll to the bottom when their visible stream changes. One `held` still for a reader who is
/// selecting text in it does not.
fn follow_output(muxbox: &mut crate::MuxBox, stream_id: &str, held: bool) {
    let visible = muxbox
        .get_selected_stream()
        .is_some_and(|s| s.id == stream_id);
    let terminal = muxbox.streams.get(stream_id).is_some_and(|s| s.terminal);
    if visible && !held && (muxbox.auto_scroll_bottom == Some(true) || terminal) {
        muxbox.vertical_scroll = Some(100.0);
    }
}

/// What a notice says was copied: the text itself, quoted, when it is one line; how many lines
/// otherwise.
pub(super) fn what_was_copied(text: &str) -> String {
    match text.lines().count() {
        0 | 1 => format!("\"{}\"", text),
        lines => format!("{} lines", lines),
    }
}
