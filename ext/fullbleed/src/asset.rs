use std::cell::RefCell;
use std::path::Path;

use fullbleed::{Asset, AssetBundle, AssetKind};
use magnus::{function, method, prelude::*, Error, Ruby, Value};

// ---------------------------------------------------------------------------
// RbAssetKind — module with string constants
// ---------------------------------------------------------------------------

fn define_asset_kind(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let kind_module = module.define_module("AssetKind")?;
    kind_module.const_set("CSS", ruby.str_new("css"))?;
    kind_module.const_set("FONT", ruby.str_new("font"))?;
    kind_module.const_set("IMAGE", ruby.str_new("image"))?;
    kind_module.const_set("PDF", ruby.str_new("pdf"))?;
    kind_module.const_set("SVG", ruby.str_new("svg"))?;
    kind_module.const_set("OTHER", ruby.str_new("other"))?;
    Ok(())
}

fn parse_asset_kind(raw: &str) -> Result<AssetKind, Error> {
    AssetKind::from_str(raw).ok_or_else(|| {
        Error::new(
            magnus::exception::arg_error(),
            format!(
                "unknown asset kind: {:?} (expected css|font|image|pdf|svg|other)",
                raw
            ),
        )
    })
}

fn infer_asset_name(source: &str, name: Option<String>) -> String {
    if let Some(n) = name {
        return n;
    }
    Path::new(source)
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or(source)
        .to_string()
}

// ---------------------------------------------------------------------------
// RbAsset — wraps fullbleed::Asset
// ---------------------------------------------------------------------------

#[magnus::wrap(class = "Fullbleed::Asset", free_immediately, size)]
pub struct RbAsset {
    inner: Asset,
}

impl RbAsset {
    fn info(&self) -> Result<Value, Error> {
        let ruby = Ruby::get().unwrap();
        let hash = ruby.hash_new();
        hash.aset(ruby.sym_new("name"), ruby.str_new(&self.inner.name))?;
        hash.aset(ruby.sym_new("kind"), ruby.str_new(self.inner.kind.as_str()))?;
        hash.aset(ruby.sym_new("bytes"), self.inner.bytes_len())?;
        hash.aset(ruby.sym_new("trusted"), self.inner.trusted)?;
        if let Some(ref source) = self.inner.source {
            hash.aset(ruby.sym_new("source"), ruby.str_new(source))?;
        }
        Ok(hash.as_value())
    }
}

// ---------------------------------------------------------------------------
// RbAssetBundle — wraps fullbleed::AssetBundle via RefCell
// ---------------------------------------------------------------------------

#[magnus::wrap(class = "Fullbleed::AssetBundle", free_immediately, size)]
pub struct RbAssetBundle {
    pub inner: RefCell<AssetBundle>,
}

impl RbAssetBundle {
    fn new() -> Self {
        Self {
            inner: RefCell::new(AssetBundle::default()),
        }
    }

    fn add_file(&self, args: &[Value]) -> Result<RbAsset, Error> {
        use magnus::scan_args::{get_kwargs, scan_args};

        let parsed = scan_args::<(String, String), (), (), (), _, ()>(args)?;
        let (path, kind_str) = parsed.required;

        let kwargs = get_kwargs::<_, (), (Option<Option<String>>, Option<bool>), ()>(
            parsed.keywords,
            &[],
            &["name", "trusted"],
        )?;
        let (name_opt, trusted_opt) = kwargs.optional;
        let name = name_opt.flatten();
        let trusted = trusted_opt.unwrap_or(false);

        let asset_kind = parse_asset_kind(&kind_str)?;
        let asset_name = infer_asset_name(&path, name);

        let data = std::fs::read(&path).map_err(|e| {
            Error::new(
                magnus::exception::runtime_error(),
                format!("failed to read {}: {}", path, e),
            )
        })?;

        let asset = Asset::new(asset_name, asset_kind, data, Some(path), trusted);
        let wrapper = RbAsset {
            inner: asset.clone(),
        };
        self.inner.borrow_mut().add(asset);
        Ok(wrapper)
    }

    fn css(&self) -> String {
        self.inner.borrow().css_text()
    }
}

// ---------------------------------------------------------------------------
// Wire into Fullbleed module
// ---------------------------------------------------------------------------

pub fn define_asset(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    // AssetKind module
    define_asset_kind(ruby, module)?;

    // Asset class
    let asset_class = module.define_class("Asset", ruby.class_object())?;
    asset_class.define_method("info", method!(RbAsset::info, 0))?;

    // AssetBundle class
    let bundle_class = module.define_class("AssetBundle", ruby.class_object())?;
    bundle_class.define_singleton_method("new", function!(RbAssetBundle::new, 0))?;
    bundle_class.define_method("add_file", method!(RbAssetBundle::add_file, -1))?;
    bundle_class.define_method("css", method!(RbAssetBundle::css, 0))?;

    Ok(())
}
