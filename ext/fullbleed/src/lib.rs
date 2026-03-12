mod size;
mod margins;
mod watermark;
mod asset;
mod builder;
mod engine;
mod convert;
mod util;

use magnus::{Error, Ruby};

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    let module = ruby.define_module("Fullbleed")?;

    asset::define_asset(ruby, &module)?;
    size::define_size(ruby, &module)?;
    margins::define_margins(ruby, &module)?;
    watermark::define_watermark(ruby, &module)?;
    builder::define_builder(ruby, &module)?;
    engine::define_engine(ruby, &module)?;
    util::define_util(ruby, &module)?;

    Ok(())
}
