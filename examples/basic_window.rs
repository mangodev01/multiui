use multiui::prelude::*;

const RECT_COUNT: usize = 100_000;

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

		//ui.draw()
		//	.hover_rect(Rect::from_start_and_size(0., 0., 100., 100.), Color::RED, Color::GREEN)
		//	.hover_rect(Rect::from_start_and_size(120., 0., 100., 100.), Color::RED, Color::GREEN);
        let cols = (RECT_COUNT as f32).sqrt().ceil() as usize;
        let rows = RECT_COUNT.div_ceil(cols);

        for (rect, col) in (0..RECT_COUNT)
            .map(|i| {
                let x = (i % cols) as f32 * (1920. / cols as f32);
                let y = (i / cols) as f32 * (1080. / rows as f32);

                (
                    Rect::from_start_and_size(x, y, 3., 3.),
                    Color::WHITE,
                )
            }) {

            ui.draw()
                .rect(rect, col);
        }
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
