use multiui::{id, prelude::*};

#[derive(Default, Debug, Clone)]
pub struct BasicWindowApp {
    comic_sans: id::FontHandle,
	text: String,
    font_size: f64
}

impl App for BasicWindowApp {
    fn setup(&mut self, ui: &mut Ui) {
        self.comic_sans = ui.define_font(include_bytes!("comic_sans.ttf"));

		ui.on::<MouseDown>(|btn| {
			println!("mouse down: {:#?}", btn);
		});

		ui.on::<MouseUp>(|btn| {
			println!("mouse up: {:#?}", btn);
		});

        self.font_size = 16.;
	}

	fn event(&mut self, _ui: &mut Ui, ev: &Event) {
        if let Event::CharTyped { char } = ev {
            if *char == '\u{8}' {
                self.text.pop();
            } else {
                println!("char typed: {:#?}", char);
                self.text.push(*char);
            }
		}
	}

    fn update(&mut self, ui: &mut Ui) {
		if ui.down((Key::Ctrl & Key::Q) | Key::Esc) {
			std::process::exit(0);
		}

		//ui.add("btn", Button);

        if ui.down(Key::Ctrl & Key::Equal) {
            self.font_size += 0.1;
        }

        if ui.down(Key::Ctrl & Key::Minus) {
            self.font_size -= 0.1;
        }

		ui.draw()
            .image(
                "image",
                include_bytes!("image.png"),
                Rect::from_start_and_size(0., 0., 1920., 1080.)
            )
            .text(
                self.comic_sans,
                glam::Vec2::new(20., 0.),
                self.font_size,
                Color::BLACK,
				self.text.clone()
            );
	}

    fn destroy(&mut self) {
	}
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let spec = WindowSpec::default()
		.title(concat!(env!("CARGO_BIN_NAME"), " - multiui example"))
		.resizable(false)
		.decorated(true)
		.visible(true)
		.windowed(1920, 1080);

	let mut win = Window::new(spec, BasicWindowApp::default(), gl::WinitGlBackend::default());

	//let b = win.backend_mut();

	//b.dispatch(Event::CharTyped { char: 'm' });
	//b.dispatch(Event::CharTyped { char: 'e' });
	//b.dispatch(Event::CharTyped { char: 'o' });
	//b.dispatch(Event::CharTyped { char: 'w' });

	println!("{:#?}", win.spec());

	win.run()?;

	Ok(())
}
