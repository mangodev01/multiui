use multiui::prelude::*;

#[derive(Default, Debug, Clone)]
pub struct BasicWindowApp;

impl App for BasicWindowApp {
    fn setup(&mut self, _ui: &mut Ui) {
	}

    fn update(&mut self, ui: &mut Ui) {
		if ui.key(Key::Q | Key::Esc) {
			std::process::exit(0);
		}

		//ui.add("btn", Button);

		ui.draw()
            .image("parrot", include_bytes!("parrot.jpg"), Rect::from_start_and_size(0., 0., 120., 120.));
	}

    fn destroy(&mut self) {
	}
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let spec = WindowSpec::default()
		.title(concat!(env!("CARGO_BIN_NAME"), " - multiui example"))
		.resizable(true)
		.decorated(true)
		.visible(true)
		.windowed(1920, 1080);

	let mut win = Window::new(spec, BasicWindowApp::default(), gl::WinitGlBackend::default());

	win.on::<MouseDown>(|btn| {
		println!("mouse down: {:#?}", btn);
	});

	win.on::<MouseUp>(|btn| {
		println!("mouse up: {:#?}", btn);
	});

	win.on::<KeyDown>(|key| {
		println!("key down: {:#?}", key);
	});

	win.on::<KeyUp>(|key| {
		println!("key up: {:#?}", key);
	});

	let b = win.backend_mut();

	b.dispatch(Event::MouseDown { btn: MouseButton::Left });
	b.dispatch(Event::MouseUp { btn: MouseButton::Left });

	println!("{:#?}", win.spec());

	win.run()?;

	Ok(())
}
