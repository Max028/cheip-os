// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0

use std::{num::NonZeroU32, rc::Rc};

use i_slint_core::platform::PlatformError;
use i_slint_core::renderer::DrawOutcome;
use i_slint_renderer_femtovg::FemtoVGRendererExt;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use glutin::{
    context::{ContextApi, ContextAttributesBuilder},
    display::GetGlDisplay,
    prelude::*,
    surface::{SurfaceAttributesBuilder, WindowSurface},
};

use crate::display::{Presenter, RenderingRotation, mdpdisplay::MdpDisplay as GbmDisplay};

pub struct FemtoVGMdpRendererAdapter {
    renderer:
        i_slint_renderer_femtovg::FemtoVGRenderer<i_slint_renderer_femtovg::opengl::OpenGLBackend>,
    gbm_display: Rc<GbmDisplay>,
    size: i_slint_core::api::PhysicalSize,
}

struct GlContextWrapper {
    glutin_context: glutin::context::PossiblyCurrentContext,
    glutin_surface: glutin::surface::Surface<glutin::surface::WindowSurface>,
    gbm_display: Rc<GbmDisplay>,
}

impl GlContextWrapper {
    fn new(gbm_display: &Rc<GbmDisplay>) -> Result<Self, PlatformError> {
        let (width, height) = (crate::display::mdpdisplay::WIDTH, crate::display::mdpdisplay::HEIGHT);
        let width: std::num::NonZeroU32 = width.try_into().map_err(|_| {
            format!("Attempting to create window surface with an invalid width: {}", width)
        })?;
        let height: std::num::NonZeroU32 = height.try_into().map_err(|_| {
            format!("Attempting to create window surface with an invalid height: {}", height)
        })?;

        let display_handle = gbm_display.display_handle().unwrap();
        let window_handle = gbm_display.window_handle().unwrap();

        let gl_display = unsafe {
            glutin::display::Display::new(
                display_handle.as_raw(),
                glutin::display::DisplayApiPreference::Egl,
            )
            .map_err(|e| format!("Error creating EGL display: {e}"))?
        };

        let config_template = gbm_display.config_template_builder().build();

        let config = unsafe {
            gl_display
                .find_configs(config_template)
                .map_err(|e| format!("Error locating EGL configs: {e}"))?
                .filter(|config| gbm_display.filter_gl_config(config))
                .reduce(|accum, config| {
                    let transparency_check = config.supports_transparency().unwrap_or(false)
                        & !accum.supports_transparency().unwrap_or(false);

                    if transparency_check || config.num_samples() < accum.num_samples() {
                        config
                    } else {
                        accum
                    }
                })
                .ok_or("Unable to find suitable GL config")?
        };

        let gles_context_attributes = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::Gles(Some(glutin::context::Version {
                major: 2,
                minor: 0,
            })))
            .build(Some(window_handle.as_raw()));

        let fallback_context_attributes =
            ContextAttributesBuilder::new().build(Some(window_handle.as_raw()));

        let not_current_gl_context = unsafe {
            gl_display
                .create_context(&config, &gles_context_attributes)
                .or_else(|_| gl_display.create_context(&config, &fallback_context_attributes))
                .map_err(|e| format!("Error creating EGL context: {e}"))?
        };

        let attrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            window_handle.as_raw(),
            width,
            height,
        );

        let surface = unsafe {
            config
                .display()
                .create_window_surface(&config, &attrs)
                .map_err(|e| format!("Error creating EGL window surface: {e}"))?
        };

        let context = not_current_gl_context.make_current(&surface)
        .map_err(|glutin_error: glutin::error::Error| -> PlatformError {
            format!("FemtoVG Renderer: Failed to make newly created OpenGL context current: {glutin_error}")
            .into()
    })?;

        Ok(Self {
            glutin_context: context,
            glutin_surface: surface,
            gbm_display: gbm_display.clone(),
        })
    }
}

unsafe impl i_slint_renderer_femtovg::opengl::OpenGLInterface for GlContextWrapper {
    fn ensure_current(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if !self.glutin_context.is_current() {
            self.glutin_context.make_current(&self.glutin_surface).map_err(
                |glutin_error| -> PlatformError {
                    format!("FemtoVG: Error making context current: {glutin_error}").into()
                },
            )?;
        }
        Ok(())
    }

    fn swap_buffers(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // The display pipe must not show a frame the GPU is still drawing.
        // A fence marks the end of this frame; the flip thread waits on it,
        // so this thread goes on building the next frame (no glFinish stall)
        let d = self.glutin_context.display();
        if self.gbm_display.egl_sync.get().is_none() {
            use glutin::display::AsRawDisplay;
            let create = d.get_proc_address(c"eglCreateSyncKHR");
            let wait = d.get_proc_address(c"eglClientWaitSyncKHR");
            let destroy = d.get_proc_address(c"eglDestroySyncKHR");
            if let glutin::display::RawDisplay::Egl(dpy) = d.raw_display() {
                if !create.is_null() && !wait.is_null() && !destroy.is_null() {
                    self.gbm_display.egl_sync.set(Some(crate::display::mdpdisplay::EglSyncFns {
                        display: dpy as usize,
                        client_wait: wait as usize,
                        destroy: destroy as usize,
                    }));
                }
            }
        }
        let create = d.get_proc_address(c"eglCreateSyncKHR");
        let flush = d.get_proc_address(c"glFlush");
        let mut fenced = false;
        if let (Some(e), false) = (self.gbm_display.egl_sync.get(), create.is_null()) {
            type Create = unsafe extern "C" fn(*const std::ffi::c_void, u32, *const i32) -> *const std::ffi::c_void;
            let create: Create = unsafe { std::mem::transmute(create) };
            // EGL_SYNC_FENCE_KHR
            let sync = unsafe { create(e.display as _, 0x30F9, std::ptr::null()) };
            if !sync.is_null() {
                self.gbm_display.pending_sync.set(sync as usize);
                fenced = true;
                if !flush.is_null() {
                    let flush: extern "C" fn() = unsafe { std::mem::transmute(flush) };
                    flush();
                }
            }
        }
        if !fenced {
            let finish = d.get_proc_address(c"glFinish");
            if !finish.is_null() {
                let finish: extern "C" fn() = unsafe { std::mem::transmute(finish) };
                finish();
            }
        }
        self.glutin_surface.swap_buffers(&self.glutin_context).map_err(
            |glutin_error| -> PlatformError {
                format!("FemtoVG: Error swapping buffers: {glutin_error}").into()
            },
        )?;
        Ok(())
    }

    fn resize(
        &self,
        _width: NonZeroU32,
        _height: NonZeroU32,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Ignore resize requests
        Ok(())
    }

    fn get_proc_address(&self, name: &std::ffi::CStr) -> *const std::ffi::c_void {
        self.glutin_context.display().get_proc_address(name)
    }
}

impl FemtoVGMdpRendererAdapter {
    /// GPU rendering straight to the MDP pipe; on any problem, the software
    /// renderer on simpledrm as before
    #[allow(clippy::new_ret_no_self)]
    pub fn new(
        device_opener: &crate::DeviceOpener,
        requested_graphics_api: Option<&i_slint_core::graphics::RequestedGraphicsAPI>,
    ) -> Result<Box<dyn crate::fullscreenwindowadapter::FullscreenRenderer>, PlatformError> {
        // The session asks for software after a GPU session crashed
        if std::env::var_os("CHEIP_FORCE_SW").is_some() {
            if let Err(e) = crate::display::mdpdisplay::restore_simpledrm() {
                eprintln!("MDP restore: {e}");
            }
            // Tell the shell it is on the CPU after all: lite mode (instant
            // transitions, small redraws) instead of GPU-sized animations
            unsafe { std::env::set_var("CHEIP_RENDERER", "software") };
            return crate::renderer::sw::SoftwareRendererAdapter::new(device_opener, requested_graphics_api);
        }
        match Self::try_new() {
            Ok(r) => {
                unsafe { std::env::set_var("CHEIP_RENDERER", "gpu") };
                Ok(r)
            }
            Err(e) => {
                eprintln!("GPU to screen not available ({e}), using the software renderer");
                unsafe { std::env::set_var("CHEIP_RENDERER", "software") };
                let _ = crate::display::mdpdisplay::restore_simpledrm();
                crate::renderer::sw::SoftwareRendererAdapter::new(device_opener, requested_graphics_api)
            }
        }
    }

    fn try_new() -> Result<Box<dyn crate::fullscreenwindowadapter::FullscreenRenderer>, PlatformError> {
        let egl_display = Rc::new(GbmDisplay::new()?);
        let size = i_slint_core::api::PhysicalSize::new(
            crate::display::mdpdisplay::WIDTH,
            crate::display::mdpdisplay::HEIGHT,
        );
        let renderer = Box::new(Self {
            renderer: i_slint_renderer_femtovg::FemtoVGRenderer::new(GlContextWrapper::new(
                &egl_display,
            )?)?,
            gbm_display: egl_display,
            size,
        });
        eprintln!("Using FemtoVG OpenGL renderer straight to the MDP pipe");
        Ok(renderer)
    }
}

impl crate::fullscreenwindowadapter::FullscreenRenderer for FemtoVGMdpRendererAdapter {
    fn as_core_renderer(&self) -> &dyn i_slint_core::renderer::Renderer {
        &self.renderer
    }

    fn render_and_present(
        &self,
        rotation: RenderingRotation,
    ) -> Result<DrawOutcome, PlatformError> {
        let t0 = std::time::Instant::now();
        let outcome = self.renderer.render_transformed(
            rotation.degrees(),
            rotation.translation_after_rotation(self.size),
            self.size,
        )?;
        let t1 = std::time::Instant::now();
        if matches!(outcome, DrawOutcome::Success) {
            self.gbm_display.present()?;
        }
        // Frame cost on the UI thread, every 120 frames: render (CPU side of
        // femtovg + GL submit) and present (fence + queue to the flip thread)
        thread_local! { static ACC: std::cell::Cell<(u32, f64, f64, f64)> = const { std::cell::Cell::new((0, 0.0, 0.0, 0.0)) }; }
        let r = (t1 - t0).as_secs_f64() * 1000.0;
        let p = t1.elapsed().as_secs_f64() * 1000.0;
        ACC.with(|a| {
            let (n, sr, sp, mx) = a.get();
            let (n, sr, sp, mx) = (n + 1, sr + r, sp + p, mx.max(r + p));
            if n >= 120 {
                let line = format!("frames: render {:.1} ms, present {:.1} ms, worst {:.1} ms\n", sr / n as f64, sp / n as f64, mx);
                let _ = std::fs::write("/run/cheip-frames.txt", &line);
                a.set((0, 0.0, 0.0, 0.0));
            } else {
                a.set((n, sr, sp, mx));
            }
        });
        Ok(outcome)
    }
    fn size(&self) -> i_slint_core::api::PhysicalSize {
        self.size
    }
}
