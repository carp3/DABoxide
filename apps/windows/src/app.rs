//! Trial: does WinUI 3 with a tray icon work from Rust?

use windows_reactor::*;

#[derive(Clone)]
enum Message {
    Open,
    Menu(Key),
}

struct Tray;

impl Application for Tray {
    type Input = ();
    type Message = Message;

    fn create(_: &(), context: &ApplicationContext<Self>) -> Self {
        context.show_window("main");
        Self
    }

    fn update(&mut self, message: Message, context: &ApplicationContext<Self>) {
        match message {
            Message::Open => context.show_window("main"),
            Message::Menu(key) => match key.as_str() {
                Some("open") => context.show_window("main"),
                Some("exit") => context.exit(),
                _ => {}
            },
        }
    }

    fn view(&self, _: &(), context: &ApplicationViewContext<Self>) -> ApplicationView {
        ApplicationView::new()
            .window::<Main>("main", ())
            .notify_icon(
                "tray",
                NotifyIcon::new("DABoxide.ico")
                    .tooltip("DABoxide")
                    .on_activate(context.callback(|_| Message::Open))
                    .menu(Menu::new(
                        [
                            MenuItem::item("open", "Show DABoxide"),
                            MenuItem::separator("s"),
                            MenuItem::item("exit", "Quit"),
                        ],
                        context.callback(Message::Menu),
                    )),
            )
    }
}

struct Main {
    volume: f64,
}

impl Component for Main {
    type Input = ();
    type Message = f64;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self { volume: 75.0 }
    }

    fn update(&mut self, volume: f64, _: &ComponentContext<Self>) {
        self.volume = volume;
    }

    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        context.window_visuals(
            WindowVisuals::new()
                .client_size(900.0, 620.0)
                .backdrop(SystemBackdrop::Mica),
        );
        let content = StackPanel::new().spacing(16.0).margin(24.0).children((
            TextBlock::new().text("Bayern 3").font_size(32.0),
            TextBlock::new().text(format!("Volume {:.0} %", self.volume)),
            Slider::new()
                .maximum(100.0)
                .value(self.volume)
                .on_value_changed(context.callback(|v| v)),
            Button::new().content("Find stations"),
        ));
        context.window_frame("DABoxide", content)
    }
}

pub fn run() {
    if let Err(e) = App::run_application::<Tray>(()) {
        let _ = std::fs::write("error.txt", format!("{e:?}"));
    }
}
