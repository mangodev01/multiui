use std::time::{Duration, Instant};

use crate::{app, backend::self, err, event::{self, MouseMoved}, ui};

/// ignored when targetting web
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowSize {
	Windowed {
		width: u32,
		height: u32
	},
	Fullscreen {
		/// use primary monitor if None
		monitor: Option<u32>
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowSpec {
	pub title: String,
	pub size: WindowSize,
	pub resizable: bool,
	pub decorated: bool,
	pub visible: bool,
	pub icon: Option<image::RgbaImage>,
	pub min_size: Option<(u32, u32)>,
	pub max_size: Option<(u32, u32)>,
	pub max_fps: Option<u32>
}

impl WindowSpec {
	/// set window title
	pub fn title(mut self, title: impl Into<String>) -> Self {
		self.title = title.into();
		self
	}

	/// set window size
	pub fn size(mut self, size: WindowSize) -> Self {
		self.size = size;
		self
	}

	/// shorthand for .size(WindowSize::Windowed { width, height })
	pub fn windowed(mut self, width: u32, height: u32) -> Self {
		self.size = WindowSize::Windowed { width, height };
		self
	}

	/// set window size to fullscreen (primary monitor)
	pub fn fullscreen(&mut self) -> &mut Self {
		self.size = WindowSize::Fullscreen { monitor: None };
		self
	}

	/// set window size to fullscreen (on specific monitor)
	pub fn fullscreen_on(mut self, mon: u32) -> Self {
		self.size = WindowSize::Fullscreen { monitor: Some(mon) };
		self
	}

	/// set window size to fullscreen (with an optional monitor)
	pub fn fullscreen_opt(mut self, mon: Option<u32>) -> Self {
		self.size = WindowSize::Fullscreen { monitor: mon };
		self
	}

	/// sets whether or not the window will be resizable
	pub fn resizable(mut self, resizable: bool) -> Self {
		self.resizable = resizable;
		self
	}

	/// sets whether or not the window will be decorated
	pub fn decorated(mut self, decorated: bool) -> Self {
		self.decorated = decorated;
		self
	}

	/// sets the window icon
	pub fn icon_custom(mut self, icon: impl Into<image::RgbaImage>) -> Self {
		self.icon = Some(icon.into());
		self
	}

	/// sets the window icon but loads it for you
	pub fn icon(&mut self, icon: &[u8]) -> err::Result<&mut Self> {
		self.icon = Some(image::load_from_memory(icon).map_err(err::Error::ImageLoad)?.into_rgba8());

		Ok(self)
	}

	/// sets the minimum size of the window (applicable to resizable windows)
	pub fn min_size(mut self, w: u32, h: u32) -> Self {
		self.min_size = Some((w, h));
		self
	}

	/// sets the maximum size of the window (applicable to resizable windows)
	pub fn max_size(mut self, w: u32, h: u32) -> Self {
		self.max_size = Some((w, h));
		self
	}

	pub fn visible(mut self, visible: bool) -> Self {
		self.visible = visible;
		self
	}

	pub fn max_fps(mut self, fps: u32) -> Self {
		self.max_fps = Some(fps);
		self
	}

	pub fn max_fps_opt(mut self, fps: Option<u32>) -> Self {
		self.max_fps = fps;
		self
	}

	pub fn no_max_fps(mut self) -> Self {
		self.max_fps = None;
		self
	}
}

impl Default for WindowSpec {
    fn default() -> Self {
        Self { 
			title: "multiui app".to_string(),
			size: WindowSize::Windowed { width: 1920, height: 1080 },
			resizable: true,
			decorated: true,
			icon: None,
			min_size: None,
			max_size: None,
			visible: true,
			max_fps: None
		}
    }
}

pub struct Window<B: backend::Backend = backend::NullBackend> {
	pub spec: WindowSpec,
	pub app: Box<dyn app::App>,
	pub backend: B,
	pub ui: ui::Ui,
}

impl Window<backend::NullBackend> {
	/// constructs a window with the null backend
	/// see also
	/// - [`backend::NullBackend`]
	/// - [`backend::Backend`]
	pub fn new_null_backend(spec: WindowSpec, app: impl app::App + 'static) -> Self {
		Self {
			spec,
			app: Box::new(app),
			backend: backend::NullBackend::default(),
			ui: ui::Ui::new(),
		}
	}
}

impl<B: backend::Backend> Window<B> {
	pub fn new(spec: WindowSpec, app: impl app::App + 'static, backend: B) -> Self {
		Self {
			spec,
			app: Box::new(app),
			backend,
			ui: ui::Ui::new(),
		}
	}

	pub fn backend(&self) -> &B {
		&self.backend
	}

	pub fn backend_mut(&mut self) -> &mut B {
		&mut self.backend
	}

	pub fn spec(&self) -> &WindowSpec {
		&self.spec
	}

	pub fn on<E: event::EventType>(&mut self, cb: impl FnMut(E::Args) + 'static) {
		self.ui.on::<E>(cb);
	}

	pub fn run(&mut self) -> err::Result<()> {
		let mut fps_start = Instant::now();
		let mut frames = 0u64;
		let mut next_frame = Instant::now();

		self.backend.init(&self.spec)?;

		self.app.setup(&mut self.ui);

		'main: {
			while self.backend.is_running() {
				let evs = self.backend.poll()?;

				for ev in evs {
					if let event::Event::MouseMoved { pos } = ev {
						self.ui.set_mouse(pos);
					}

					if let event::Event::KeyDown { key } = ev {
						self.ui.set_key_down(key);
					}

					if let event::Event::KeyUp { key } = ev {
						self.ui.set_key_up(key);
					}

					if let event::Event::CharTyped { .. } = ev {
						if self.ui.keys_down.iter().any(|x| x.is_control_mod()) {
							continue;
						}
					}

					if matches!(ev, event::Event::ShouldClose) {
						break 'main;
					}

					self.app.event(&mut self.ui, &ev);

					for cb in self.ui.callbacks.iter_mut() {
						cb(&ev);
					}
				}

				debug_assert!(self.ui.render_queue.is_empty(), "rq wasnt cleared last frame");

				self.app.update(&mut self.ui);

				for (h, bytes) in std::mem::take(&mut self.ui.font_bytes) {
					self.backend.define_font(h, &bytes);
				}

				self.backend.render(&self.ui.render_queue)?;

				if let Some(max_fps) = self.spec.max_fps.filter(|&f| f > 0) {
					next_frame += Duration::from_secs_f64(1.0 / max_fps as f64);
					let now = Instant::now();

					if next_frame > now {
						let remaining = next_frame - now;
						if remaining > Duration::from_millis(1) {
							std::thread::sleep(remaining - Duration::from_millis(1));
						}

						while Instant::now() < next_frame {
							std::hint::spin_loop();
						}
					} else {
						next_frame = now;
					}
				}

				frames += 1;

				let now = Instant::now();

				let elapsed = now.duration_since(fps_start);

				if elapsed >= Duration::from_millis(32) {
					eprintln!("[multiui] fps: {:.1}", frames as f64 / elapsed.as_secs_f64());
					fps_start = now;
					frames = 0;
				}

				self.ui.clear();
			}
		}

		self.app.destroy();
		self.backend.destroy()?;

		Ok(())
	}
}
