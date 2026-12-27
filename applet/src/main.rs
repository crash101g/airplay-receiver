// SPDX-License-Identifier: GPL-3.0-only

//! COSMIC panel applet for AirPlay Receiver: shows whether a receiver is
//! running, and starts or stops it from the panel.

mod backend;

use std::time::Duration;

use backend::Status;
use cosmic::app::{Core, Task};
use cosmic::applet::token::subscription::{
    TokenRequest, TokenUpdate, activation_token_subscription,
};
use cosmic::applet::{menu_button, padded_control};
use cosmic::cctk::sctk::reexports::calloop;
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::window::Id;
use cosmic::iced::{Alignment, Length, Subscription};
use cosmic::widget::{column, divider, icon, row, text, toggler};
use cosmic::{Application, Element};

const ICON_OFF: &[u8] = include_bytes!("../resources/airplay-off-symbolic.svg");
const ICON_ON: &[u8] = include_bytes!("../resources/airplay-on-symbolic.svg");
const POLL: Duration = Duration::from_secs(3);

struct Applet {
    core: Core,
    popup: Option<Id>,
    status: Status,
    /// The state asked for, while a start or stop is under way.
    pending: Option<bool>,
    error: Option<String>,
    token_tx: Option<calloop::channel::Sender<TokenRequest>>,
}

#[derive(Clone, Debug)]
enum Message {
    TogglePopup,
    PopupClosed(Id),
    Tick,
    Status(Status),
    SetRunning(bool),
    Done(Result<(), String>),
    OpenApp,
    Opened(Result<(), String>),
    Token(TokenUpdate),
}

fn refresh() -> Task<Message> {
    cosmic::task::future(async { Message::Status(backend::status().await) })
}

impl Applet {
    fn close_popup(&mut self) -> Task<Message> {
        self.popup.take().map_or_else(Task::none, destroy_popup)
    }
}

impl Application for Applet {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "org.popos.AirPlayReceiverApplet";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, (): ()) -> (Self, Task<Message>) {
        let applet = Self {
            core,
            popup: None,
            status: Status::default(),
            pending: None,
            error: None,
            token_tx: None,
        };
        (applet, refresh())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            cosmic::iced::time::every(POLL).map(|_| Message::Tick),
            activation_token_subscription(0).map(Message::Token),
        ])
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TogglePopup => {
                if self.popup.is_some() {
                    return self.close_popup();
                }
                let Some(parent) = self.core.main_window_id() else {
                    return Task::none();
                };
                let id = Id::unique();
                self.popup = Some(id);
                self.error = None;
                let settings = self
                    .core
                    .applet
                    .get_popup_settings(parent, id, None, None, None);
                return Task::batch([get_popup(settings), refresh()]);
            }
            Message::PopupClosed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }
            }
            // With the popup closed only the icon shows, so skip the systemctl call.
            Message::Tick if self.popup.is_some() => return refresh(),
            Message::Tick => self.status.uxplay = backend::uxplay_running(),
            Message::Status(status) => self.status = status,
            Message::SetRunning(on) => {
                if self.pending.is_some() {
                    return Task::none();
                }
                self.pending = Some(on);
                self.error = None;
                return cosmic::task::future(async move {
                    Message::Done(if on {
                        backend::start().await
                    } else {
                        backend::stop().await
                    })
                });
            }
            Message::Done(result) => {
                self.pending = None;
                self.error = result.err();
                return refresh();
            }
            Message::OpenApp => {
                let request = TokenRequest {
                    app_id: Self::APP_ID.into(),
                    exec: String::new(),
                };
                // Without a token the app still opens, just maybe not in front.
                let asked = self
                    .token_tx
                    .as_ref()
                    .is_some_and(|tx| tx.send(request).is_ok());
                if !asked {
                    return cosmic::task::future(async {
                        Message::Opened(backend::open_app(None).await)
                    });
                }
            }
            Message::Token(TokenUpdate::Init(tx)) => self.token_tx = Some(tx),
            Message::Token(TokenUpdate::Finished) => self.token_tx = None,
            Message::Token(TokenUpdate::ActivationToken { token, .. }) => {
                return cosmic::task::future(async {
                    Message::Opened(backend::open_app(token).await)
                });
            }
            Message::Opened(Ok(())) => return self.close_popup(),
            Message::Opened(Err(error)) => self.error = Some(error),
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let svg = if self.status.is_on() {
            ICON_ON
        } else {
            ICON_OFF
        };
        self.core
            .applet
            .icon_button_from_handle(icon::from_svg_bytes(svg).symbolic(true))
            .on_press(Message::TogglePopup)
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Message> {
        let on = self.pending.unwrap_or_else(|| self.status.is_on());
        let mut switch = toggler(on);
        if self.status.installed && self.pending.is_none() {
            switch = switch.on_toggle(Message::SetRunning);
        }
        let summary = match (&self.error, self.pending) {
            (Some(error), _) => error.clone(),
            (None, Some(true)) => "Starting…".into(),
            (None, Some(false)) => "Stopping…".into(),
            (None, None) => self.status.summary(),
        };

        let header = row::with_children(vec![
            column::with_children(vec![
                text::body("AirPlay Receiver").into(),
                text::caption(summary).into(),
            ])
            .width(Length::Fill)
            .into(),
            switch.into(),
        ])
        .spacing(12)
        .align_y(Alignment::Center);

        let content = column::with_children(vec![
            padded_control(header).into(),
            padded_control(divider::horizontal::default()).into(),
            menu_button(text::body("Open AirPlay Receiver…"))
                .on_press(Message::OpenApp)
                .into(),
        ])
        .padding([8, 0]);

        self.core.applet.popup_container(content).into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<Applet>(())
}
