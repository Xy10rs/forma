use crate::app_data::{
    AppData, Variable, decode_records, display_value, encode_records, new_record, parse_value,
};
use crate::i18n::{in_language, tr};
use crate::model::EventKind;
use crate::model::*;
use crate::record_list::{RecordAction, RecordList};
use gtk::{gio, glib, prelude::*};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

pub type TraceCallback = Rc<dyn Fn(usize, usize, &str, &str)>;

fn trace(callback: &Option<TraceCallback>, page: usize, node: usize, stage: &str, value: &str) {
    if let Some(callback) = callback {
        let mut short: String = value.chars().take(512).collect();
        if short.len() < value.len() {
            short.push('…');
        }
        callback(page, node, stage, &short);
    }
}

/// A budget follows one user/startup event through variable observers, code,
/// and delays. Implicit cycles through shared variables cannot restart it.
struct Chain {
    remaining: Cell<usize>,
    bytes: Cell<usize>,
}
impl Chain {
    fn new() -> Rc<Self> {
        Rc::new(Self {
            remaining: Cell::new(512),
            bytes: Cell::new(MAX_EVENT_BYTES),
        })
    }
    fn reserve(&self, bytes: usize) -> bool {
        if self.remaining.get() == 0 || bytes > self.bytes.get() {
            return false;
        }
        self.remaining.set(self.remaining.get() - 1);
        self.bytes.set(self.bytes.get() - bytes);
        true
    }
}
struct Signal {
    page: usize,
    node: usize,
    work: Work,
    value: String,
    chain: Rc<Chain>,
    cost: usize,
}
enum Work {
    Graph(Outlet),
    Event(EventKind, bool),
    Action(ActionRule, Rc<Cell<bool>>),
    Binding(PropertyKind),
}
struct CodeJob {
    token: u64,
    index: usize,
    kind: usize,
    source: String,
    value: String,
}
type CodeResult = (u64, usize, Result<String, String>);
type SessionList = (gtk::ListBox, Rc<RefCell<VecDeque<usize>>>);
struct PageRuntime {
    graph: Rc<Page>,
    texts: RefCell<Vec<String>>,
    widgets: Vec<Option<gtk::Widget>>,
    lists: Vec<Option<SessionList>>,
    records: BTreeMap<usize, Rc<RecordList>>,
    text_buffers: BTreeMap<usize, gtk::TextBuffer>,
    status: gtk::Label,
    graph_state: RefCell<GraphState>,
    jobs: Option<mpsc::SyncSender<CodeJob>>,
    results: RefCell<mpsc::Receiver<CodeResult>>,
    pending_code: RefCell<BTreeMap<u64, Rc<Chain>>>,
    pending_delays: RefCell<BTreeMap<u64, glib::SourceId>>,
    next_token: Cell<u64>,
}
impl PageRuntime {
    fn token(&self) -> u64 {
        let token = self.next_token.get();
        self.next_token.set(token.wrapping_add(1));
        token
    }
}

struct Runtime {
    window: glib::WeakRef<gtk::Window>,
    tabs: glib::WeakRef<gtk::Stack>,
    pages: RefCell<Vec<Rc<PageRuntime>>>,
    data: RefCell<AppData>,
    variables: Vec<Variable>,
    read_only: Option<String>,
    live: bool,
    tracing: Option<TraceCallback>,
    queue: RefCell<VecDeque<Signal>>,
    queued_bytes: Cell<usize>,
    draining: Cell<bool>,
    drain_source: RefCell<Option<glib::SourceId>>,
    cancelled: Arc<AtomicBool>,
    updating_widgets: Cell<bool>,
    navigating: Cell<bool>,
    language: &'static str,
}
impl Runtime {
    fn page(&self, index: usize) -> Option<Rc<PageRuntime>> {
        self.pages.borrow().get(index).cloned()
    }

    fn source(self: &Rc<Self>, page: usize, node: usize, value: String) {
        self.enqueue(page, node, Outlet::Value, value, Chain::new());
    }

    fn event(
        self: &Rc<Self>,
        page: usize,
        node: usize,
        event: EventKind,
        value: String,
        graph: bool,
    ) {
        if self.updating_widgets.get() {
            return;
        }
        if let Some(runtime) = self.page(page) {
            runtime.status.set_visible(false);
        }
        self.enqueue_work(page, node, Work::Event(event, graph), value, Chain::new());
    }

    fn enqueue(
        self: &Rc<Self>,
        page: usize,
        node: usize,
        outlet: Outlet,
        value: String,
        chain: Rc<Chain>,
    ) {
        self.enqueue_work(page, node, Work::Graph(outlet), value, chain);
    }

    fn enqueue_work(
        self: &Rc<Self>,
        page: usize,
        node: usize,
        work: Work,
        value: String,
        chain: Rc<Chain>,
    ) -> bool {
        if self.cancelled.load(Ordering::Relaxed) {
            return false;
        }
        if value.len() > MAX_SIGNAL_BYTES {
            self.show_error(page, node, tr("A signal exceeds the 1 MiB limit."));
            return false;
        }
        let cost = value.len().saturating_add(match &work {
            Work::Action(action, _) => action.value.len().saturating_add(action.target.len()),
            _ => 0,
        });
        if !chain.reserve(cost) {
            self.show_error(page, node, tr("This event chain exceeds its update limit. Check variable feedback connections."));
            return false;
        }
        if self.queue.borrow().len() >= 512
            || cost > MAX_EVENT_BYTES.saturating_sub(self.queued_bytes.get())
        {
            self.show_error(
                page,
                node,
                tr("The application event queue is full. Wait for pending events."),
            );
            return false;
        }
        self.queued_bytes.set(self.queued_bytes.get() + cost);
        self.queue.borrow_mut().push_back(Signal {
            page,
            node,
            work,
            value,
            chain,
            cost,
        });
        self.drain();
        true
    }

    fn drain(self: &Rc<Self>) {
        if self.draining.replace(true) {
            return;
        }
        let started = std::time::Instant::now();
        let mut processed = 0;
        loop {
            let next = self.queue.borrow_mut().pop_front();
            let Some(signal) = next else {
                break;
            };
            self.queued_bytes
                .set(self.queued_bytes.get().saturating_sub(signal.cost));
            if self.cancelled.load(Ordering::Relaxed) {
                break;
            }
            let Some(page) = self.page(signal.page) else {
                continue;
            };
            trace(
                &self.tracing,
                signal.page,
                signal.node,
                "input",
                &signal.value,
            );
            let events = match signal.work {
                Work::Graph(outlet) => {
                    if outlet == Outlet::Value
                        && matches!(page.graph.nodes[signal.node].kind, 3..=6 | 10..=17 | 22 | 24..=28)
                    {
                        self.queue_change(
                            signal.page,
                            signal.node,
                            &signal.value,
                            signal.chain.clone(),
                        );
                    }
                    page.graph.dispatch_from(
                        signal.node,
                        outlet,
                        signal.value,
                        &mut page.graph_state.borrow_mut(),
                    )
                }
                Work::Event(event, graph) => {
                    self.handle_event(
                        signal.page,
                        signal.node,
                        event,
                        signal.value,
                        graph,
                        signal.chain.clone(),
                    );
                    Vec::new()
                }
                Work::Action(action, failed) => {
                    if !failed.get() {
                        if let Err(error) = self.action(
                            signal.page,
                            signal.node,
                            &action,
                            &signal.value,
                            signal.chain.clone(),
                        ) {
                            failed.set(true);
                            self.error(signal.page, signal.node, error, signal.chain.clone());
                        }
                    }
                    Vec::new()
                }
                Work::Binding(property) => {
                    if let Err(error) = self.set_property(
                        signal.page,
                        signal.node,
                        property,
                        &signal.value,
                        false,
                        signal.chain.clone(),
                    ) {
                        self.show_error(signal.page, signal.node, &error);
                    }
                    Vec::new()
                }
            };
            for event in events {
                if self.cancelled.load(Ordering::Relaxed) {
                    break;
                }
                match event {
                    FlowEvent::Processed(index, value) => {
                        trace(&self.tracing, signal.page, index, "result", &value);
                        self.queue_change(signal.page, index, &value, signal.chain.clone());
                    }
                    FlowEvent::Filtered(index) => trace(
                        &self.tracing,
                        signal.page,
                        index,
                        "filtered",
                        tr("Condition did not match"),
                    ),
                    FlowEvent::Latched(index, inlet, value) => trace(
                        &self.tracing,
                        signal.page,
                        index,
                        "latched",
                        &format!("{}: {}", inlet.label(), value),
                    ),
                    FlowEvent::CaughtError(index, error) => {
                        trace(&self.tracing, signal.page, index, "error", &error)
                    }
                    FlowEvent::Error(index, error) => self.show_error(signal.page, index, &error),
                    FlowEvent::Delay(index, value, delay_ms) => {
                        self.delay(signal.page, index, value, delay_ms, signal.chain.clone())
                    }
                    FlowEvent::Value(index, value) => {
                        self.receive(signal.page, index, value, signal.chain.clone())
                    }
                }
            }
            processed += 1;
            if processed >= 32 || started.elapsed() >= std::time::Duration::from_millis(8) {
                break;
            }
        }
        self.draining.set(false);
        if !self.queue.borrow().is_empty()
            && self.drain_source.borrow().is_none()
            && !self.cancelled.load(Ordering::Relaxed)
        {
            let weak = Rc::downgrade(self);
            let source = glib::idle_add_local_once(move || {
                if let Some(runtime) = weak.upgrade() {
                    runtime.drain_source.borrow_mut().take();
                    runtime.drain();
                }
            });
            *self.drain_source.borrow_mut() = Some(source);
        }
    }

    fn find_node(&self, id: &str) -> Result<(usize, usize), String> {
        self.pages
            .borrow()
            .iter()
            .enumerate()
            .find_map(|(page, runtime)| {
                runtime
                    .graph
                    .nodes
                    .iter()
                    .position(|node| node.id == id)
                    .map(|index| (page, index))
            })
            .ok_or_else(|| tr("The target object no longer exists.").into())
    }

    fn queue_change(
        self: &Rc<Self>,
        page_index: usize,
        index: usize,
        value: &str,
        chain: Rc<Chain>,
    ) {
        if self.page(page_index).is_some_and(|page| {
            page.graph.nodes[index]
                .actions
                .iter()
                .any(|action| action.event == EventKind::Change)
        }) {
            self.enqueue_work(
                page_index,
                index,
                Work::Event(EventKind::Change, false),
                value.into(),
                chain,
            );
        }
    }

    fn handle_event(
        self: &Rc<Self>,
        page_index: usize,
        index: usize,
        event: EventKind,
        value: String,
        graph: bool,
        chain: Rc<Chain>,
    ) {
        let Some(page) = self.page(page_index) else {
            return;
        };
        let node = &page.graph.nodes[index];
        trace(&self.tracing, page_index, index, event.label(), &value);
        if matches!(event, EventKind::Change | EventKind::Submit) {
            for binding in node.bindings.iter().filter(|binding| binding.two_way) {
                if let Err(error) = self.write_input(&binding.variable, &value, chain.clone()) {
                    // The control must continue showing the last accepted value
                    // when a persistent write or typed conversion fails.
                    let accepted = self.data.borrow().get(&binding.variable);
                    if let Ok(accepted) = accepted {
                        let _ = self.set_property(
                            page_index,
                            index,
                            binding.property,
                            &display_value(&accepted),
                            false,
                            chain.clone(),
                        );
                    }
                    self.error(page_index, index, error, chain);
                    return;
                }
            }
        }
        let failed = Rc::new(Cell::new(false));
        for action in node.actions.iter().filter(|action| action.event == event) {
            if !self.enqueue_work(
                page_index,
                index,
                Work::Action(action.clone(), failed.clone()),
                value.clone(),
                chain.clone(),
            ) {
                failed.set(true);
                break;
            }
        }
        if graph {
            let value = if node.kind == 7 {
                parse_boolean(&value)
                    .map(|active| switch_value(self.language, active).to_string())
                    .unwrap_or(value)
            } else {
                value
            };
            self.enqueue(page_index, index, Outlet::Value, value, chain);
        }
    }

    fn widget_value(&self, page_index: usize, index: usize) -> Result<String, String> {
        let page = self
            .page(page_index)
            .ok_or_else(|| tr("This application session is closed.").to_string())?;
        let node = &page.graph.nodes[index];
        if matches!(node.kind, 24 | 25 | 28) {
            return self
                .data
                .borrow()
                .get(&node.config.variable)
                .map(|value| display_value(&value));
        }
        if let Some(buffer) = page.text_buffers.get(&index) {
            return Ok(buffer
                .text(&buffer.start_iter(), &buffer.end_iter(), false)
                .into());
        }
        let Some(widget) = &page.widgets[index] else {
            return Ok(node.text.clone());
        };
        if let Some(entry) = widget.downcast_ref::<gtk::Entry>() {
            Ok(entry.text().into())
        } else if let Some(input) = widget.downcast_ref::<gtk::SpinButton>() {
            Ok(number_text(input.value()))
        } else if let Some(toggle) = widget.downcast_ref::<gtk::CheckButton>() {
            Ok(toggle.is_active().to_string())
        } else if let Some(slider) = widget.downcast_ref::<gtk::Scale>() {
            Ok(number_text(slider.value()))
        } else if let Some(dropdown) = widget.downcast_ref::<gtk::DropDown>() {
            Ok(node
                .config
                .options
                .get(dropdown.selected() as usize)
                .cloned()
                .unwrap_or_default())
        } else if let Some(progress) = widget.downcast_ref::<gtk::ProgressBar>() {
            let (minimum, maximum) = numeric_range(node);
            Ok(number_text(
                minimum + (maximum - minimum) * progress.fraction(),
            ))
        } else if let Some(expander) = widget.downcast_ref::<gtk::Expander>() {
            Ok(expander.is_expanded().to_string())
        } else if let Some(spinner) = widget.downcast_ref::<gtk::Spinner>() {
            Ok(spinner.is_spinning().to_string())
        } else if let Some(label) = widget.downcast_ref::<gtk::Label>() {
            Ok(label.text().into())
        } else if let Some(button) = widget.downcast_ref::<gtk::Button>() {
            Ok(button
                .child()
                .and_then(|child| first_label(&child))
                .map(|label| label.text().into())
                .unwrap_or_else(|| page.texts.borrow()[index].clone()))
        } else {
            Ok(page.texts.borrow()[index].clone())
        }
    }

    fn action(
        self: &Rc<Self>,
        page_index: usize,
        index: usize,
        action: &ActionRule,
        event_value: &str,
        chain: Rc<Chain>,
    ) -> Result<(), String> {
        let value = if !action.action.uses_value() {
            String::new()
        } else {
            match action.source {
                ValueSource::Event => event_value.into(),
                ValueSource::Literal => action.value.clone(),
                ValueSource::Widget => {
                    let (page, index) = self.find_node(&action.value)?;
                    self.widget_value(page, index)?
                }
                ValueSource::Variable => display_value(&self.data.borrow().get(&action.value)?),
            }
        };
        if value.len() > MAX_SIGNAL_BYTES {
            return Err(tr("A signal exceeds the 1 MiB limit.").into());
        }
        if value.len() > chain.bytes.get() {
            return Err(tr(
                "This event chain exceeds its update limit. Check variable feedback connections.",
            )
            .into());
        }
        chain.bytes.set(chain.bytes.get() - value.len());
        trace(
            &self.tracing,
            page_index,
            index,
            action.action.label(),
            &value,
        );
        match action.action {
            ActionKind::WriteVariable => {
                self.write_input(&action.target, &value, chain)?;
            }
            ActionKind::AppendRecord => {
                self.check_writable()?;
                let mut records = decode_records(&self.data.borrow().get(&action.target)?)?;
                records.push(new_record(&value)?);
                self.write_value(&action.target, encode_records(&records)?, chain)?;
            }
            ActionKind::Navigate => {
                let target = self
                    .pages
                    .borrow()
                    .iter()
                    .position(|page| page.graph.id == action.target)
                    .ok_or_else(|| tr("The target screen no longer exists.").to_string())?;
                if let Some(tabs) = self.tabs.upgrade() {
                    if tabs.visible_child_name().as_deref() != Some(target.to_string().as_str()) {
                        self.navigating.set(true);
                        tabs.set_visible_child_name(&target.to_string());
                        self.navigating.set(false);
                        self.open_page(target, chain);
                    }
                }
            }
            ActionKind::Notify => {
                if self.live {
                    let title = self
                        .page(page_index)
                        .map(|page| page.graph.nodes[index].text.clone())
                        .unwrap_or_default();
                    let notification = gio::Notification::new(&title);
                    notification.set_body(Some(&value));
                    if let Some(application) = self
                        .window
                        .upgrade()
                        .and_then(|window| window.application())
                    {
                        application.send_notification(None, &notification);
                    }
                } else if let Some(page) = self.page(page_index) {
                    page.status.set_text(&value);
                    page.status.set_visible(true);
                }
            }
            ActionKind::CopyText => {
                if let Some(window) = self.window.upgrade() {
                    window.clipboard().set_text(&value);
                }
            }
            ActionKind::Emit => {
                let (page, index) = self.find_node(&action.target)?;
                self.enqueue(page, index, Outlet::Value, value, chain);
            }
            action_kind => {
                let (page, index) = self.find_node(&action.target)?;
                match action_kind {
                    ActionKind::SetText => {
                        self.set_property(page, index, PropertyKind::Text, &value, true, chain)?
                    }
                    ActionKind::SetValue => {
                        self.set_property(page, index, PropertyKind::Value, &value, true, chain)?
                    }
                    ActionKind::SetVisible => {
                        self.set_property(page, index, PropertyKind::Visible, &value, true, chain)?
                    }
                    ActionKind::SetEnabled => {
                        self.set_property(page, index, PropertyKind::Enabled, &value, true, chain)?
                    }
                    ActionKind::ToggleVisible => {
                        let visible = self
                            .page(page)
                            .and_then(|page| page.widgets[index].clone())
                            .is_some_and(|widget| widget.get_visible());
                        self.set_property(
                            page,
                            index,
                            PropertyKind::Visible,
                            &(!visible).to_string(),
                            true,
                            chain,
                        )?;
                    }
                    ActionKind::Clear => self.clear_widget(page, index, chain)?,
                    _ => unreachable!(),
                }
            }
        }
        Ok(())
    }

    fn set_property(
        self: &Rc<Self>,
        page_index: usize,
        index: usize,
        property: PropertyKind,
        value: &str,
        synchronize: bool,
        chain: Rc<Chain>,
    ) -> Result<(), String> {
        let page = self
            .page(page_index)
            .ok_or_else(|| tr("This application session is closed.").to_string())?;
        let node = &page.graph.nodes[index];
        if !property_supported(node.kind, property) {
            return Err(tr("This object does not support the selected property.").into());
        }
        let widget = page.widgets[index]
            .as_ref()
            .ok_or_else(|| tr("The target object is not available.").to_string())?;
        // Parse and validate before writing a bound variable or changing a GTK
        // property. A failed effect leaves both the accepted data and view intact.
        let boolean = if matches!(property, PropertyKind::Visible | PropertyKind::Enabled)
            || property == PropertyKind::Value && matches!(node.kind, 7 | 34 | 39 | 40)
        {
            Some(parse_boolean(value)?)
        } else {
            None
        };
        let number = if property == PropertyKind::Value && matches!(node.kind, 18 | 20 | 35) {
            Some(
                value
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|value| value.is_finite())
                    .ok_or_else(|| tr("This property expects a finite number.").to_string())?,
            )
        } else {
            None
        };
        let option = if property == PropertyKind::Value && node.kind == 19 {
            Some(
                node.config
                    .options
                    .iter()
                    .position(|option| option == value)
                    .ok_or_else(|| {
                        tr("The value is not one of this dropdown's options.").to_string()
                    })?,
            )
        } else {
            None
        };
        if property == PropertyKind::Value && matches!(node.kind, 18 | 35) {
            let (minimum, maximum) = numeric_range(node);
            if !(minimum..=maximum).contains(&number.unwrap()) {
                return Err(tr("The value is outside this control's minimum and maximum.").into());
            }
        }
        if synchronize && property == PropertyKind::Value {
            for binding in node
                .bindings
                .iter()
                .filter(|binding| binding.two_way && binding.property == property)
            {
                self.write_input(&binding.variable, value, chain.clone())?;
            }
        }
        let was_updating = self.updating_widgets.replace(true);
        match property {
            PropertyKind::Visible => widget.set_visible(boolean.unwrap()),
            PropertyKind::Enabled => widget.set_sensitive(boolean.unwrap()),
            PropertyKind::Text => {
                if let Some(entry) = widget.downcast_ref::<gtk::Entry>() {
                    entry.set_placeholder_text(Some(value));
                } else if let Some(label) = widget.downcast_ref::<gtk::Label>() {
                    label.set_text(value);
                } else if let Some(toggle) = widget.downcast_ref::<gtk::CheckButton>() {
                    toggle.set_label(Some(value));
                } else if let Some(frame) = widget.downcast_ref::<gtk::Frame>() {
                    frame.set_label(Some(value));
                } else if let Some(expander) = widget.downcast_ref::<gtk::Expander>() {
                    expander.set_label(Some(value));
                } else if let Some(button) = widget.downcast_ref::<gtk::Button>() {
                    if node.appearance.image.is_empty() {
                        button.set_label(value);
                    } else if let Some(label) = first_label(widget) {
                        label.set_text(value);
                    } else {
                        button.set_tooltip_text(Some(value));
                    }
                } else if let Some(label) = widget
                    .first_child()
                    .and_then(|child| child.downcast::<gtk::Label>().ok())
                {
                    label.set_text(value);
                }
                page.texts.borrow_mut()[index] = value.into();
            }
            PropertyKind::Value => {
                if let Some(buffer) = page.text_buffers.get(&index) {
                    if buffer.text(&buffer.start_iter(), &buffer.end_iter(), false) != value {
                        buffer.set_text(value);
                    }
                } else if let Some(entry) = widget.downcast_ref::<gtk::Entry>() {
                    entry.set_text(value);
                } else if let Some(input) = widget.downcast_ref::<gtk::SpinButton>() {
                    input.set_value(number.unwrap());
                } else if let Some(toggle) = widget.downcast_ref::<gtk::CheckButton>() {
                    toggle.set_active(boolean.unwrap());
                } else if let Some(slider) = widget.downcast_ref::<gtk::Scale>() {
                    slider.set_value(number.unwrap());
                } else if let Some(dropdown) = widget.downcast_ref::<gtk::DropDown>() {
                    dropdown.set_selected(option.unwrap() as u32);
                } else if let Some(progress) = widget.downcast_ref::<gtk::ProgressBar>() {
                    let (minimum, maximum) = numeric_range(node);
                    progress.set_fraction(
                        ((number.unwrap() - minimum) / (maximum - minimum)).clamp(0., 1.),
                    );
                    progress.set_text(Some(&format!(
                        "{}: {}",
                        node.text,
                        number_text(number.unwrap())
                    )));
                } else if let Some(expander) = widget.downcast_ref::<gtk::Expander>() {
                    expander.set_expanded(boolean.unwrap());
                } else if let Some(spinner) = widget.downcast_ref::<gtk::Spinner>() {
                    spinner.set_spinning(boolean.unwrap());
                }
            }
        }
        self.updating_widgets.set(was_updating);
        Ok(())
    }

    fn clear_widget(
        self: &Rc<Self>,
        page_index: usize,
        index: usize,
        chain: Rc<Chain>,
    ) -> Result<(), String> {
        let page = self
            .page(page_index)
            .ok_or_else(|| tr("This application session is closed.").to_string())?;
        match page.graph.nodes[index].kind {
            9 | 21 | 36 | 42 => {
                self.set_property(page_index, index, PropertyKind::Value, "", true, chain)
            }
            28 => self.write_value(
                &page.graph.nodes[index].config.variable,
                serde_json::json!([]),
                chain,
            ),
            23 => {
                if let Some((rows, sizes)) = &page.lists[index] {
                    while let Some(row) = rows.first_child() {
                        rows.remove(&row);
                    }
                    sizes.borrow_mut().clear();
                }
                Ok(())
            }
            _ => Err(tr("This object cannot be cleared.").into()),
        }
    }

    fn open_page(self: &Rc<Self>, page_index: usize, chain: Rc<Chain>) {
        let Some(page) = self.page(page_index) else {
            return;
        };
        let was_draining = self.draining.replace(true);
        for (index, node) in page.graph.nodes.iter().enumerate() {
            if node
                .actions
                .iter()
                .any(|action| action.event == EventKind::Open)
            {
                self.enqueue_work(
                    page_index,
                    index,
                    Work::Event(EventKind::Open, false),
                    node.text.clone(),
                    chain.clone(),
                );
            }
        }
        self.draining.set(was_draining);
        if !was_draining {
            self.drain();
        }
    }

    fn show_error(&self, page: usize, index: usize, error: &str) {
        trace(&self.tracing, page, index, "error", error);
        if let Some(page) = self.page(page) {
            page.status.set_text(&format!(
                "{} #{} • {}",
                tr("Block"),
                index + 1,
                error.chars().take(4000).collect::<String>()
            ));
            page.status.set_visible(true);
        }
    }

    fn error(self: &Rc<Self>, page: usize, index: usize, error: String, chain: Rc<Chain>) {
        let caught = self
            .page(page)
            .is_some_and(|runtime| runtime.graph.has_outlet_connection(index, Outlet::Error));
        if caught {
            trace(&self.tracing, page, index, "error", &error);
            self.enqueue(page, index, Outlet::Error, error, chain);
        } else {
            self.show_error(page, index, &error);
        }
    }

    fn delay(
        self: &Rc<Self>,
        page_index: usize,
        index: usize,
        value: String,
        delay_ms: u32,
        chain: Rc<Chain>,
    ) {
        let Some(page) = self.page(page_index) else {
            return;
        };
        if page.pending_delays.borrow().len() >= 32 {
            self.error(
                page_index,
                index,
                tr("The delay queue is full. Wait for pending events.").into(),
                chain,
            );
            return;
        }
        trace(&self.tracing, page_index, index, "waiting", &value);
        let token = page.token();
        let weak = Rc::downgrade(self);
        let source = glib::timeout_add_local_once(
            std::time::Duration::from_millis(delay_ms.into()),
            move || {
                if let Some(runtime) = weak.upgrade() {
                    if let Some(page) = runtime.page(page_index) {
                        page.pending_delays.borrow_mut().remove(&token);
                    }
                    trace(&runtime.tracing, page_index, index, "result", &value);
                    runtime.enqueue(page_index, index, Outlet::Value, value, chain);
                }
            },
        );
        page.pending_delays.borrow_mut().insert(token, source);
    }

    fn receive(self: &Rc<Self>, page_index: usize, index: usize, value: String, chain: Rc<Chain>) {
        let Some(page) = self.page(page_index) else {
            return;
        };
        let node = &page.graph.nodes[index];
        trace(&self.tracing, page_index, index, "received", &value);
        match node.kind {
            10 | 11 => {
                let token = page.token();
                let sent = page.pending_code.borrow().len() < 32
                    && page.jobs.as_ref().is_some_and(|jobs| {
                        jobs.try_send(CodeJob {
                            token,
                            index,
                            kind: node.kind,
                            source: node.code.clone(),
                            value,
                        })
                        .is_ok()
                    });
                if sent {
                    page.pending_code.borrow_mut().insert(token, chain);
                } else {
                    self.error(
                        page_index,
                        index,
                        tr("Очередь кода заполнена. Дождитесь обработки.").into(),
                        chain,
                    );
                }
            }
            8 if self.live => {
                let notification = gio::Notification::new(&page.texts.borrow()[index]);
                notification.set_body(Some(&value));
                if let Some(window) = self.window.upgrade() {
                    if let Some(application) = window.application() {
                        application.send_notification(None, &notification);
                    }
                }
            }
            2 | 8 | 38 => {
                if let Some(label) = page.widgets[index]
                    .as_ref()
                    .and_then(|widget| widget.downcast_ref::<gtk::Label>())
                {
                    label.set_text(&if node.kind == 8 {
                        format!("{} • {}", node.text, value)
                    } else {
                        value
                    });
                }
            }
            20 => {
                if let Some(number) = value
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|value| value.is_finite())
                {
                    if let Some(progress) = page.widgets[index]
                        .as_ref()
                        .and_then(|widget| widget.downcast_ref::<gtk::ProgressBar>())
                    {
                        let (minimum, maximum) = numeric_range(node);
                        progress
                            .set_fraction(((number - minimum) / (maximum - minimum)).clamp(0., 1.));
                        progress.set_text(Some(&format!("{}: {}", node.text, number_text(number))));
                    }
                } else {
                    self.error(
                        page_index,
                        index,
                        tr("Progress expects a finite number.").into(),
                        chain,
                    );
                }
            }
            40 => {
                if let Err(error) = self.set_property(
                    page_index,
                    index,
                    PropertyKind::Value,
                    &value,
                    false,
                    chain.clone(),
                ) {
                    self.error(page_index, index, error, chain);
                }
            }
            23 => {
                if let Some((rows, sizes)) = &page.lists[index] {
                    if value.trim().eq_ignore_ascii_case("clear") {
                        while let Some(row) = rows.first_child() {
                            rows.remove(&row);
                        }
                        sizes.borrow_mut().clear();
                        trace(
                            &self.tracing,
                            page_index,
                            index,
                            "result",
                            tr("List cleared"),
                        );
                        return;
                    }
                    let mut text: String = value.chars().take(4000).collect();
                    if text.len() < value.len() {
                        text.push('…');
                    }
                    let label = gtk::Label::new(Some(&text));
                    label.set_xalign(0.);
                    label.set_wrap(true);
                    label.set_selectable(true);
                    label.set_margin_start(8);
                    label.set_margin_end(8);
                    label.set_margin_top(6);
                    label.set_margin_bottom(6);
                    rows.append(&label);
                    let mut sizes = sizes.borrow_mut();
                    sizes.push_back(text.len());
                    while sizes.len() > node.config.max_items
                        || sizes.iter().sum::<usize>() > MAX_SIGNAL_BYTES
                    {
                        if let Some(row) = rows.first_child() {
                            rows.remove(&row);
                        }
                        sizes.pop_front();
                    }
                }
            }
            24 => {
                let result = self.data.borrow().get(&node.config.variable);
                match result {
                    Ok(value) => self.enqueue(
                        page_index,
                        index,
                        Outlet::Value,
                        display_value(&value),
                        chain,
                    ),
                    Err(error) => self.error(page_index, index, error, chain),
                }
            }
            25 => {
                let result = self.write_input(&node.config.variable, &value, chain.clone());
                match result {
                    Ok(value) => self.enqueue(
                        page_index,
                        index,
                        Outlet::Value,
                        display_value(&value),
                        chain,
                    ),
                    Err(error) => self.error(page_index, index, error, chain),
                }
            }
            28 => {
                if let Err(error) =
                    self.record_action(page_index, index, RecordAction::Add(value), chain.clone())
                {
                    if let Some(list) = page.records.get(&index) {
                        list.show_error(&error);
                    }
                    self.error(page_index, index, error, chain);
                }
            }
            _ => {}
        }
    }

    fn check_writable(&self) -> Result<(), String> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(tr("This application session is closed.").into());
        }
        match &self.read_only {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }

    fn validate_records_binding(
        &self,
        name: &str,
        value: &serde_json::Value,
    ) -> Result<(), String> {
        let limits: Vec<_> = self
            .pages
            .borrow()
            .iter()
            .flat_map(|page| {
                page.graph
                    .nodes
                    .iter()
                    .filter(|node| node.kind == 28 && node.config.variable == name)
                    .map(|node| node.config.max_items)
            })
            .collect();
        if let Some(limit) = limits.iter().min() {
            let records = decode_records(value)?;
            let current = decode_records(&self.data.borrow().get(name)?)?;
            // Lowering a view's capacity must not trap or truncate existing
            // records. Editing and reducing an oversized collection stays valid.
            if records.len() > *limit && records.len() > current.len() {
                return Err(tr("This record list has reached its configured capacity.").into());
            }
        }
        Ok(())
    }

    fn write_input(
        self: &Rc<Self>,
        name: &str,
        input: &str,
        chain: Rc<Chain>,
    ) -> Result<serde_json::Value, String> {
        self.check_writable()?;
        let variable = self
            .variables
            .iter()
            .find(|variable| variable.name == name)
            .ok_or_else(|| tr("The selected variable does not exist.").to_string())?;
        let value = parse_value(variable.kind, input)?;
        self.write_value(name, value.clone(), chain)?;
        Ok(value)
    }

    fn write_value(
        self: &Rc<Self>,
        name: &str,
        value: serde_json::Value,
        chain: Rc<Chain>,
    ) -> Result<(), String> {
        self.check_writable()?;
        self.validate_records_binding(name, &value)?;
        let changed = self.data.borrow_mut().set(name, value.clone())?;
        if changed {
            self.notify_variable(name, &value, chain);
        }
        Ok(())
    }

    fn notify_variable(self: &Rc<Self>, name: &str, value: &serde_json::Value, chain: Rc<Chain>) {
        // Refresh accepted data before emitting observers; record callbacks do
        // not run user actions when their view is refreshed.
        let mut notifications = vec![];
        let mut bindings = vec![];
        let pages = self.pages.borrow().clone();
        for (page_index, page) in pages.iter().enumerate() {
            for (index, node) in page.graph.nodes.iter().enumerate() {
                for binding in node
                    .bindings
                    .iter()
                    .filter(|binding| binding.variable == name)
                {
                    bindings.push((page_index, index, binding.property));
                }
                if node.config.variable != name {
                    continue;
                }
                if node.kind == 28 {
                    if let Some(list) = page.records.get(&index) {
                        if let Err(error) = list.refresh(value) {
                            list.show_error(&error);
                            self.show_error(page_index, index, &error);
                            continue;
                        }
                    }
                }
                if matches!(node.kind, 24 | 28) {
                    notifications.push((page_index, index));
                }
            }
        }
        let was_draining = self.draining.replace(true);
        for (page_index, index, property) in bindings {
            self.enqueue_work(
                page_index,
                index,
                Work::Binding(property),
                display_value(value),
                chain.clone(),
            );
        }
        for (page_index, index) in notifications {
            self.enqueue(
                page_index,
                index,
                Outlet::Value,
                display_value(value),
                chain.clone(),
            );
        }
        self.draining.set(was_draining);
        if !was_draining {
            self.drain();
        }
    }

    fn record_action(
        self: &Rc<Self>,
        page_index: usize,
        index: usize,
        action: RecordAction,
        chain: Rc<Chain>,
    ) -> Result<(), String> {
        self.check_writable()?;
        let page = self
            .page(page_index)
            .ok_or_else(|| tr("This application session is closed.").to_string())?;
        let node = &page.graph.nodes[index];
        let mut records = decode_records(&self.data.borrow().get(&node.config.variable)?)?;
        match action {
            RecordAction::Add(text) => {
                if records.len() >= node.config.max_items {
                    return Err(tr("This record list has reached its configured capacity.").into());
                }
                records.push(new_record(&text)?);
            }
            RecordAction::Edit { id, text } => {
                let checked = new_record(&text)?;
                let record = records
                    .iter_mut()
                    .find(|record| record.id == id)
                    .ok_or_else(|| tr("The selected record no longer exists.").to_string())?;
                record.text = checked.text;
            }
            RecordAction::Remove { id } => {
                let position = records
                    .iter()
                    .position(|record| record.id == id)
                    .ok_or_else(|| tr("The selected record no longer exists.").to_string())?;
                records.remove(position);
            }
            RecordAction::SetDone { id, done } => {
                let record = records
                    .iter_mut()
                    .find(|record| record.id == id)
                    .ok_or_else(|| tr("The selected record no longer exists.").to_string())?;
                record.done = done;
            }
        }
        self.write_value(&node.config.variable, encode_records(&records)?, chain)
    }

    fn poll(self: &Rc<Self>) -> glib::ControlFlow {
        if self.cancelled.load(Ordering::Relaxed) || self.window.upgrade().is_none() {
            return glib::ControlFlow::Break;
        }
        let pages = self.pages.borrow().clone();
        for (page_index, page) in pages.iter().enumerate() {
            let ready: Vec<_> = page.results.borrow().try_iter().take(32).collect();
            for (token, index, result) in ready {
                let Some(chain) = page.pending_code.borrow_mut().remove(&token) else {
                    continue;
                };
                match result {
                    Ok(value) => {
                        trace(&self.tracing, page_index, index, "result", &value);
                        self.enqueue(page_index, index, Outlet::Value, value, chain);
                    }
                    Err(error) => self.error(page_index, index, error, chain),
                }
            }
        }
        glib::ControlFlow::Continue
    }

    fn close(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
        self.queue.borrow_mut().clear();
        self.queued_bytes.set(0);
        if let Some(source) = self.drain_source.borrow_mut().take() {
            source.remove();
        }
        for page in self.pages.borrow().iter() {
            for (_, source) in std::mem::take(&mut *page.pending_delays.borrow_mut()) {
                source.remove();
            }
            page.pending_code.borrow_mut().clear();
        }
    }
}

fn parse_boolean(value: &str) -> Result<bool, String> {
    parse_value(crate::app_data::ValueKind::Boolean, value)
        .map(|value| value.as_bool().expect("validated boolean"))
}

fn first_label(root: &gtk::Widget) -> Option<gtk::Label> {
    if let Some(label) = root.downcast_ref::<gtk::Label>() {
        return Some(label.clone());
    }
    let mut child = root.first_child();
    while let Some(widget) = child {
        child = widget.next_sibling();
        if let Some(label) = first_label(&widget) {
            return Some(label);
        }
    }
    None
}

pub fn preview(app: &adw::Application, project: &Project, live: bool) -> gtk::Window {
    preview_with_trace(app, project, live, None)
}

pub fn preview_with_trace(
    app: &adw::Application,
    project: &Project,
    live: bool,
    tracing: Option<TraceCallback>,
) -> gtk::Window {
    let flow_layout = project.kind == 1 && project.pages.iter().any(|page| page.layout_mode != 0);
    let window = gtk::Window::builder()
        .application(app)
        .title(&project.name)
        .default_width(if flow_layout {
            640
        } else {
            [960, 520, 320, 360][project.kind]
        })
        .default_height(if flow_layout {
            560
        } else {
            [600, 360, 220, 200][project.kind]
        })
        .build();
    let outer = gtk::Box::new(gtk::Orientation::Vertical, 12);
    if project.kind == 0 {
        outer.append(&desktop_bar(&window));
    }

    let (data, mut read_only) = match AppData::open(&project.data_id, &project.variables, !live) {
        Ok(data) => (data, None),
        Err(error) => {
            let message = crate::i18n::format(
                "Application data could not be loaded. Data changes are disabled: {}",
                &[&error],
            );
            let data = AppData::memory(&project.variables)
                .unwrap_or_else(|_| AppData::memory(&[]).expect("empty variable definitions"));
            (data, Some(message))
        }
    };
    if read_only.is_none() {
        // List is a general JSON type; bound record collections require the
        // stricter record schema before any On-open action can overwrite them.
        let bindings: std::collections::BTreeSet<_> = project
            .pages
            .iter()
            .flat_map(|page| page.nodes.iter())
            .filter(|node| node.kind == 28)
            .map(|node| node.config.variable.as_str())
            .collect();
        for name in bindings {
            if let Err(error) = data
                .get(name)
                .and_then(|value| decode_records(&value).map(|_| ()))
            {
                read_only = Some(crate::i18n::format(
                    "Saved records for variable {} could not be loaded. Data changes are disabled: {}",
                    &[name, &error],
                ));
                break;
            }
        }
    }
    if let Some(message) = &read_only {
        let banner = gtk::Label::new(Some(message));
        banner.set_widget_name("forma-data-status");
        banner.set_wrap(true);
        banner.set_selectable(true);
        banner.add_css_class("error");
        banner.set_margin_start(16);
        banner.set_margin_end(16);
        outer.append(&banner);
    } else if !live && project.variables.iter().any(|variable| variable.persistent) {
        let hint = gtk::Label::new(Some(tr(
            "Preview data is saved separately from exported application data.",
        )));
        hint.set_widget_name("forma-data-status");
        hint.set_wrap(true);
        hint.add_css_class("dim-label");
        if let Some(path) = data.path() {
            hint.set_tooltip_text(Some(&path.display().to_string()));
        }
        outer.append(&hint);
    }
    let tabs = gtk::Stack::new();
    tabs.set_widget_name("forma-runtime-screens");
    tabs.set_vexpand(true);
    tabs.set_hexpand(true);
    if project.pages.len() > 1 {
        let switcher = gtk::StackSwitcher::new();
        switcher.set_stack(Some(&tabs));
        switcher.set_halign(gtk::Align::Center);
        outer.append(&switcher);
    }
    outer.append(&tabs);
    window.set_child(Some(&outer));
    let runtime = Rc::new(Runtime {
        window: window.downgrade(),
        tabs: tabs.downgrade(),
        pages: RefCell::new(vec![]),
        data: RefCell::new(data),
        variables: project.variables.clone(),
        read_only,
        live,
        tracing,
        queue: RefCell::new(VecDeque::new()),
        queued_bytes: Cell::new(0),
        draining: Cell::new(false),
        drain_source: RefCell::new(None),
        cancelled: Arc::new(AtomicBool::new(false)),
        updating_widgets: Cell::new(false),
        navigating: Cell::new(false),
        language: if project.language == "ru" { "ru" } else { "en" },
    });
    let language = if project.language == "ru" { "ru" } else { "en" };
    let mut initial = vec![];
    for (page_index, graph) in project.pages.iter().enumerate() {
        let graph = Rc::new(graph.clone());
        let area = gtk::Fixed::new();
        let flow = gtk::Box::new(
            if graph.layout_mode == 2 {
                gtk::Orientation::Horizontal
            } else {
                gtk::Orientation::Vertical
            },
            12,
        );
        flow.set_margin_top(24);
        flow.set_margin_bottom(24);
        flow.set_margin_start(24);
        flow.set_margin_end(24);
        flow.set_valign(gtk::Align::Start);
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_widget_name(&format!("forma-page-{page_index}"));
        scroll.set_vexpand(true);
        scroll.set_hexpand(true);
        if graph.layout_mode == 0 {
            scroll.set_child(Some(&area));
        } else {
            scroll.set_child(Some(&flow));
        }
        tabs.add_titled(&scroll, Some(&page_index.to_string()), &graph.name);
        let mut widgets = vec![None::<gtk::Widget>; graph.nodes.len()];
        let mut multiline = vec![None; graph.nodes.len()];
        let mut text_buffers = BTreeMap::new();
        let mut text_areas = BTreeMap::new();
        let mut lists = vec![None::<SessionList>; graph.nodes.len()];
        let mut records = BTreeMap::new();
        for (index, node) in graph.nodes.iter().enumerate() {
            if !block_visible(node.kind) {
                continue;
            }
            let widget = match node.kind {
                21 => {
                    let (content, buffer, send) = crate::appearance::multiline(node);
                    text_buffers.insert(index, buffer.clone());
                    multiline[index] = Some((buffer, send));
                    content.upcast()
                }
                42 => {
                    let (content, buffer, view) = crate::appearance::text_area(node);
                    view.set_widget_name(&format!("forma-text-area-{page_index}-{index}"));
                    text_buffers.insert(index, buffer);
                    text_areas.insert(index, view);
                    content.upcast()
                }
                23 => {
                    let (content, rows, clear) = crate::appearance::list(node);
                    let sizes = Rc::new(RefCell::new(VecDeque::new()));
                    let target = rows.clone();
                    let lengths = sizes.clone();
                    let weak = Rc::downgrade(&runtime);
                    clear.connect_clicked(move |_| {
                        while let Some(row) = target.first_child() {
                            target.remove(&row);
                        }
                        lengths.borrow_mut().clear();
                        if let Some(runtime) = weak.upgrade() {
                            trace(
                                &runtime.tracing,
                                page_index,
                                index,
                                "result",
                                tr("List cleared"),
                            );
                        }
                    });
                    lists[index] = Some((rows, sizes));
                    content.upcast()
                }
                28 => {
                    let weak = Rc::downgrade(&runtime);
                    let list = RecordList::new(
                        node,
                        page_index,
                        index,
                        Rc::new(move |action| {
                            let Some(runtime) = weak.upgrade() else {
                                return Err(tr("This application session is closed.").into());
                            };
                            let chain = Chain::new();
                            if let Some(page) = runtime.page(page_index) {
                                page.status.set_visible(false);
                            }
                            let result =
                                runtime.record_action(page_index, index, action, chain.clone());
                            if let Err(error) = &result {
                                runtime.error(page_index, index, error.clone(), chain);
                            }
                            result
                        }),
                    );
                    let loaded = runtime.data.borrow().get(&node.config.variable);
                    match loaded {
                        Ok(value) => {
                            if let Err(error) = list.refresh(&value) {
                                list.show_error(&error);
                            }
                        }
                        Err(error) => list.show_error(&error),
                    }
                    if let Some(error) = &runtime.read_only {
                        list.set_read_only(error);
                    }
                    let content = list.widget.clone().upcast();
                    records.insert(index, list);
                    content
                }
                _ => crate::appearance::widget(node),
            };
            if graph.layout_mode != 0 && node.parent.is_empty() {
                widget.set_size_request(-1, -1);
                widget.set_hexpand(true);
                widget.set_halign(gtk::Align::Fill);
                if let Some(label) = widget.downcast_ref::<gtk::Label>() {
                    label.set_width_chars(-1);
                    label.set_max_width_chars(60);
                    label.set_wrap(true);
                }
            }
            widget.set_widget_name(&format!("forma-node-{index}"));
            widget.set_visible(node.visible);
            widget.set_sensitive(node.enabled);
            widgets[index] = Some(widget);
        }
        let status = gtk::Label::new(None);
        status.set_widget_name(&format!("forma-flow-status-{page_index}"));
        status.set_wrap(true);
        status.set_selectable(true);
        status.set_visible(false);
        outer.append(&status);
        let (sender, receiver) = mpsc::sync_channel::<CodeJob>(32);
        let (results, completed) = mpsc::channel::<CodeResult>();
        let jobs = if graph.nodes.iter().any(|node| matches!(node.kind, 10 | 11)) {
            let cancelled = runtime.cancelled.clone();
            std::thread::spawn(move || {
                while !cancelled.load(Ordering::Relaxed) {
                    match receiver.recv_timeout(std::time::Duration::from_millis(200)) {
                        Ok(job) => {
                            if cancelled.load(Ordering::Relaxed) {
                                break;
                            }
                            let result =
                                crate::scripting::execute(job.kind, &job.source, &job.value);
                            if results.send((job.token, job.index, result)).is_err() {
                                break;
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
            });
            Some(sender)
        } else {
            None
        };
        let page = Rc::new(PageRuntime {
            graph: graph.clone(),
            texts: RefCell::new(graph.nodes.iter().map(|node| node.text.clone()).collect()),
            widgets: widgets.clone(),
            lists,
            records,
            text_buffers,
            status,
            graph_state: RefCell::new(GraphState::default()),
            jobs,
            results: RefCell::new(completed),
            pending_code: RefCell::new(BTreeMap::new()),
            pending_delays: RefCell::new(BTreeMap::new()),
            next_token: Cell::new(0),
        });
        runtime.pages.borrow_mut().push(page);
        for (index, node) in graph.nodes.iter().enumerate() {
            let text = node.text.clone();
            match node.kind {
                0 => initial.push((page_index, index, Ok(text))),
                1 | 41 => {
                    if let Some(button) = widgets[index]
                        .as_ref()
                        .and_then(|widget| widget.downcast_ref::<gtk::Button>())
                    {
                        let weak = Rc::downgrade(&runtime);
                        button.connect_clicked(move |_| {
                            if let Some(runtime) = weak.upgrade() {
                                let value =
                                    runtime.widget_value(page_index, index).unwrap_or_default();
                                runtime.event(page_index, index, EventKind::Click, value, true);
                            }
                        });
                    }
                }
                5 | 6 => {
                    let clock = node.kind == 5;
                    let update = move || {
                        if clock {
                            glib::DateTime::now_local()
                                .and_then(|time| time.format(&text))
                                .map(|value| value.to_string())
                                .unwrap_or_else(|_| {
                                    in_language(language, "Ошибка формата времени").into()
                                })
                        } else if gio::NetworkMonitor::default().is_network_available() {
                            in_language(language, "В сети").into()
                        } else {
                            in_language(language, "Нет сети").into()
                        }
                    };
                    let mut last = update();
                    initial.push((page_index, index, Ok(last.clone())));
                    let weak = Rc::downgrade(&runtime);
                    glib::timeout_add_seconds_local(1, move || {
                        let Some(runtime) = weak.upgrade() else {
                            return glib::ControlFlow::Break;
                        };
                        if runtime.cancelled.load(Ordering::Relaxed) {
                            return glib::ControlFlow::Break;
                        }
                        let value = update();
                        if value != last {
                            runtime.source(page_index, index, value.clone());
                            last = value;
                        }
                        glib::ControlFlow::Continue
                    });
                }
                7 | 34 => {
                    if let Some(button) = widgets[index]
                        .as_ref()
                        .and_then(|widget| widget.downcast_ref::<gtk::CheckButton>())
                    {
                        let weak = Rc::downgrade(&runtime);
                        button.connect_toggled(move |button| {
                            if let Some(runtime) = weak.upgrade() {
                                runtime.event(
                                    page_index,
                                    index,
                                    EventKind::Change,
                                    button.is_active().to_string(),
                                    true,
                                );
                            }
                        });
                    }
                }
                9 | 36 => {
                    if let Some(entry) = widgets[index]
                        .as_ref()
                        .and_then(|widget| widget.downcast_ref::<gtk::Entry>())
                    {
                        let weak = Rc::downgrade(&runtime);
                        entry.connect_activate(move |entry| {
                            if let Some(runtime) = weak.upgrade() {
                                runtime.event(
                                    page_index,
                                    index,
                                    EventKind::Submit,
                                    entry.text().to_string(),
                                    true,
                                );
                            }
                        });
                        let weak = Rc::downgrade(&runtime);
                        entry.connect_changed(move |entry| {
                            if let Some(runtime) = weak.upgrade() {
                                runtime.event(
                                    page_index,
                                    index,
                                    EventKind::Change,
                                    entry.text().to_string(),
                                    false,
                                );
                            }
                        });
                    }
                }
                18 => {
                    if let Some(slider) = widgets[index]
                        .as_ref()
                        .and_then(|widget| widget.downcast_ref::<gtk::Scale>())
                    {
                        initial.push((page_index, index, Ok(number_text(slider.value()))));
                        let weak = Rc::downgrade(&runtime);
                        slider.connect_value_changed(move |slider| {
                            if let Some(runtime) = weak.upgrade() {
                                runtime.event(
                                    page_index,
                                    index,
                                    EventKind::Change,
                                    number_text(slider.value()),
                                    true,
                                );
                            }
                        });
                    }
                }
                19 => {
                    if let Some(dropdown) = widgets[index]
                        .as_ref()
                        .and_then(|widget| widget.downcast_ref::<gtk::DropDown>())
                    {
                        if let Some(option) = node.config.options.first() {
                            initial.push((page_index, index, Ok(option.clone())));
                        }
                        let options = node.config.options.clone();
                        let weak = Rc::downgrade(&runtime);
                        dropdown.connect_selected_notify(move |dropdown| {
                            if let Some(option) = options.get(dropdown.selected() as usize) {
                                if let Some(runtime) = weak.upgrade() {
                                    runtime.event(
                                        page_index,
                                        index,
                                        EventKind::Change,
                                        option.clone(),
                                        true,
                                    );
                                }
                            }
                        });
                    }
                }
                21 => {
                    if let Some((buffer, send)) = &multiline[index] {
                        let buffer = buffer.clone();
                        let weak = Rc::downgrade(&runtime);
                        send.connect_clicked(move |_| {
                            if let Some(runtime) = weak.upgrade() {
                                runtime.event(
                                    page_index,
                                    index,
                                    EventKind::Submit,
                                    buffer
                                        .text(&buffer.start_iter(), &buffer.end_iter(), false)
                                        .into(),
                                    true,
                                );
                            }
                        });
                    }
                }
                35 => {
                    if let Some(input) = widgets[index]
                        .as_ref()
                        .and_then(|widget| widget.downcast_ref::<gtk::SpinButton>())
                    {
                        initial.push((page_index, index, Ok(number_text(input.value()))));
                        let weak = Rc::downgrade(&runtime);
                        input.connect_value_changed(move |input| {
                            if let Some(runtime) = weak.upgrade() {
                                runtime.event(
                                    page_index,
                                    index,
                                    EventKind::Change,
                                    number_text(input.value()),
                                    true,
                                );
                            }
                        });
                    }
                }
                39 => {
                    if let Some(expander) = widgets[index]
                        .as_ref()
                        .and_then(|widget| widget.downcast_ref::<gtk::Expander>())
                    {
                        let weak = Rc::downgrade(&runtime);
                        expander.connect_expanded_notify(move |expander| {
                            if let Some(runtime) = weak.upgrade() {
                                runtime.event(
                                    page_index,
                                    index,
                                    EventKind::Change,
                                    expander.is_expanded().to_string(),
                                    true,
                                );
                            }
                        });
                    }
                }
                42 => {
                    if let Some(view) = text_areas.get(&index) {
                        let key = gtk::EventControllerKey::new();
                        let weak = Rc::downgrade(&runtime);
                        key.connect_key_pressed(move |_, key, _, modifiers| {
                            if modifiers.contains(gtk::gdk::ModifierType::CONTROL_MASK)
                                && matches!(key, gtk::gdk::Key::Return | gtk::gdk::Key::KP_Enter)
                            {
                                if let Some(runtime) = weak.upgrade() {
                                    let value =
                                        runtime.widget_value(page_index, index).unwrap_or_default();
                                    runtime.event(
                                        page_index,
                                        index,
                                        EventKind::Submit,
                                        value,
                                        true,
                                    );
                                }
                                glib::Propagation::Stop
                            } else {
                                glib::Propagation::Proceed
                            }
                        });
                        view.add_controller(key);
                    }
                }
                24 | 28 => initial.push((
                    page_index,
                    index,
                    runtime
                        .data
                        .borrow()
                        .get(&node.config.variable)
                        .map(|value| display_value(&value)),
                )),
                _ => {}
            }
            if matches!(node.kind, 21 | 42) {
                if let Some(buffer) = runtime
                    .page(page_index)
                    .and_then(|page| page.text_buffers.get(&index).cloned())
                {
                    let weak = Rc::downgrade(&runtime);
                    let queued = Rc::new(Cell::new(false));
                    buffer.connect_changed(move |buffer| {
                        let Some(runtime) = weak.upgrade() else {
                            return;
                        };
                        if runtime.updating_widgets.get()
                            || runtime.cancelled.load(Ordering::Relaxed)
                            || queued.replace(true)
                        {
                            return;
                        }
                        // GtkTextBuffer can emit changed while its caller still
                        // holds insertion iterators. Delay effects that could
                        // replace the buffer, and coalesce one logical edit.
                        let queued = queued.clone();
                        let weak = Rc::downgrade(&runtime);
                        let buffer = buffer.clone();
                        glib::idle_add_local_once(move || {
                            queued.set(false);
                            if let Some(runtime) = weak.upgrade() {
                                runtime.event(
                                    page_index,
                                    index,
                                    EventKind::Change,
                                    buffer
                                        .text(&buffer.start_iter(), &buffer.end_iter(), false)
                                        .into(),
                                    false,
                                );
                            }
                        });
                    });
                }
            }
        }
        let mut order: Vec<_> = widgets
            .iter()
            .enumerate()
            .filter(|(index, widget)| widget.is_some() && !(live && graph.nodes[*index].kind == 8))
            .map(|(index, _)| index)
            .collect();
        let identities: BTreeMap<_, _> = graph
            .nodes
            .iter()
            .enumerate()
            .map(|(index, node)| (node.id.as_str(), index))
            .collect();
        order.sort_by_key(|&index| (graph.nodes[index].layout.order, index));
        let visible = order.len();
        let mut ordinals = BTreeMap::<String, usize>::new();
        for index in order {
            if let Some(widget) = &widgets[index] {
                let node = &graph.nodes[index];
                if let Some(parent) = identities.get(node.parent.as_str()) {
                    if let Some(container) = &widgets[*parent] {
                        let ordinal = ordinals.entry(node.parent.clone()).or_default();
                        if crate::appearance::append_child(
                            container,
                            &graph.nodes[*parent],
                            widget,
                            *ordinal,
                        ) {
                            *ordinal += 1;
                            continue;
                        }
                    }
                }
                if graph.layout_mode == 0 {
                    area.put(
                        widget,
                        graph.nodes[index].layout.left.into(),
                        graph.nodes[index].layout.top.into(),
                    );
                } else {
                    flow.append(widget);
                }
            }
        }
        if visible == 0 {
            let empty = gtk::Label::new(Some(in_language(
                language,
                if project.kind == 3 {
                    "Расширение активно"
                } else {
                    "Нет видимых элементов"
                },
            )));
            if graph.layout_mode == 0 {
                area.put(&empty, 20., 20.);
            } else {
                flow.append(&empty);
            }
        }
    }
    // Bind accepted values only after all targets exist. GTK callback suppression
    // makes initial hydration and later observer updates silent user events.
    for (page_index, page) in project.pages.iter().enumerate() {
        for (index, node) in page.nodes.iter().enumerate() {
            for binding in &node.bindings {
                let value = runtime.data.borrow().get(&binding.variable);
                match value {
                    Ok(value) => {
                        runtime.enqueue_work(
                            page_index,
                            index,
                            Work::Binding(binding.property),
                            display_value(&value),
                            Chain::new(),
                        );
                    }
                    Err(error) => runtime.show_error(page_index, index, &error),
                }
            }
        }
    }
    let weak = Rc::downgrade(&runtime);
    tabs.connect_visible_child_notify(move |tabs| {
        if let Some(runtime) = weak.upgrade() {
            if !runtime.navigating.get() {
                if let Some(page) = tabs
                    .visible_child_name()
                    .and_then(|name| name.parse::<usize>().ok())
                {
                    runtime.open_page(page, Chain::new());
                }
            }
        }
    });
    runtime.open_page(0, Chain::new());
    // Every page and observer is registered before startup sources run.
    for (page, index, value) in initial {
        // Earlier startup actions may have changed a shared variable. Read its
        // current value here instead of replaying a stale construction snapshot.
        let value = match runtime.page(page) {
            Some(runtime_page)
                if matches!(runtime_page.graph.nodes[index].kind, 18 | 19 | 24 | 28 | 35) =>
            {
                if matches!(runtime_page.graph.nodes[index].kind, 18 | 19 | 35) {
                    runtime.widget_value(page, index)
                } else {
                    runtime
                        .data
                        .borrow()
                        .get(&runtime_page.graph.nodes[index].config.variable)
                        .map(|value| display_value(&value))
                }
            }
            _ => value,
        };
        match value {
            Ok(value) => runtime.source(page, index, value),
            Err(error) => runtime.error(page, index, error, Chain::new()),
        }
    }
    let weak = Rc::downgrade(&runtime);
    glib::timeout_add_local(std::time::Duration::from_millis(30), move || {
        weak.upgrade()
            .map_or(glib::ControlFlow::Break, |runtime| runtime.poll())
    });
    let closing = runtime.clone();
    window.connect_close_request(move |_| {
        closing.close();
        glib::Propagation::Proceed
    });
    window.connect_destroy(move |_| runtime.close());
    if live && project.kind == 0 {
        window.fullscreen();
        let key = gtk::EventControllerKey::new();
        let weak = window.downgrade();
        key.connect_key_pressed(move |_, key, _, _| {
            if key == gtk::gdk::Key::Escape {
                if let Some(window) = weak.upgrade() {
                    window.close();
                }
            }
            glib::Propagation::Proceed
        });
        window.add_controller(key);
    }
    window.present();
    window
}

fn desktop_bar(window: &gtk::Window) -> gtk::Box {
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    bar.set_valign(gtk::Align::Start);
    bar.set_margin_top(10);
    bar.set_margin_start(14);
    bar.set_margin_end(14);
    let menu = gtk::MenuButton::builder().label(tr("Приложения")).build();
    let pop = gtk::Popover::new();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some(tr("Поиск по названию")));
    content.append(&search);
    let scroll = gtk::ScrolledWindow::builder()
        .min_content_width(310)
        .min_content_height(330)
        .build();
    let list = gtk::Box::new(gtk::Orientation::Vertical, 3);
    let status = gtk::Label::new(None);
    status.set_wrap(true);
    status.set_max_width_chars(35);
    let mut apps = gio::AppInfo::all();
    apps.retain(|app| app.should_show());
    apps.sort_by_key(|app| app.display_name().to_lowercase());
    let mut rows = vec![];
    for info in apps {
        let name = info.display_name();
        let b = gtk::Button::new();
        b.add_css_class("flat");
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        if let Some(icon) = info.icon() {
            row.append(&gtk::Image::from_gicon(&icon))
        }
        row.append(&gtk::Label::new(Some(&name)));
        b.set_child(Some(&row));
        let weak = pop.downgrade();
        let error = status.clone();
        b.connect_clicked(
            move |_| match info.launch(&[], None::<&gio::AppLaunchContext>) {
                Ok(()) => {
                    if let Some(pop) = weak.upgrade() {
                        pop.popdown()
                    }
                }
                Err(e) => error.set_text(&crate::i18n::format(
                    "Ошибка запуска • {}",
                    &[&e.to_string()],
                )),
            },
        );
        list.append(&b);
        rows.push((name.to_lowercase(), b))
    }
    if rows.is_empty() {
        status.set_text(tr("Приложения не найдены"))
    }
    search.connect_search_changed(move |s| {
        let q = s.text().to_lowercase();
        for (name, b) in &rows {
            b.set_visible(name.contains(&q))
        }
    });
    scroll.set_child(Some(&list));
    content.append(&scroll);
    content.append(&status);
    pop.set_child(Some(&content));
    menu.set_popover(Some(&pop));
    bar.append(&menu);
    let title = gtk::Label::new(window.title().as_deref());
    title.set_hexpand(true);
    bar.append(&title);
    let exit = gtk::Button::from_icon_name("window-close-symbolic");
    exit.set_tooltip_text(Some(tr("Закрыть оболочку")));
    let weak = window.downgrade();
    exit.connect_clicked(move |_| {
        if let Some(w) = weak.upgrade() {
            w.close()
        }
    });
    bar.append(&exit);
    bar
}
