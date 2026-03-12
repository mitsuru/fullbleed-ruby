use std::cell::RefCell;
use magnus::{function, method, prelude::*, typed_data::Obj, Error, Ruby};
use magnus::scan_args::{get_kwargs, scan_args};
use fullbleed::{FullBleed, FullBleedBuilder, Margins, Size, Pt, PdfVersion, PdfProfile, ColorSpace};

#[magnus::wrap(class = "Fullbleed::Size", free_immediately, size)]
struct RbSize {
    inner: Size,
}

impl RbSize {
    fn new(width: f64, height: f64) -> Self {
        Self {
            inner: Size {
                width: Pt::from_f32(width as f32),
                height: Pt::from_f32(height as f32),
            },
        }
    }

    fn a4() -> Self {
        Self { inner: Size::a4() }
    }

    fn letter() -> Self {
        Self { inner: Size::letter() }
    }

    fn from_mm(width: f64, height: f64) -> Self {
        Self {
            inner: Size::from_mm(width as f32, height as f32),
        }
    }

    fn width(&self) -> f64 {
        self.inner.width.to_f32() as f64
    }

    fn height(&self) -> f64 {
        self.inner.height.to_f32() as f64
    }
}

#[magnus::wrap(class = "Fullbleed::Margins", free_immediately, size)]
struct RbMargins {
    inner: Margins,
}

impl RbMargins {
    fn new(args: &[magnus::Value]) -> Result<Self, Error> {
        let args = scan_args::<(), (), (), (), _, ()>(args)?;
        let kwargs = get_kwargs::<_, (), (Option<f64>, Option<f64>, Option<f64>, Option<f64>), ()>(
            args.keywords,
            &[],
            &["top", "right", "bottom", "left"],
        )?;
        let (top, right, bottom, left) = kwargs.optional;
        Ok(Self {
            inner: Margins {
                top: Pt::from_f32(top.unwrap_or(0.0) as f32),
                right: Pt::from_f32(right.unwrap_or(0.0) as f32),
                bottom: Pt::from_f32(bottom.unwrap_or(0.0) as f32),
                left: Pt::from_f32(left.unwrap_or(0.0) as f32),
            },
        })
    }

    fn all(value: f64) -> Self {
        Self {
            inner: Margins::all(value as f32),
        }
    }

    fn top(&self) -> f64 {
        self.inner.top.to_f32() as f64
    }

    fn right(&self) -> f64 {
        self.inner.right.to_f32() as f64
    }

    fn bottom(&self) -> f64 {
        self.inner.bottom.to_f32() as f64
    }

    fn left(&self) -> f64 {
        self.inner.left.to_f32() as f64
    }
}

fn parse_margins_from_kwargs(args: &[magnus::Value]) -> Result<Margins, Error> {
    let parsed = scan_args::<(), (), (), (), _, ()>(args)?;
    let kwargs = get_kwargs::<_, (), (Option<f64>, Option<f64>, Option<f64>, Option<f64>), ()>(
        parsed.keywords,
        &[],
        &["top", "right", "bottom", "left"],
    )?;
    let (top, right, bottom, left) = kwargs.optional;
    Ok(Margins {
        top: Pt::from_f32(top.unwrap_or(0.0) as f32),
        right: Pt::from_f32(right.unwrap_or(0.0) as f32),
        bottom: Pt::from_f32(bottom.unwrap_or(0.0) as f32),
        left: Pt::from_f32(left.unwrap_or(0.0) as f32),
    })
}

fn sym_to_string(sym: magnus::Symbol) -> Result<String, Error> {
    let name = sym.name().map_err(|e| e)?;
    Ok(name.to_string())
}

#[magnus::wrap(class = "Fullbleed::Builder", free_immediately, size)]
struct RbBuilder {
    inner: RefCell<Option<FullBleedBuilder>>,
}

impl RbBuilder {
    fn new() -> Self {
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

#[magnus::wrap(class = "Fullbleed::Engine", free_immediately, size)]
struct RbEngine {
    inner: FullBleed,
}

impl RbEngine {
    fn builder() -> RbBuilder {
        RbBuilder::new()
    }

    fn render_to_buffer(&self, html: String, css: String) -> Result<magnus::RString, Error> {
        let ruby = Ruby::get().unwrap();
        let module: magnus::RModule = ruby.class_object().const_get("Fullbleed")?;
        let error_class: magnus::ExceptionClass = module.const_get("Error")?;
        let bytes = self.inner.render_to_buffer(&html, &css).map_err(|e| {
            Error::new(error_class, format!("Render error: {}", e))
        })?;
        Ok(magnus::RString::from_slice(&bytes))
    }

    fn render_to_file(&self, html: String, css: String, path: String) -> Result<(), Error> {
        let ruby = Ruby::get().unwrap();
        let module: magnus::RModule = ruby.class_object().const_get("Fullbleed")?;
        let error_class: magnus::ExceptionClass = module.const_get("Error")?;
        self.inner
            .render_to_file(&html, &css, &path)
            .map_err(|e| {
                Error::new(error_class, format!("Render error: {}", e))
            })?;
        Ok(())
    }
}

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    let module = ruby.define_module("Fullbleed")?;

    // Size
    let size_class = module.define_class("Size", ruby.class_object())?;
    size_class.define_singleton_method("new", function!(RbSize::new, 2))?;
    size_class.define_singleton_method("a4", function!(RbSize::a4, 0))?;
    size_class.define_singleton_method("letter", function!(RbSize::letter, 0))?;
    size_class.define_singleton_method("from_mm", function!(RbSize::from_mm, 2))?;
    size_class.define_method("width", method!(RbSize::width, 0))?;
    size_class.define_method("height", method!(RbSize::height, 0))?;

    // Margins
    let margins_class = module.define_class("Margins", ruby.class_object())?;
    margins_class.define_singleton_method("new", function!(RbMargins::new, -1))?;
    margins_class.define_singleton_method("all", function!(RbMargins::all, 1))?;
    margins_class.define_method("top", method!(RbMargins::top, 0))?;
    margins_class.define_method("right", method!(RbMargins::right, 0))?;
    margins_class.define_method("bottom", method!(RbMargins::bottom, 0))?;
    margins_class.define_method("left", method!(RbMargins::left, 0))?;

    // Builder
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
    builder_class.define_method("build", method!(RbBuilder::build, 0))?;

    // Engine
    let engine_class = module.define_class("Engine", ruby.class_object())?;
    engine_class.define_singleton_method("builder", function!(RbEngine::builder, 0))?;
    engine_class.define_method("render_to_buffer", method!(RbEngine::render_to_buffer, 2))?;
    engine_class.define_method("render_to_file", method!(RbEngine::render_to_file, 3))?;

    Ok(())
}
