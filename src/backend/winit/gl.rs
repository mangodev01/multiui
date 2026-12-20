use std::{collections::VecDeque, num::NonZeroU32, time::Duration};

use glam::{IVec2, UVec2, Vec2};
use glow::{HasContext, NativeProgram};
use glutin::{config::{ConfigTemplateBuilder, GlConfig}, context::{ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext}, display::GlDisplay, surface::{GlSurface as _, Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface}};
use winit::{application::ApplicationHandler, dpi::LogicalSize, event::{ElementState, TouchPhase, WindowEvent}, event_loop::EventLoop, keyboard::{NativeKeyCode, PhysicalKey}, platform::pump_events::{EventLoopExtPumpEvents, PumpStatus}, raw_window_handle::{HasDisplayHandle, HasWindowHandle}, window::{Fullscreen, Window, WindowAttributes}};

use crate::{backend::{Backend, BackendError, RenderCmd, ShaderType}, err, event, graphics::{self, Rect}, key::{Key, MouseButton}, win::{self, WindowSize, WindowSpec}};

const PRIMITIVE_VERT: &str = include_str!("../gl/primitive.vert");
const PRIMITIVE_FRAG: &str = include_str!("../gl/primitive.frag");

#[derive(Debug)]
pub struct WinitGlBackend {
	pub window: Option<Window>,
	pub spec: Option<WindowSpec>,
	pub event_loop: Option<EventLoop<()>>,
	pub queued_events: VecDeque<event::Event>,
	pub running: bool,
	pub gl_display: Option<glutin::display::Display>,
	pub gl_surface: Option<Surface<WindowSurface>>,
	pub gl_context: Option<PossiblyCurrentContext>,
	pub gl: Option<glow::Context>,
	pub clip_stack: Vec<Rect>,
	pub primitives: Option<NativeProgram>,
	pub vao: Option<glow::VertexArray>,
	pub vbo: Option<glow::Buffer>,
	pub viewport_width: u32,
	pub viewport_height: u32,
	pub occluded: bool,
	pub col_loc: Option<glow::UniformLocation>,
	pub res_loc: Option<glow::UniformLocation>,
	pub vbo_cap: i32,
	rect_vertices: Vec<ColoredVertex>
}

impl Default for WinitGlBackend {
    fn default() -> Self {
        Self { 
			window: None,
			spec: None,
			event_loop: None,
			queued_events: VecDeque::new(),
			running: false,
			gl_display: None,
			gl_surface: None,
			gl_context: None,
			gl: None,
			clip_stack: vec![],
			primitives: None,
			vao: None,
			vbo: None,
			viewport_width: 0,
			viewport_height: 0,
			occluded: false,
			col_loc: None,
			res_loc: None,
            rect_vertices: vec![],
			vbo_cap: 0
		}
    }
}

impl WinitGlBackend {
	/// MUST BE CALLED WITH A VALID GL CONTEXT OR PANIC
	/// returns: (native vertex shader, native fragment shader)
	fn compile_primitives(&self) -> err::Result<NativeProgram> {
		let gl = self.gl.as_ref().unwrap();

		unsafe {
			// vert
			let vert = gl
				.create_shader(glow::VERTEX_SHADER)
				.map_err(|desc| err::Error::Backend(BackendError::ShaderCompilationError(ShaderType::Vert, desc)))?;

			gl.shader_source(vert, PRIMITIVE_VERT);
			gl.compile_shader(vert);

			if !gl.get_shader_compile_status(vert) {
				let log = gl.get_shader_info_log(vert);
				gl.delete_shader(vert);

				return Err(err::Error::Backend(BackendError::ShaderCompilationError(ShaderType::Vert, log)));
			}

			// frag
			let frag = gl
				.create_shader(glow::FRAGMENT_SHADER)
				.map_err(|desc| err::Error::Backend(BackendError::ShaderCompilationError(ShaderType::Frag, desc)))?;

			gl.shader_source(frag, PRIMITIVE_FRAG);
			gl.compile_shader(frag);

			if !gl.get_shader_compile_status(frag) {
				let log = gl.get_shader_info_log(frag);
				gl.delete_shader(frag);
				gl.delete_shader(vert);

				return Err(err::Error::Backend(BackendError::ShaderCompilationError(ShaderType::Frag, log)));
			}

			let prog = gl.create_program()
				.map_err(|desc| err::Error::Backend(BackendError::ShaderProgramLinkingError(desc)))?;

			gl.attach_shader(prog, vert);
			gl.attach_shader(prog, frag);

			gl.link_program(prog);

			if !gl.get_program_link_status(prog) {
				let log = gl.get_program_info_log(prog);

				gl.delete_program(prog);

				gl.delete_shader(vert);
				gl.delete_shader(frag);

				return Err(err::Error::Backend(BackendError::ShaderProgramLinkingError(log)));
			}

			gl.detach_shader(prog, vert);
			gl.detach_shader(prog, frag);

			gl.delete_shader(vert);
			gl.delete_shader(frag);

			Ok(prog)
		}
	}

	fn verts_for<'a>(&self, rect: &'a Rect, color: &graphics::Color) -> [ColoredVertex; 6] {
		let x1 = rect.a.x;
		let y1 = rect.a.y;
		let x2 = rect.b.x;
		let y2 = rect.b.y;

		let colored = |x: f32, y: f32, color: &graphics::Color| {
			ColoredVertex { pos: [x, y], color: [color.r as f32, color.g as f32, color.b as f32, color.a as f32] }
		};

		[
			colored(x1, y1, color),
			colored(x2, y1, color),
			colored(x2, y2, color),
			colored(x1, y1, color),
			colored(x2, y2, color),
			colored(x1, y2, color)
		]
	}
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct ColoredVertex {
	pos: [f32; 2],
	color: [f32; 4]
}

impl ApplicationHandler for WinitGlBackend {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
		let Some(ref spec) = self.spec else {
			event_loop.exit();
			return;
		};

		if self.window.is_some() {
			return;
		}

		let window_attrs = WindowAttributes::default()
			.with_decorations(spec.decorated)
			.with_title(&spec.title)
			.with_visible(spec.visible);

		let window_attrs = match spec.size {
			WindowSize::Fullscreen { monitor } => {
				if let Some(monitor) = monitor {
					let monitors = event_loop.available_monitors().collect::<Vec<_>>();
					let monitor = monitors.get(monitor as usize);

					window_attrs.with_fullscreen(Some(Fullscreen::Borderless(monitor.cloned())))
				} else {
					window_attrs.with_fullscreen(None)
				}
			},
			WindowSize::Windowed { width, height } => {
				window_attrs.with_inner_size(LogicalSize::new(width, height))
			}
		};

		let win = event_loop
			.create_window(window_attrs).unwrap();

		println!("window created: {:?}", win.id());
		println!("visible: {:?}", win.is_visible());
		println!("size: {:?}", win.inner_size());

		win.request_redraw();

		let disp = win.display_handle().unwrap().as_raw();
		let wind = win.window_handle().unwrap().as_raw();

		// TODO: config
		let api_pref = glutin::display::DisplayApiPreference::Egl;
		let gl_disp = unsafe { glutin::display::Display::new(disp, api_pref).unwrap() };

		let template = ConfigTemplateBuilder::new().with_alpha_size(8).build();
		let conf = unsafe { gl_disp.find_configs(template).unwrap() }.reduce(|a,b| if a.num_samples() < b.num_samples() { a } else { b }).unwrap();
		let ctx_attrs = ContextAttributesBuilder::new().build(Some(wind));
		let non_current = unsafe { gl_disp.create_context(&conf, &ctx_attrs).unwrap() };

		let inner_size = win.inner_size();
		let attrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
			wind,
			NonZeroU32::new(inner_size.width.max(1)).unwrap(),
			NonZeroU32::new(inner_size.height.max(1)).unwrap()
		);

		let surface = unsafe { gl_disp.create_window_surface(&conf, &attrs).unwrap() };

		let ctx = non_current.make_current(&surface).unwrap();
		let gl = unsafe { glow::Context::from_loader_function_cstr(|s| gl_disp.get_proc_address(s)) };

		self.gl = Some(gl);
		self.gl_context = Some(ctx);
		self.gl_surface = Some(surface);
		self.gl_display = Some(gl_disp);
		self.window = Some(win);

		self.gl_surface.as_ref().unwrap().set_swap_interval(self.gl_context.as_ref().unwrap(), SwapInterval::DontWait).unwrap();

		let primitives = self.compile_primitives().unwrap();
		self.primitives = Some(primitives);

		self.vbo_cap = 0;

		unsafe {
			// borrow checker moment
			let gl = self.gl.as_ref().unwrap();

			gl.use_program(self.primitives);

			self.res_loc = gl.get_uniform_location(primitives, "uRes");

			self.viewport_width = inner_size.width;
			self.viewport_height = inner_size.height;

			gl.uniform_2_f32(self.res_loc.as_ref(), self.viewport_width as f32, self.viewport_height as f32);

			gl.viewport(0, 0, inner_size.width as i32, inner_size.height as i32);

			self.vao = Some(gl
				.create_vertex_array()
				.map_err(|err| err::Error::Backend(BackendError::VertexGenerationError(err))).unwrap());

			self.vbo = Some(gl
				.create_buffer()
				.map_err(|err| err::Error::Backend(BackendError::VertexGenerationError(err))).unwrap());

			gl.bind_vertex_array(self.vao);
			gl.bind_buffer(glow::ARRAY_BUFFER, self.vbo);

			gl.buffer_data_size(glow::ARRAY_BUFFER, self.vbo_cap, glow::DYNAMIC_DRAW);

			let stride = std::mem::size_of::<ColoredVertex>() as i32;

			gl.enable_vertex_attrib_array(0);
			gl.vertex_attrib_pointer_f32(
				0, 2, glow::FLOAT, false, stride, 0,
			);

			gl.enable_vertex_attrib_array(1);
			gl.vertex_attrib_pointer_f32(
				1, 4, glow::FLOAT, false, stride,
				2 * std::mem::size_of::<f32>() as i32,
			);

		}
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
		if self.window.as_ref().is_none_or(|x| x.id() != window_id) {
			return;
		}

		match event {
			WindowEvent::Occluded(occluded) => {
				self.queued_events.push_back(
					event::Event::Occluded { occluded }
				);

				self.occluded = occluded;
			},
			WindowEvent::Resized(size) => {
				if let (Some(surface), Some(context)) = (&self.gl_surface, &self.gl_context) {
					let w = size.width.max(1);
					let h = size.height.max(1);

					surface.resize(
						context,
						NonZeroU32::new(w).unwrap(),
						NonZeroU32::new(h).unwrap(),
					);

					unsafe {
						let gl = self.gl.as_ref().unwrap();

						self.viewport_width  = w;
						self.viewport_height = h;

						gl.viewport(0, 0, w as i32, h as i32);
					}
				}
				self.queued_events.push_back(
					event::Event::Resized { pos: UVec2::new(size.width, size.height) }
				);
			}
			WindowEvent::Moved(pos) => {
				self.queued_events.push_back(
					event::Event::Moved { pos: IVec2::new(pos.x, pos.y) }
				);
			},
			WindowEvent::CloseRequested => {
				self.queued_events.push_back(event::Event::ShouldClose);
				event_loop.exit();
			},
			WindowEvent::DroppedFile(path_buf) => self.queued_events.push_back(event::Event::DroppedFile {
				path: path_buf
			}),
			WindowEvent::HoveredFile(path_buf) => self.queued_events.push_back(event::Event::HoveredFile {
				path: path_buf
			}),
			WindowEvent::HoveredFileCancelled => self.queued_events.push_back(event::Event::HoveredFileCanceled),
			WindowEvent::Focused(focused) => self.queued_events.push_back(if focused { event::Event::Focused } else { event::Event::LostFocus }),
			WindowEvent::KeyboardInput { event, .. } => {
				if event.repeat {
					return;
				}

				let keys = match event.physical_key {
					PhysicalKey::Unidentified(native) =>  {
						match native {
							NativeKeyCode::MacOS(k) => Key::from_macos_native(k),
							NativeKeyCode::Windows(k) => Key::from_windows_native(k),
							NativeKeyCode::Xkb(k) => Key::from_xkb_native(k),
							NativeKeyCode::Android(k) => Key::from_android_native(k),
							NativeKeyCode::Unidentified => None,
						}
					}
					PhysicalKey::Code(key_code) => Key::from_winit(key_code),
				};

				if let Some(keys) = keys {
					for key in keys {
						self.queued_events.push_back(match event.state {
							ElementState::Pressed => event::Event::KeyDown { key },
							ElementState::Released => event::Event::KeyUp { key },
						});
					}
				} else {
					eprintln!("[multiui::backend::winit::gl] unknown key");
				}
			},
			WindowEvent::MouseInput { state, button, .. } => {
				if state.is_pressed() {
					self.queued_events.push_back(event::Event::MouseDown { btn: MouseButton::from_winit(button) });
				} else {
					self.queued_events.push_back(event::Event::MouseUp { btn: MouseButton::from_winit(button) });
				}
			},
			WindowEvent::CursorMoved { position, .. } => {
				let pos = Vec2::new(position.x as f32, position.y as f32);

				self.queued_events.push_back(
					event::Event::MouseMoved {
						pos
					}
				);
			},
			WindowEvent::Touch(touch) => {
				if !matches!(touch.phase, TouchPhase::Cancelled) {
					self.queued_events.push_back(
						event::Event::MouseMoved {
							pos: Vec2::new(touch.location.x as f32, touch.location.y as f32)
						}
					);
				}

				match touch.phase {
					TouchPhase::Started => {
						self.queued_events.push_back(event::Event::MouseDown { btn: MouseButton::Left });
					},
					TouchPhase::Ended | TouchPhase::Cancelled => {
						self.queued_events.push_back(event::Event::MouseUp { btn: MouseButton::Left });
					},
					_ => {}
				}
			},
			_ => {}
		}
		//self.queued_events.push_back(event);
    }
}

impl Backend for WinitGlBackend {
	fn init(&mut self, spec: &win::WindowSpec) -> err::Result<()> {
		self.spec = Some(spec.clone());
		self.event_loop = Some(EventLoop::new().map_err(|e| err::Error::Backend(BackendError::CreateWindowError(e.to_string())))?);
		self.running = true;

		Ok(())
	}

	fn poll(&mut self) -> err::Result<Vec<event::Event>> {
		let mut ev_loop = self.event_loop.take().unwrap();

		let status = ev_loop.pump_app_events(Some(Duration::ZERO), self);

		if let PumpStatus::Exit(code) = status {
			self.running = false;
			println!("exited with code {code}");
		}

		self.event_loop = Some(ev_loop);

		Ok(self.queued_events.drain(..).collect())
	}

	fn render(&mut self, queue: &crate::backend::RenderQueue) -> err::Result<()> {
		if self.occluded { return Ok(()) };

		let Some(ref gl) = self.gl else {
			return Err(err::Error::Backend(BackendError::RenderError("gl context isnt present :despair:".to_string())));
		};

		if self.primitives.is_none() {
			return Err(err::Error::Backend(BackendError::RenderError("primitive shaders haven't loaded successfully :despair:".to_string())));
		}

		unsafe { 
			gl.clear_color(0., 0., 0., 1.);
			gl.clear(glow::COLOR_BUFFER_BIT);

			for cmd in queue {
				match cmd {
					RenderCmd::Rect { rect, color } => {
						let verts = self.verts_for(&rect, color);

						self.rect_vertices.extend_from_slice(&verts);
					},
					RenderCmd::Text { text, pos, font, size, color } => {
						// TODO: text
					},
					RenderCmd::Circle { origin, radius, color } => {
					},
					RenderCmd::PushClip { area } => {
						gl.enable(glow::SCISSOR_TEST);
						gl.scissor(area.a.x as i32, area.a.y as i32, (area.b.x - area.a.x) as i32, (area.b.y - area.b.y) as i32);

						self.clip_stack.push(area.clone());
					},
					RenderCmd::PopClip => {
						let prev_clip = self.clip_stack.pop();

						if let Some(clip) = prev_clip {
							gl.scissor(clip.a.x as i32, clip.a.y as i32, (clip.b.x - clip.a.x) as i32, (clip.b.y - clip.b.y) as i32);
						}
					},
				}
			}

			let bytes: &[u8] = bytemuck::cast_slice(&self.rect_vertices);

			if bytes.len() as i32 > self.vbo_cap {
				self.vbo_cap = bytes.len().next_power_of_two() as i32;
				gl.buffer_data_size(glow::ARRAY_BUFFER, self.vbo_cap, glow::DYNAMIC_DRAW);
			}
			gl.buffer_sub_data_u8_slice(glow::ARRAY_BUFFER, 0, bytes);
			gl.draw_arrays(glow::TRIANGLES, 0, self.rect_vertices.len() as i32);
		};

		self.gl_surface
			.as_ref()
			.unwrap()
			.swap_buffers(self.gl_context.as_ref().unwrap())
			.map_err(|x| err::Error::Backend(BackendError::RenderError(format!("something: {}", x))))?;

		unsafe {
			self.gl.as_ref().unwrap().finish();
		}

		self.rect_vertices.clear();

		Ok(())
	}

	fn destroy(&mut self) -> err::Result<()> {
		unsafe {
			let gl = self.gl.as_ref().unwrap();

			if let Some(vao) = self.vao.take() {
				gl.delete_vertex_array(vao);
			}

			if let Some(vbo) = self.vbo.take() {
				gl.delete_buffer(vbo);
			}

			if let Some(program) = self.primitives.take() {
				gl.delete_program(program);
			}
		}
		Ok(())
	}

	fn dispatch(&mut self, ev: event::Event) {
		self.queued_events.push_back(ev);
	}

	fn dispatch_to_front(&mut self, ev: event::Event) {
		self.queued_events.push_front(ev);
	}

	fn is_running(&self) -> bool {
		self.running
	}
}
