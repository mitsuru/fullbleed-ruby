use magnus::{prelude::*, Error, Ruby};

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    let module = ruby.define_module("Fullbleed")?;
    module.define_singleton_method("engine_version", magnus::function!(engine_version, 0))?;
    Ok(())
}

fn engine_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
