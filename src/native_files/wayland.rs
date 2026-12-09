//! The Wayland side: a data device of our own on the window's connection.
//! The compositor tells every data device of the program about a drag, and a
//! selection may be set from any of them with the serial of an input event.

// An object's id tells it apart for as long as the program runs: what can
// change in it plays no part in its hash.
#![allow(clippy::mutable_key_type)]

use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use iced::futures::channel::{mpsc, oneshot};
use iced::futures::{Stream, StreamExt};
use smithay_client_toolkit as sctk;

use sctk::data_device_manager::data_device::{DataDevice, DataDeviceData, DataDeviceHandler};
use sctk::data_device_manager::data_offer::{DataOfferHandler, DragOffer};
use sctk::data_device_manager::data_source::{CopyPasteSource, DataSourceHandler};
use sctk::data_device_manager::{DataDeviceManagerState, ReadPipe, WritePipe};
use sctk::dispatch2::Dispatch2;
use sctk::reexports::calloop::channel::{self, Channel, Sender};
use sctk::reexports::calloop::{EventLoop, LoopHandle, PostAction};
use sctk::reexports::calloop_wayland_source::WaylandSource;
use sctk::reexports::client::globals::{registry_queue_init, GlobalList};
use sctk::reexports::client::protocol::wl_data_device::WlDataDevice;
use sctk::reexports::client::protocol::wl_data_device_manager::DndAction;
use sctk::reexports::client::protocol::wl_data_source::WlDataSource;
use sctk::reexports::client::protocol::wl_keyboard::{self, WlKeyboard};
use sctk::reexports::client::protocol::wl_pointer::WlPointer;
use sctk::reexports::client::protocol::wl_seat::WlSeat;
use sctk::reexports::client::protocol::wl_surface::WlSurface;
use sctk::reexports::client::{Connection, Proxy, QueueHandle};
use sctk::registry::{ProvidesRegistryState, RegistryState};
use sctk::registry_handlers;
use sctk::seat::pointer::{PointerData, PointerEvent, PointerEventKind, PointerHandler};
use sctk::seat::{Capability, SeatHandler, SeatState};
use sctk::{delegate_dispatch2, delegate_registry};
use wayland_backend::client::{Backend, ObjectId};

use super::{listed_files, offered_as, Drag, OFFERED};

const URI_LIST: &str = "text/uri-list";
/// A list of files longer than this is not one.
const MOST: usize = 4 * 1024 * 1024;

enum Command {
    Copy(Vec<PathBuf>, bool),
    Read(oneshot::Sender<Option<String>>),
    /// The text of the clipboard, for the window, which waits for it.
    Text(std::sync::mpsc::Sender<Option<String>>),
    Picture(oneshot::Sender<Option<(Vec<u8>, &'static str)>>),
}

/// The types of a picture that are read, the best first, and the extension
/// of their files.
const PICTURE_TYPES: [(&str, &str); 4] = [
    ("image/png", "png"),
    ("image/jpeg", "jpg"),
    ("image/webp", "webp"),
    ("image/gif", "gif"),
];
const MOST_PICTURE: usize = 64 * 1024 * 1024;

/// The types of a text, the best first.
const TEXT_TYPES: [&str; 4] = [
    "text/plain;charset=utf-8",
    "text/plain;charset=UTF-8",
    "UTF8_STRING",
    "text/plain",
];
/// A text longer than this is not read (the app refuses long before).
const MOST_TEXT: usize = 64 * 1024 * 1024;
/// How long the window waits for a text: the program that has it may not
/// answer.
const TEXT_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

fn text_type(offered: &[String]) -> Option<&'static str> {
    TEXT_TYPES
        .into_iter()
        .find(|wanted| offered.iter().any(|o| o == wanted))
}

fn picture_type(offered: &[String]) -> Option<(&'static str, &'static str)> {
    PICTURE_TYPES
        .into_iter()
        .find(|(wanted, _)| offered.iter().any(|o| o == wanted))
}

/// The text of the clipboard, as the window reads it: at once. `None` when
/// there is none to be had here.
fn clipboard_text() -> Option<String> {
    let (reply, answer) = std::sync::mpsc::channel();
    if !send(Command::Text(reply)) {
        return None;
    }
    answer.recv_timeout(TEXT_WAIT).ok().flatten()
}

static COMMANDS: OnceLock<Mutex<Sender<Command>>> = OnceLock::new();
/// The compositor has what is needed.
static READY: AtomicBool = AtomicBool::new(false);

type Drags = (
    mpsc::UnboundedSender<Drag>,
    Mutex<Option<mpsc::UnboundedReceiver<Drag>>>,
);

fn drag_channel() -> &'static Drags {
    static DRAGS: OnceLock<Drags> = OnceLock::new();
    DRAGS.get_or_init(|| {
        let (sender, receiver) = mpsc::unbounded();
        (sender, Mutex::new(Some(receiver)))
    })
}

/// The drags over the window, for one listener.
pub fn drags() -> impl Stream<Item = Drag> {
    let taken = drag_channel().1.lock().ok().and_then(|mut r| r.take());
    match taken {
        Some(receiver) => receiver.left_stream(),
        None => iced::futures::stream::pending().right_stream(),
    }
}

/// Listens on the window's connection: `display` is its `wl_display`. Once.
pub fn start(display: usize) {
    if display == 0 || COMMANDS.get().is_some() {
        return;
    }
    let (sender, commands) = channel::channel();
    if COMMANDS.set(Mutex::new(sender)).is_err() {
        return;
    }
    // SAFETY: the display is that of the application's window, which lives as
    // long as the process: the app leaves with `process::exit`.
    let backend = unsafe { Backend::from_foreign_display(display as *mut _) };
    let connection = Connection::from_backend(backend);
    // Our data device is the latest one: the one told of the clipboard. The
    // window's own can't read it any more.
    iced_winit::clipboard::set_text_reader(clipboard_text);
    let _ = std::thread::Builder::new()
        .name("ardoise-files".into())
        .spawn(move || {
            let _ = work(connection, commands);
            READY.store(false, Ordering::Relaxed);
        });
}

fn send(command: Command) -> bool {
    READY.load(Ordering::Relaxed)
        && COMMANDS
            .get()
            .and_then(|c| c.lock().ok().map(|c| c.send(command).is_ok()))
            .unwrap_or(false)
}

/// Puts files in the clipboard; `false` when this is not the way here.
pub fn copy(paths: Vec<PathBuf>, cut: bool) -> bool {
    send(Command::Copy(paths, cut))
}

/// The list of files the clipboard holds, when it holds one.
pub async fn read() -> Option<String> {
    let (reply, answer) = oneshot::channel();
    if !send(Command::Read(reply)) {
        return None;
    }
    answer.await.ok().flatten()
}

/// Whether the clipboard is read here.
pub fn ready() -> bool {
    READY.load(Ordering::Relaxed)
}

/// The picture the clipboard holds, and the extension of its file.
pub async fn picture() -> Option<(Vec<u8>, &'static str)> {
    let (reply, answer) = oneshot::channel();
    if !send(Command::Picture(reply)) {
        return None;
    }
    answer.await.ok().flatten()
}

#[derive(Default)]
struct Seat {
    keyboard: Option<WlKeyboard>,
    pointer: Option<WlPointer>,
    device: Option<DataDevice>,
    /// That of the last key or button: a selection is set with it.
    serial: u32,
}

struct State {
    registry: RegistryState,
    seats_state: SeatState,
    manager: DataDeviceManagerState,
    seats: HashMap<ObjectId, Seat>,
    /// The seat that was used last.
    last: Option<ObjectId>,
    /// What is in the clipboard while it is ours.
    sources: Vec<(CopyPasteSource, Vec<PathBuf>, bool)>,
    /// Where the files dragged over the window are.
    over: Option<(f64, f64)>,
    queue: QueueHandle<State>,
    events: LoopHandle<'static, State>,
}

fn work(connection: Connection, commands: Channel<Command>) -> Option<()> {
    let (globals, queue): (GlobalList, _) = registry_queue_init(&connection).ok()?;
    let mut events = EventLoop::<State>::try_new().ok()?;
    let handle = events.handle();
    let qh = queue.handle();
    let seats_state = SeatState::new(&globals, &qh);
    let seats = seats_state
        .seats()
        .map(|seat| (seat.id(), Seat::default()))
        .collect();
    let mut state = State {
        registry: RegistryState::new(&globals),
        manager: DataDeviceManagerState::bind(&globals, &qh).ok()?,
        seats_state,
        seats,
        last: None,
        sources: Vec::new(),
        over: None,
        queue: qh,
        events: handle.clone(),
    };
    handle
        .insert_source(commands, |event, _, state| {
            if let channel::Event::Msg(command) = event {
                match command {
                    Command::Copy(paths, cut) => state.set_selection(paths, cut),
                    Command::Read(reply) => state.read_selection(reply),
                    Command::Text(reply) => state.read_text(reply),
                    Command::Picture(reply) => state.read_picture(reply),
                }
            }
        })
        .ok()?;
    WaylandSource::new(connection, queue).insert(handle).ok()?;
    READY.store(true, Ordering::Relaxed);
    loop {
        events.dispatch(None, &mut state).ok()?;
    }
}

fn non_blocking(fd: std::os::fd::RawFd) -> bool {
    // SAFETY: `fd` is that of a pipe this thread holds open.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    // SAFETY: the same, with the flags just read.
    flags >= 0 && unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } >= 0
}

impl State {
    /// Reads a pipe to its end, without waiting on it, then calls `done`.
    fn receive(&self, pipe: ReadPipe, most: usize, done: impl FnOnce(Vec<u8>) + 'static) {
        if !non_blocking(pipe.as_raw_fd()) {
            return;
        }
        let mut done = Some(done);
        let mut text = Vec::new();
        let _ = self.events.insert_source(pipe, move |_, file, _| {
            // SAFETY: the file is read, never closed or replaced.
            let file = unsafe { file.get_mut() };
            let mut buffer = [0; 4096];
            loop {
                match file.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(n) if text.len() + n <= most => text.extend_from_slice(&buffer[..n]),
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        return PostAction::Continue;
                    }
                    _ => {
                        text.clear();
                        break;
                    }
                }
            }
            if let Some(done) = done.take() {
                done(std::mem::take(&mut text));
            }
            PostAction::Remove
        });
    }

    fn seat(&self) -> Option<&Seat> {
        self.last.as_ref().and_then(|id| self.seats.get(id))
    }

    fn set_selection(&mut self, paths: Vec<PathBuf>, cut: bool) {
        let Some((device, serial)) = self
            .seat()
            .and_then(|s| Some((s.device.as_ref()?, s.serial)))
        else {
            return;
        };
        let source = self.manager.create_copy_paste_source(&self.queue, OFFERED);
        source.set_selection(device, serial);
        self.sources.push((source, paths, cut));
    }

    fn read_selection(&mut self, reply: oneshot::Sender<Option<String>>) {
        let pipe = self
            .seat()
            .and_then(|s| s.device.as_ref()?.data().selection_offer())
            .filter(|offer| offer.with_mime_types(|m| m.iter().any(|m| m == URI_LIST)))
            .and_then(|offer| offer.receive(URI_LIST.to_string()).ok());
        match pipe {
            Some(pipe) => self.receive(pipe, MOST, move |text| {
                let files = listed_files(&String::from_utf8_lossy(&text));
                let lines: Vec<_> = files.iter().map(|p| p.to_string_lossy()).collect();
                let _ = reply.send((!lines.is_empty()).then(|| lines.join("\n")));
            }),
            None => {
                let _ = reply.send(None);
            }
        }
    }

    fn read_text(&mut self, reply: std::sync::mpsc::Sender<Option<String>>) {
        let pipe = self
            .seat()
            .and_then(|s| s.device.as_ref()?.data().selection_offer())
            .and_then(|offer| {
                let wanted = offer.with_mime_types(text_type)?;
                offer.receive(wanted.to_string()).ok()
            });
        match pipe {
            // Lines end as the editor writes them.
            Some(pipe) => self.receive(pipe, MOST_TEXT, move |text| {
                let text = String::from_utf8_lossy(&text);
                let text = text.replace("\r\n", "\n").replace('\r', "\n");
                let _ = reply.send((!text.is_empty()).then_some(text));
            }),
            None => {
                let _ = reply.send(None);
            }
        }
    }

    fn read_picture(&mut self, reply: oneshot::Sender<Option<(Vec<u8>, &'static str)>>) {
        let found = self
            .seat()
            .and_then(|s| s.device.as_ref()?.data().selection_offer())
            .and_then(|offer| {
                let (mime, extension) = offer.with_mime_types(picture_type)?;
                Some((offer.receive(mime.to_string()).ok()?, extension))
            });
        match found {
            Some((pipe, extension)) => self.receive(pipe, MOST_PICTURE, move |bytes| {
                let _ = reply.send((!bytes.is_empty()).then_some((bytes, extension)));
            }),
            None => {
                let _ = reply.send(None);
            }
        }
    }

    fn drag_offer(device: &WlDataDevice) -> Option<DragOffer> {
        device.data::<DataDeviceData>()?.drag_offer()
    }

    fn tell(drag: Drag) {
        let _ = drag_channel().0.unbounded_send(drag);
    }
}

impl DataDeviceHandler for State {
    fn enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        device: &WlDataDevice,
        x: f64,
        y: f64,
        _: &WlSurface,
    ) {
        let Some(offer) = Self::drag_offer(device) else {
            return;
        };
        // Only files are taken; they are copied, never moved away.
        if !offer.with_mime_types(|m| m.iter().any(|m| m == URI_LIST)) {
            return;
        }
        offer.accept_mime_type(offer.serial, Some(URI_LIST.to_string()));
        offer.set_actions(DndAction::Copy, DndAction::Copy);
        self.over = Some((x, y));
        Self::tell(Drag::Over(x as f32, y as f32));
    }

    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataDevice) {
        if self.over.take().is_some() {
            Self::tell(Drag::Left);
        }
    }

    fn motion(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataDevice, x: f64, y: f64) {
        if self.over.is_some() {
            self.over = Some((x, y));
            Self::tell(Drag::Over(x as f32, y as f32));
        }
    }

    fn selection(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataDevice) {}

    fn drop_performed(&mut self, _: &Connection, _: &QueueHandle<Self>, device: &WlDataDevice) {
        let (Some((x, y)), Some(offer)) = (self.over.take(), Self::drag_offer(device)) else {
            return;
        };
        let Ok(pipe) = offer.receive(URI_LIST.to_string()) else {
            return;
        };
        self.receive(pipe, MOST, move |text| {
            let files = listed_files(&String::from_utf8_lossy(&text));
            offer.finish();
            offer.destroy();
            Self::tell(if files.is_empty() {
                Drag::Left
            } else {
                Drag::Dropped(files, x as f32, y as f32)
            });
        });
    }
}

impl DataOfferHandler for State {
    fn source_actions(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &mut DragOffer,
        _: DndAction,
    ) {
    }

    fn selected_action(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &mut DragOffer,
        _: DndAction,
    ) {
    }
}

impl DataSourceHandler for State {
    fn send_request(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        asked: &WlDataSource,
        mime: String,
        pipe: WritePipe,
    ) {
        let contents = self
            .sources
            .iter()
            .find(|(source, ..)| source.inner() == asked)
            .and_then(|(_, paths, cut)| offered_as(&mime, paths, *cut));
        let Some(contents) = contents else {
            return;
        };
        if !non_blocking(pipe.as_raw_fd()) {
            return;
        }
        let mut written = 0;
        let _ = self.events.insert_source(pipe, move |_, file, _| {
            // SAFETY: the file is written, never closed or replaced.
            let file = unsafe { file.get_mut() };
            while written < contents.len() {
                match file.write(&contents[written..]) {
                    Ok(n) if n > 0 => written += n,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        return PostAction::Continue;
                    }
                    _ => break,
                }
            }
            PostAction::Remove
        });
    }

    fn cancelled(&mut self, _: &Connection, _: &QueueHandle<Self>, gone: &WlDataSource) {
        self.sources.retain(|(source, ..)| source.inner() != gone);
    }

    fn accept_mime(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlDataSource,
        _: Option<String>,
    ) {
    }

    fn dnd_dropped(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataSource) {}

    fn dnd_finished(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataSource) {}

    fn action(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlDataSource, _: DndAction) {}
}

impl SeatHandler for State {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seats_state
    }

    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, seat: WlSeat) {
        self.seats.entry(seat.id()).or_default();
    }

    fn new_capability(
        &mut self,
        _: &Connection,
        qh: &QueueHandle<Self>,
        seat: WlSeat,
        capability: Capability,
    ) {
        let entry = self.seats.entry(seat.id()).or_default();
        if entry.device.is_none() {
            entry.device = Some(self.manager.get_data_device(qh, &seat));
        }
        match capability {
            Capability::Keyboard if entry.keyboard.is_none() => {
                entry.keyboard = Some(seat.get_keyboard(qh, KeyboardSeat(seat.id())));
            }
            Capability::Pointer if entry.pointer.is_none() => {
                entry.pointer = self.seats_state.get_pointer(qh, &seat).ok();
            }
            _ => {}
        }
    }

    fn remove_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        seat: WlSeat,
        capability: Capability,
    ) {
        let Some(entry) = self.seats.get_mut(&seat.id()) else {
            return;
        };
        match capability {
            Capability::Keyboard => {
                if let Some(keyboard) = entry.keyboard.take().filter(|k| k.version() >= 3) {
                    keyboard.release();
                }
            }
            Capability::Pointer => {
                if let Some(pointer) = entry.pointer.take().filter(|p| p.version() >= 3) {
                    pointer.release();
                }
            }
            _ => {}
        }
    }

    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, seat: WlSeat) {
        self.seats.remove(&seat.id());
    }
}

impl PointerHandler for State {
    fn pointer_frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        pointer: &WlPointer,
        events: &[PointerEvent],
    ) {
        let Some(id) = pointer.data::<PointerData<()>>().map(|d| d.seat().id()) else {
            return;
        };
        for event in events {
            if let PointerEventKind::Press { serial, .. }
            | PointerEventKind::Release { serial, .. } = event.kind
            {
                if let Some(seat) = self.seats.get_mut(&id) {
                    seat.serial = serial;
                    self.last = Some(id.clone());
                }
            }
        }
    }
}

/// What a keyboard of ours carries: the seat it is of.
struct KeyboardSeat(ObjectId);

impl Dispatch2<WlKeyboard, State> for KeyboardSeat {
    fn event(
        &self,
        state: &mut State,
        _: &WlKeyboard,
        event: wl_keyboard::Event,
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        // Only the serials are kept: nothing typed is looked at.
        if let wl_keyboard::Event::Key { serial, .. }
        | wl_keyboard::Event::Modifiers { serial, .. }
        | wl_keyboard::Event::Enter { serial, .. } = event
        {
            if let Some(seat) = state.seats.get_mut(&self.0) {
                seat.serial = serial;
                state.last = Some(self.0.clone());
            }
        }
    }
}

impl ProvidesRegistryState for State {
    registry_handlers![SeatState];

    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
}

// Every object the toolkit makes says by its data how its events are heard
// (the keyboard's, above, too).
delegate_dispatch2!(State);
delegate_registry!(State);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_best_type_of_a_text_is_asked_for() {
        let offered =
            |types: &[&str]| -> Vec<String> { types.iter().map(|t| t.to_string()).collect() };
        assert_eq!(
            text_type(&offered(&[
                "text/html",
                "UTF8_STRING",
                "text/plain;charset=utf-8"
            ])),
            Some("text/plain;charset=utf-8")
        );
        assert_eq!(text_type(&offered(&["text/plain"])), Some("text/plain"));
        assert_eq!(text_type(&offered(&["image/png", "text/uri-list"])), None);
        assert_eq!(
            picture_type(&offered(&["text/html", "image/jpeg", "image/png"])),
            Some(("image/png", "png"))
        );
        assert_eq!(picture_type(&offered(&["image/tiff"])), None);
        // Without a connection, the library is left to read.
        assert_eq!(clipboard_text(), None);
    }
}
