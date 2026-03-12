use magnus::{function, method, prelude::*, Error, Ruby};
use magnus::scan_args::{get_kwargs, scan_args};
use fullbleed::{WatermarkSpec, WatermarkLayer};

fn parse_layer(name: &str) -> Result<WatermarkLayer, Error> {
    match name {
        "overlay" => Ok(WatermarkLayer::Overlay),
        "background" => Ok(WatermarkLayer::Background),
        _ => Err(Error::new(
            magnus::exception::arg_error(),
            format!("Unknown layer: {}. Use :overlay or :background", name),
        )),
    }
}

#[magnus::wrap(class = "Fullbleed::WatermarkSpec", free_immediately, size)]
pub struct RbWatermarkSpec {
    pub inner: WatermarkSpec,
}

impl RbWatermarkSpec {
    fn text(args: &[magnus::Value]) -> Result<Self, Error> {
        let parsed = scan_args::<(String,), (), (), (), _, ()>(args)?;
        let (content,) = parsed.required;
        let kwargs =
            get_kwargs::<_, (), (Option<f64>, Option<f64>, Option<magnus::Symbol>), ()>(
                parsed.keywords,
                &[],
                &["opacity", "rotation", "layer"],
            )?;
        let (opacity, rotation, layer_sym) = kwargs.optional;

        let mut spec = WatermarkSpec::text(content);
        if let Some(o) = opacity {
            spec.opacity = o as f32;
        }
        if let Some(r) = rotation {
            spec.rotation_deg = r as f32;
        }
        if let Some(sym) = layer_sym {
            let name = sym.name().map_err(|e| e)?;
            spec.layer = parse_layer(&name.to_string())?;
        }
        Ok(Self { inner: spec })
    }

    fn html(args: &[magnus::Value]) -> Result<Self, Error> {
        let parsed = scan_args::<(String,), (), (), (), _, ()>(args)?;
        let (content,) = parsed.required;
        let kwargs =
            get_kwargs::<_, (), (Option<f64>, Option<f64>, Option<magnus::Symbol>), ()>(
                parsed.keywords,
                &[],
                &["opacity", "rotation", "layer"],
            )?;
        let (opacity, rotation, layer_sym) = kwargs.optional;

        let mut spec = WatermarkSpec::html(content);
        if let Some(o) = opacity {
            spec.opacity = o as f32;
        }
        if let Some(r) = rotation {
            spec.rotation_deg = r as f32;
        }
        if let Some(sym) = layer_sym {
            let name = sym.name().map_err(|e| e)?;
            spec.layer = parse_layer(&name.to_string())?;
        }
        Ok(Self { inner: spec })
    }

    fn image(args: &[magnus::Value]) -> Result<Self, Error> {
        let parsed = scan_args::<(String,), (), (), (), _, ()>(args)?;
        let (content,) = parsed.required;
        let kwargs =
            get_kwargs::<_, (), (Option<f64>, Option<f64>, Option<magnus::Symbol>), ()>(
                parsed.keywords,
                &[],
                &["opacity", "rotation", "layer"],
            )?;
        let (opacity, rotation, layer_sym) = kwargs.optional;

        let mut spec = WatermarkSpec::image(content);
        if let Some(o) = opacity {
            spec.opacity = o as f32;
        }
        if let Some(r) = rotation {
            spec.rotation_deg = r as f32;
        }
        if let Some(sym) = layer_sym {
            let name = sym.name().map_err(|e| e)?;
            spec.layer = parse_layer(&name.to_string())?;
        }
        Ok(Self { inner: spec })
    }

    fn opacity(&self) -> f64 {
        self.inner.opacity as f64
    }

    fn rotation(&self) -> f64 {
        self.inner.rotation_deg as f64
    }

    fn layer(&self) -> String {
        match self.inner.layer {
            WatermarkLayer::Overlay => "overlay".to_string(),
            WatermarkLayer::Background => "background".to_string(),
        }
    }
}

pub fn define_watermark(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let watermark_class = module.define_class("WatermarkSpec", ruby.class_object())?;
    watermark_class.define_singleton_method("text", function!(RbWatermarkSpec::text, -1))?;
    watermark_class.define_singleton_method("html", function!(RbWatermarkSpec::html, -1))?;
    watermark_class.define_singleton_method("image", function!(RbWatermarkSpec::image, -1))?;
    watermark_class.define_method("opacity", method!(RbWatermarkSpec::opacity, 0))?;
    watermark_class.define_method("rotation", method!(RbWatermarkSpec::rotation, 0))?;
    watermark_class.define_method("layer", method!(RbWatermarkSpec::layer, 0))?;
    Ok(())
}
