use std::cell::RefCell;
use magnus::{function, method, prelude::*, typed_data::Obj, Error, Ruby};
use fullbleed::{FullBleedBuilder, Size, PdfVersion, PdfProfile, ColorSpace, JitMode, OutputIntent};

use crate::size::RbSize;
use crate::margins::{RbMargins, parse_margins_from_kwargs};
use crate::engine::RbEngine;
use crate::watermark::RbWatermarkSpec;
use crate::asset::RbAssetBundle;

fn sym_to_string(sym: magnus::Symbol) -> Result<String, Error> {
    let name = sym.name().map_err(|e| e)?;
    Ok(name.to_string())
}

#[magnus::wrap(class = "Fullbleed::Builder", free_immediately, size)]
pub struct RbBuilder {
    pub inner: RefCell<Option<FullBleedBuilder>>,
}

impl RbBuilder {
    pub fn new() -> Self {
        Self {
            inner: RefCell::new(Some(FullBleedBuilder::new())),
        }
    }

    fn take_builder(&self) -> Result<FullBleedBuilder, Error> {
        self.inner.borrow_mut().take().ok_or_else(|| {
            Error::new(magnus::exception::runtime_error(), "Builder already consumed")
        })
    }

    fn put_builder(&self, b: FullBleedBuilder) {
        *self.inner.borrow_mut() = Some(b);
    }

    fn page_size(rb_self: Obj<RbBuilder>, value: magnus::Value) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        let new_b = if let Ok(sym) = magnus::Symbol::try_convert(value) {
            let name = sym_to_string(sym)?;
            match name.as_str() {
                "a4" => b.page_size(Size::a4()),
                "letter" => b.page_size(Size::letter()),
                _ => {
                    return Err(Error::new(
                        magnus::exception::arg_error(),
                        format!("Unknown page size: {}", name),
                    ))
                }
            }
        } else {
            let size: &RbSize = magnus::TryConvert::try_convert(value)?;
            b.page_size(size.inner.clone())
        };
        rb_self.put_builder(new_b);
        Ok(rb_self)
    }

    fn margins(rb_self: Obj<RbBuilder>, args: &[magnus::Value]) -> Result<Obj<RbBuilder>, Error> {
        let margins_inner = if args.len() == 1 {
            if let Ok(rb_margins) = <&RbMargins>::try_convert(args[0]) {
                rb_margins.inner.clone()
            } else {
                parse_margins_from_kwargs(args)?
            }
        } else {
            parse_margins_from_kwargs(args)?
        };
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.margins(margins_inner));
        Ok(rb_self)
    }

    fn margin_all(rb_self: Obj<RbBuilder>, value: f64) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.margin_all(value as f32));
        Ok(rb_self)
    }

    fn register_font_dir(rb_self: Obj<RbBuilder>, path: String) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.register_font_dir(path));
        Ok(rb_self)
    }

    fn register_font_file(rb_self: Obj<RbBuilder>, path: String) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.register_font_file(path));
        Ok(rb_self)
    }

    fn pdf_version(rb_self: Obj<RbBuilder>, sym: magnus::Symbol) -> Result<Obj<RbBuilder>, Error> {
        let name = sym_to_string(sym)?;
        let version = match name.as_str() {
            "pdf17" => PdfVersion::Pdf17,
            "pdf20" => PdfVersion::Pdf20,
            _ => {
                return Err(Error::new(
                    magnus::exception::arg_error(),
                    format!("Unknown PDF version: {}. Use :pdf17 or :pdf20", name),
                ))
            }
        };
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.pdf_version(version));
        Ok(rb_self)
    }

    fn pdf_profile(rb_self: Obj<RbBuilder>, sym: magnus::Symbol) -> Result<Obj<RbBuilder>, Error> {
        let name = sym_to_string(sym)?;
        let profile = match name.as_str() {
            "none" => PdfProfile::None,
            "pdf_a2b" => PdfProfile::PdfA2b,
            "pdf_x4" => PdfProfile::PdfX4,
            "tagged" => PdfProfile::Tagged,
            _ => {
                return Err(Error::new(
                    magnus::exception::arg_error(),
                    format!(
                        "Unknown PDF profile: {}. Use :none, :pdf_a2b, :pdf_x4, or :tagged",
                        name
                    ),
                ))
            }
        };
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.pdf_profile(profile));
        Ok(rb_self)
    }

    fn color_space(rb_self: Obj<RbBuilder>, sym: magnus::Symbol) -> Result<Obj<RbBuilder>, Error> {
        let name = sym_to_string(sym)?;
        let cs = match name.as_str() {
            "rgb" => ColorSpace::Rgb,
            "cmyk" => ColorSpace::Cmyk,
            _ => {
                return Err(Error::new(
                    magnus::exception::arg_error(),
                    format!("Unknown color space: {}. Use :rgb or :cmyk", name),
                ))
            }
        };
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.color_space(cs));
        Ok(rb_self)
    }

    fn document_title(rb_self: Obj<RbBuilder>, title: String) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.document_title(title));
        Ok(rb_self)
    }

    fn document_lang(rb_self: Obj<RbBuilder>, lang: String) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.document_lang(lang));
        Ok(rb_self)
    }

    fn unicode_support(rb_self: Obj<RbBuilder>, enabled: bool) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.unicode_support(enabled));
        Ok(rb_self)
    }

    fn reuse_xobjects(rb_self: Obj<RbBuilder>, enabled: bool) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.reuse_xobjects(enabled));
        Ok(rb_self)
    }

    fn svg_form_xobjects(rb_self: Obj<RbBuilder>, enabled: bool) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.svg_form_xobjects(enabled));
        Ok(rb_self)
    }

    fn svg_raster_fallback(rb_self: Obj<RbBuilder>, enabled: bool) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.svg_raster_fallback(enabled));
        Ok(rb_self)
    }

    fn shape_text(rb_self: Obj<RbBuilder>, enabled: bool) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.shape_text(enabled));
        Ok(rb_self)
    }

    fn jit_mode(rb_self: Obj<RbBuilder>, sym: magnus::Symbol) -> Result<Obj<RbBuilder>, Error> {
        let name = sym_to_string(sym)?;
        let mode = match name.as_str() {
            "off" => JitMode::Off,
            "plan" => JitMode::PlanOnly,
            "replay" => JitMode::PlanAndReplay,
            _ => {
                return Err(Error::new(
                    magnus::exception::arg_error(),
                    format!("Unknown JIT mode: {}. Use :off, :plan, or :replay", name),
                ))
            }
        };
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.jit_mode(mode));
        Ok(rb_self)
    }

    fn debug_log(rb_self: Obj<RbBuilder>, path: String) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.debug_log(path));
        Ok(rb_self)
    }

    fn perf_log(rb_self: Obj<RbBuilder>, path: String) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.perf_log(path));
        Ok(rb_self)
    }

    fn page_margin(rb_self: Obj<RbBuilder>, page_number: usize, margins: &RbMargins) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.page_margin(page_number, margins.inner.clone()));
        Ok(rb_self)
    }

    fn output_intent(rb_self: Obj<RbBuilder>, args: &[magnus::Value]) -> Result<Obj<RbBuilder>, Error> {
        use magnus::scan_args::{get_kwargs, scan_args};

        let parsed = scan_args::<(), (), (), (), _, ()>(args)?;
        let kwargs = get_kwargs::<_, (String, String, usize), (Option<String>,), ()>(
            parsed.keywords,
            &["icc_profile", "identifier", "num_components"],
            &["info"],
        )?;
        let (icc_profile_str, identifier, num_components) = kwargs.required;
        let (info,) = kwargs.optional;

        let icc_profile = icc_profile_str.into_bytes();
        let intent = OutputIntent::new(icc_profile, num_components as u8, identifier, info);

        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.output_intent(intent));
        Ok(rb_self)
    }

    fn watermark(rb_self: Obj<RbBuilder>, spec: &RbWatermarkSpec) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.watermark(spec.inner.clone()));
        Ok(rb_self)
    }

    fn watermark_text(rb_self: Obj<RbBuilder>, text: String) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.watermark_text(text));
        Ok(rb_self)
    }

    fn watermark_html(rb_self: Obj<RbBuilder>, html: String) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.watermark_html(html));
        Ok(rb_self)
    }

    fn watermark_image(rb_self: Obj<RbBuilder>, path: String) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.watermark_image(path));
        Ok(rb_self)
    }

    fn register_bundle(rb_self: Obj<RbBuilder>, bundle: &RbAssetBundle) -> Result<Obj<RbBuilder>, Error> {
        let b = rb_self.take_builder()?;
        rb_self.put_builder(b.register_bundle(bundle.inner.borrow().clone()));
        Ok(rb_self)
    }

    fn build(&self) -> Result<RbEngine, Error> {
        let b = self.take_builder()?;
        let engine = b.build().map_err(|e| {
            Error::new(
                magnus::exception::runtime_error(),
                format!("Failed to build engine: {}", e),
            )
        })?;
        Ok(RbEngine { inner: engine })
    }
}

pub fn define_builder(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let builder_class = module.define_class("Builder", ruby.class_object())?;
    builder_class.define_singleton_method("new", function!(RbBuilder::new, 0))?;
    builder_class.define_method("page_size", method!(RbBuilder::page_size, 1))?;
    builder_class.define_method("margins", method!(RbBuilder::margins, -1))?;
    builder_class.define_method("margin_all", method!(RbBuilder::margin_all, 1))?;
    builder_class.define_method("register_font_dir", method!(RbBuilder::register_font_dir, 1))?;
    builder_class.define_method("register_font_file", method!(RbBuilder::register_font_file, 1))?;
    builder_class.define_method("pdf_version", method!(RbBuilder::pdf_version, 1))?;
    builder_class.define_method("pdf_profile", method!(RbBuilder::pdf_profile, 1))?;
    builder_class.define_method("color_space", method!(RbBuilder::color_space, 1))?;
    builder_class.define_method("document_title", method!(RbBuilder::document_title, 1))?;
    builder_class.define_method("document_lang", method!(RbBuilder::document_lang, 1))?;
    builder_class.define_method("unicode_support", method!(RbBuilder::unicode_support, 1))?;
    builder_class.define_method("reuse_xobjects", method!(RbBuilder::reuse_xobjects, 1))?;
    builder_class.define_method("svg_form_xobjects", method!(RbBuilder::svg_form_xobjects, 1))?;
    builder_class.define_method("svg_raster_fallback", method!(RbBuilder::svg_raster_fallback, 1))?;
    builder_class.define_method("shape_text", method!(RbBuilder::shape_text, 1))?;
    builder_class.define_method("jit_mode", method!(RbBuilder::jit_mode, 1))?;
    builder_class.define_method("debug_log", method!(RbBuilder::debug_log, 1))?;
    builder_class.define_method("perf_log", method!(RbBuilder::perf_log, 1))?;
    builder_class.define_method("page_margin", method!(RbBuilder::page_margin, 2))?;
    builder_class.define_method("output_intent", method!(RbBuilder::output_intent, -1))?;
    builder_class.define_method("watermark", method!(RbBuilder::watermark, 1))?;
    builder_class.define_method("watermark_text", method!(RbBuilder::watermark_text, 1))?;
    builder_class.define_method("watermark_html", method!(RbBuilder::watermark_html, 1))?;
    builder_class.define_method("watermark_image", method!(RbBuilder::watermark_image, 1))?;
    builder_class.define_method("register_bundle", method!(RbBuilder::register_bundle, 1))?;
    builder_class.define_method("build", method!(RbBuilder::build, 0))?;
    Ok(())
}
