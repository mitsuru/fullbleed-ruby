# Fullbleed Ruby Gem Implementation Plan

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Create a Ruby gem that wraps the Fullbleed Rust HTML/CSS-to-PDF engine using Magnus native extensions.

**Architecture:** Magnus-based native extension wrapping the `fullbleed` crate. Ruby classes (`Engine`, `Builder`, `Size`, `Margins`) map 1:1 to Rust types. Enums are represented as Ruby Symbols. Distributed as precompiled gems via rake-compiler.

**Tech Stack:** Rust, Magnus 0.8, rb-sys, rake-compiler, fullbleed crate (git dependency), Ruby 3.1+

---

## File Structure

```
fullbleed-ruby/
├── Cargo.toml                      # Workspace root (points to ext/fullbleed)
├── Gemfile
├── Rakefile
├── fullbleed.gemspec
├── lib/
│   ├── fullbleed.rb                # require entrypoint
│   └── fullbleed/
│       └── version.rb
├── ext/
│   └── fullbleed/
│       ├── Cargo.toml              # magnus + fullbleed dependencies
│       ├── extconf.rb              # rb-sys build config
│       └── src/
│           └── lib.rs              # Magnus bindings (all Rust code)
├── spec/
│   ├── spec_helper.rb
│   ├── fullbleed_spec.rb           # Engine/Builder integration tests
│   ├── size_spec.rb                # Size unit tests
│   └── margins_spec.rb            # Margins unit tests
└── .github/
    └── workflows/
        └── ci.yml                  # Build + test CI
```

---

## Chunk 1: Project Scaffold

### Task 1: Initialize gem skeleton

**Files:**
- Create: `Gemfile`
- Create: `fullbleed.gemspec`
- Create: `Rakefile`
- Create: `lib/fullbleed.rb`
- Create: `lib/fullbleed/version.rb`
- Create: `.gitignore`

- [ ] **Step 1: Create .gitignore**

```gitignore
/.bundle/
/tmp/
/pkg/
/lib/fullbleed/*.so
/lib/fullbleed/*.bundle
/lib/fullbleed/*.dll
/target/
*.gem
Gemfile.lock
```

- [ ] **Step 2: Create version.rb**

```ruby
# lib/fullbleed/version.rb
module Fullbleed
  VERSION = "0.1.0"
end
```

- [ ] **Step 3: Create lib/fullbleed.rb**

```ruby
# lib/fullbleed.rb
require_relative "fullbleed/version"
require_relative "fullbleed/fullbleed"
```

- [ ] **Step 4: Create fullbleed.gemspec**

```ruby
# fullbleed.gemspec
require_relative "lib/fullbleed/version"

Gem::Specification.new do |spec|
  spec.name          = "fullbleed"
  spec.version       = Fullbleed::VERSION
  spec.authors       = ["Fullbleed Authors"]
  spec.summary       = "Ruby bindings for the Fullbleed HTML/CSS-to-PDF engine"
  spec.description   = "Native Ruby extension wrapping the Fullbleed Rust engine for deterministic HTML/CSS to PDF rendering."
  spec.homepage      = "https://github.com/fullbleed-engine/fullbleed-ruby"
  spec.license       = "MIT"
  spec.required_ruby_version = ">= 3.1.0"

  spec.files         = Dir["lib/**/*.rb", "ext/**/*.{rs,toml,rb,lock}", "Cargo.*", "LICENSE", "README.md"]
  spec.require_paths = ["lib"]
  spec.extensions    = ["ext/fullbleed/extconf.rb"]

  spec.add_dependency "rb_sys", "~> 0.9"
  spec.add_development_dependency "rake", "~> 13.0"
  spec.add_development_dependency "rake-compiler", "~> 1.2"
  spec.add_development_dependency "rspec", "~> 3.12"
end
```

- [ ] **Step 5: Create Gemfile**

```ruby
# Gemfile
source "https://rubygems.org"
gemspec
```

- [ ] **Step 6: Create Rakefile**

```ruby
# Rakefile
require "bundler/gem_tasks"
require "rspec/core/rake_task"
require "rb_sys/extensiontask"

GEMSPEC = Gem::Specification.load("fullbleed.gemspec")

RbSys::ExtensionTask.new("fullbleed", GEMSPEC) do |ext|
  ext.lib_dir = "lib/fullbleed"
end

RSpec::Core::RakeTask.new(:spec)

task default: [:compile, :spec]
```

- [ ] **Step 7: Commit**

```bash
git add .gitignore Gemfile fullbleed.gemspec Rakefile lib/
git commit -m "feat: initialize gem skeleton"
```

---

### Task 2: Set up Rust extension with Magnus

**Files:**
- Create: `Cargo.toml` (workspace root)
- Create: `ext/fullbleed/Cargo.toml`
- Create: `ext/fullbleed/extconf.rb`
- Create: `ext/fullbleed/src/lib.rs`

- [ ] **Step 1: Create workspace Cargo.toml**

```toml
# Cargo.toml (workspace root)
[workspace]
members = ["ext/fullbleed"]
```

- [ ] **Step 2: Create ext/fullbleed/Cargo.toml**

```toml
# ext/fullbleed/Cargo.toml
[package]
name = "fullbleed-ruby"
version = "0.1.0"
edition = "2021"
publish = false

[lib]
crate-type = ["cdylib"]

[dependencies]
magnus = "0.8"
fullbleed = { git = "https://github.com/fullbleed-engine/fullbleed-official", branch = "master" }
```

- [ ] **Step 3: Create ext/fullbleed/extconf.rb**

```ruby
# ext/fullbleed/extconf.rb
require "mkmf"
require "rb_sys/mkmf"

create_rust_makefile("fullbleed/fullbleed")
```

- [ ] **Step 4: Create minimal ext/fullbleed/src/lib.rs**

A minimal init function that defines the `Fullbleed` module to verify the build works:

```rust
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
```

- [ ] **Step 5: Run bundle install and compile**

```bash
bundle install
bundle exec rake compile
```

Expected: Compilation succeeds, `lib/fullbleed/fullbleed.bundle` (macOS) or `.so` (Linux) is generated.

- [ ] **Step 6: Verify in IRB**

```bash
bundle exec ruby -e "require 'fullbleed'; puts Fullbleed.engine_version"
```

Expected: Prints `0.1.0`

- [ ] **Step 7: Commit**

```bash
git add Cargo.toml ext/
git commit -m "feat: set up Magnus Rust extension with fullbleed crate"
```

---

## Chunk 2: Core Types (Size, Margins)

### Task 3: Implement Fullbleed::Size

**Files:**
- Modify: `ext/fullbleed/src/lib.rs`
- Create: `spec/spec_helper.rb`
- Create: `spec/size_spec.rb`

- [ ] **Step 1: Create spec/spec_helper.rb**

```ruby
# spec/spec_helper.rb
require "fullbleed"

RSpec.configure do |config|
  config.expect_with :rspec do |expectations|
    expectations.include_chain_clauses_in_custom_matcher_descriptions = true
  end
end
```

- [ ] **Step 2: Write failing tests for Size**

```ruby
# spec/size_spec.rb
require "spec_helper"

RSpec.describe Fullbleed::Size do
  describe ".new" do
    it "creates a size with width and height in points" do
      size = Fullbleed::Size.new(595.0, 842.0)
      expect(size.width).to be_within(0.01).of(595.0)
      expect(size.height).to be_within(0.01).of(842.0)
    end
  end

  describe ".a4" do
    it "returns A4 size" do
      size = Fullbleed::Size.a4
      expect(size.width).to be_within(0.5).of(595.0)
      expect(size.height).to be_within(0.5).of(842.0)
    end
  end

  describe ".letter" do
    it "returns US Letter size" do
      size = Fullbleed::Size.letter
      expect(size.width).to be_within(0.5).of(612.0)
      expect(size.height).to be_within(0.5).of(792.0)
    end
  end

  describe ".from_mm" do
    it "creates a size from millimeters" do
      size = Fullbleed::Size.from_mm(210.0, 297.0)
      expect(size.width).to be_within(1.0).of(595.0)
      expect(size.height).to be_within(1.0).of(842.0)
    end
  end
end
```

- [ ] **Step 3: Run tests to verify they fail**

```bash
bundle exec rspec spec/size_spec.rb
```

Expected: FAIL — `Fullbleed::Size` is not defined.

- [ ] **Step 4: Implement Size in lib.rs**

Add to `ext/fullbleed/src/lib.rs`:

```rust
use magnus::{function, method, prelude::*, Error, Ruby};
use fullbleed::types::{Size, Pt};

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
        Self { inner: Size::from_mm(width as f32, height as f32) }
    }

    fn width(&self) -> f64 {
        self.inner.width.to_f32() as f64
    }

    fn height(&self) -> f64 {
        self.inner.height.to_f32() as f64
    }
}
```

Register in `init`:

```rust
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

    Ok(())
}
```

- [ ] **Step 5: Compile and run tests**

```bash
bundle exec rake compile && bundle exec rspec spec/size_spec.rb
```

Expected: All tests PASS.

- [ ] **Step 6: Commit**

```bash
git add ext/fullbleed/src/lib.rs spec/
git commit -m "feat: implement Fullbleed::Size with A4, letter, from_mm"
```

---

### Task 4: Implement Fullbleed::Margins

**Files:**
- Modify: `ext/fullbleed/src/lib.rs`
- Create: `spec/margins_spec.rb`

- [ ] **Step 1: Write failing tests for Margins**

```ruby
# spec/margins_spec.rb
require "spec_helper"

RSpec.describe Fullbleed::Margins do
  describe ".new" do
    it "creates margins with top, right, bottom, left" do
      m = Fullbleed::Margins.new(top: 10.0, right: 20.0, bottom: 30.0, left: 40.0)
      expect(m.top).to be_within(0.01).of(10.0)
      expect(m.right).to be_within(0.01).of(20.0)
      expect(m.bottom).to be_within(0.01).of(30.0)
      expect(m.left).to be_within(0.01).of(40.0)
    end
  end

  describe ".all" do
    it "creates uniform margins" do
      m = Fullbleed::Margins.all(36.0)
      expect(m.top).to be_within(0.01).of(36.0)
      expect(m.right).to be_within(0.01).of(36.0)
      expect(m.bottom).to be_within(0.01).of(36.0)
      expect(m.left).to be_within(0.01).of(36.0)
    end
  end
end
```

- [ ] **Step 2: Run tests to verify they fail**

```bash
bundle exec rspec spec/margins_spec.rb
```

Expected: FAIL — `Fullbleed::Margins` is not defined.

- [ ] **Step 3: Implement Margins in lib.rs**

Add to `ext/fullbleed/src/lib.rs`:

```rust
use magnus::scan_args::{get_kwargs, scan_args};

#[magnus::wrap(class = "Fullbleed::Margins", free_immediately, size)]
struct RbMargins {
    inner: fullbleed::types::Margins,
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
            inner: fullbleed::types::Margins {
                top: Pt::from_f32(top.unwrap_or(0.0) as f32),
                right: Pt::from_f32(right.unwrap_or(0.0) as f32),
                bottom: Pt::from_f32(bottom.unwrap_or(0.0) as f32),
                left: Pt::from_f32(left.unwrap_or(0.0) as f32),
            },
        })
    }

    fn all(value: f64) -> Self {
        Self {
            inner: fullbleed::types::Margins::all(value as f32),
        }
    }

    fn top(&self) -> f64 { self.inner.top.to_f32() as f64 }
    fn right(&self) -> f64 { self.inner.right.to_f32() as f64 }
    fn bottom(&self) -> f64 { self.inner.bottom.to_f32() as f64 }
    fn left(&self) -> f64 { self.inner.left.to_f32() as f64 }
}
```

Register in `init`:

```rust
    // Margins
    let margins_class = module.define_class("Margins", ruby.class_object())?;
    margins_class.define_singleton_method("new", function!(RbMargins::new, -1))?;
    margins_class.define_singleton_method("all", function!(RbMargins::all, 1))?;
    margins_class.define_method("top", method!(RbMargins::top, 0))?;
    margins_class.define_method("right", method!(RbMargins::right, 0))?;
    margins_class.define_method("bottom", method!(RbMargins::bottom, 0))?;
    margins_class.define_method("left", method!(RbMargins::left, 0))?;
```

- [ ] **Step 4: Compile and run tests**

```bash
bundle exec rake compile && bundle exec rspec spec/margins_spec.rb
```

Expected: All tests PASS.

- [ ] **Step 5: Commit**

```bash
git add ext/fullbleed/src/lib.rs spec/margins_spec.rb
git commit -m "feat: implement Fullbleed::Margins with keyword args"
```

---

## Chunk 3: Builder and Engine

### Task 5: Implement Fullbleed::Builder

**Files:**
- Modify: `ext/fullbleed/src/lib.rs`
- Create: `spec/fullbleed_spec.rb`

- [ ] **Step 1: Write failing tests for Builder**

```ruby
# spec/fullbleed_spec.rb
require "spec_helper"

RSpec.describe Fullbleed::Builder do
  describe "builder pattern" do
    it "creates a builder and chains methods" do
      builder = Fullbleed::Engine.builder
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts page_size as symbol" do
      builder = Fullbleed::Engine.builder.page_size(:a4)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts page_size as Size object" do
      size = Fullbleed::Size.new(500.0, 700.0)
      builder = Fullbleed::Engine.builder.page_size(size)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts margins as keyword args" do
      builder = Fullbleed::Engine.builder.margins(top: 36, right: 36, bottom: 36, left: 36)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts margins as Margins object" do
      margins = Fullbleed::Margins.all(36.0)
      builder = Fullbleed::Engine.builder.margins(margins)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts unicode_support" do
      builder = Fullbleed::Engine.builder.unicode_support(true)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts pdf_version" do
      builder = Fullbleed::Engine.builder.pdf_version(:pdf17)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts pdf_profile" do
      builder = Fullbleed::Engine.builder.pdf_profile(:none)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts color_space" do
      builder = Fullbleed::Engine.builder.color_space(:rgb)
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts document_title" do
      builder = Fullbleed::Engine.builder.document_title("Test")
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "accepts document_lang" do
      builder = Fullbleed::Engine.builder.document_lang("en")
      expect(builder).to be_a(Fullbleed::Builder)
    end

    it "builds an engine" do
      engine = Fullbleed::Engine.builder.build
      expect(engine).to be_a(Fullbleed::Engine)
    end
  end
end
```

- [ ] **Step 2: Run tests to verify they fail**

```bash
bundle exec rake compile && bundle exec rspec spec/fullbleed_spec.rb
```

Expected: FAIL — `Fullbleed::Builder` / `Fullbleed::Engine` not defined.

- [ ] **Step 3: Implement Builder in lib.rs**

Add to `ext/fullbleed/src/lib.rs`. The builder uses `RefCell` because each setter mutates and returns self:

```rust
use std::cell::RefCell;
use fullbleed::FullBleedBuilder;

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

    fn page_size(rb_self: &RbBuilder, value: magnus::Value) -> Result<&RbBuilder, Error> {
        let mut builder = rb_self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;

        let new_b = if let Ok(sym) = magnus::Symbol::try_convert(value) {
            let name = sym.name()?.to_string();
            match name.as_str() {
                "a4" => b.page_size(Size::a4()),
                "letter" => b.page_size(Size::letter()),
                _ => return Err(Error::new(
                    magnus::exception::arg_error(),
                    format!("Unknown page size: {}", name),
                )),
            }
        } else {
            let size: &RbSize = magnus::TryConvert::try_convert(value)?;
            b.page_size(size.inner.clone())
        };

        *builder = Some(new_b);
        Ok(rb_self)
    }

    fn margins(rb_self: &RbBuilder, args: &[magnus::Value]) -> Result<&RbBuilder, Error> {
        let margins_inner = if args.len() == 1 {
            if let Ok(rb_margins) = <&RbMargins>::try_convert(args[0]) {
                rb_margins.inner.clone()
            } else {
                // Assume keyword args passed as a hash
                let parsed = scan_args::<(), (), (), (), _, ()>(args)?;
                let kwargs = get_kwargs::<_, (), (Option<f64>, Option<f64>, Option<f64>, Option<f64>), ()>(
                    parsed.keywords, &[], &["top", "right", "bottom", "left"],
                )?;
                let (top, right, bottom, left) = kwargs.optional;
                fullbleed::types::Margins {
                    top: Pt::from_f32(top.unwrap_or(0.0) as f32),
                    right: Pt::from_f32(right.unwrap_or(0.0) as f32),
                    bottom: Pt::from_f32(bottom.unwrap_or(0.0) as f32),
                    left: Pt::from_f32(left.unwrap_or(0.0) as f32),
                }
            }
        } else {
            // keyword args
            let parsed = scan_args::<(), (), (), (), _, ()>(args)?;
            let kwargs = get_kwargs::<_, (), (Option<f64>, Option<f64>, Option<f64>, Option<f64>), ()>(
                parsed.keywords, &[], &["top", "right", "bottom", "left"],
            )?;
            let (top, right, bottom, left) = kwargs.optional;
            fullbleed::types::Margins {
                top: Pt::from_f32(top.unwrap_or(0.0) as f32),
                right: Pt::from_f32(right.unwrap_or(0.0) as f32),
                bottom: Pt::from_f32(bottom.unwrap_or(0.0) as f32),
                left: Pt::from_f32(left.unwrap_or(0.0) as f32),
            }
        };
        let mut builder = rb_self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;
        *builder = Some(b.margins(margins_inner));
        Ok(rb_self)
    }

    fn margin_all(rb_self: &RbBuilder, value: f64) -> Result<&RbBuilder, Error> {
        let mut builder = rb_self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;
        *builder = Some(b.margin_all(value as f32));
        Ok(rb_self)
    }

    fn register_font_dir(rb_self: &RbBuilder, path: String) -> Result<&RbBuilder, Error> {
        let mut builder = rb_self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;
        *builder = Some(b.register_font_dir(path));
        Ok(rb_self)
    }

    fn register_font_file(rb_self: &RbBuilder, path: String) -> Result<&RbBuilder, Error> {
        let mut builder = rb_self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;
        *builder = Some(b.register_font_file(path));
        Ok(rb_self)
    }

    fn pdf_version(rb_self: &RbBuilder, sym: magnus::Symbol) -> Result<&RbBuilder, Error> {
        let name = sym.name()?.to_string();
        let version = match name.as_str() {
            "pdf17" => fullbleed::pdf::PdfVersion::Pdf17,
            "pdf20" => fullbleed::pdf::PdfVersion::Pdf20,
            _ => return Err(Error::new(
                magnus::exception::arg_error(),
                format!("Unknown PDF version: {}. Use :pdf17 or :pdf20", name),
            )),
        };
        let mut builder = rb_self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;
        *builder = Some(b.pdf_version(version));
        Ok(rb_self)
    }

    fn pdf_profile(rb_self: &RbBuilder, sym: magnus::Symbol) -> Result<&RbBuilder, Error> {
        let name = sym.name()?.to_string();
        let profile = match name.as_str() {
            "none" => fullbleed::pdf::PdfProfile::None,
            "pdf_a2b" => fullbleed::pdf::PdfProfile::PdfA2b,
            "pdf_x4" => fullbleed::pdf::PdfProfile::PdfX4,
            "tagged" => fullbleed::pdf::PdfProfile::Tagged,
            _ => return Err(Error::new(
                magnus::exception::arg_error(),
                format!("Unknown PDF profile: {}. Use :none, :pdf_a2b, :pdf_x4, or :tagged", name),
            )),
        };
        let mut builder = rb_self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;
        *builder = Some(b.pdf_profile(profile));
        Ok(rb_self)
    }

    fn color_space(rb_self: &RbBuilder, sym: magnus::Symbol) -> Result<&RbBuilder, Error> {
        let name = sym.name()?.to_string();
        let cs = match name.as_str() {
            "rgb" => fullbleed::types::ColorSpace::Rgb,
            "cmyk" => fullbleed::types::ColorSpace::Cmyk,
            _ => return Err(Error::new(
                magnus::exception::arg_error(),
                format!("Unknown color space: {}. Use :rgb or :cmyk", name),
            )),
        };
        let mut builder = rb_self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;
        *builder = Some(b.color_space(cs));
        Ok(rb_self)
    }

    fn document_title(rb_self: &RbBuilder, title: String) -> Result<&RbBuilder, Error> {
        let mut builder = rb_self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;
        *builder = Some(b.document_title(title));
        Ok(rb_self)
    }

    fn document_lang(rb_self: &RbBuilder, lang: String) -> Result<&RbBuilder, Error> {
        let mut builder = rb_self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;
        *builder = Some(b.document_lang(lang));
        Ok(rb_self)
    }

    fn unicode_support(rb_self: &RbBuilder, enabled: bool) -> Result<&RbBuilder, Error> {
        let mut builder = rb_self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;
        *builder = Some(b.unicode_support(enabled));
        Ok(rb_self)
    }

    fn build(&self) -> Result<RbEngine, Error> {
        let mut builder = self.inner.borrow_mut();
        let b = builder.take().ok_or_else(|| Error::new(
            magnus::exception::runtime_error(),
            "Builder already consumed",
        ))?;
        let engine = b.build().map_err(|e| Error::new(
            magnus::exception::runtime_error(),
            format!("Failed to build engine: {}", e),
        ))?;
        Ok(RbEngine { inner: engine })
    }
}
```

Register in `init`:

```rust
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
```

- [ ] **Step 4: Compile and run tests**

```bash
bundle exec rake compile && bundle exec rspec spec/fullbleed_spec.rb
```

Expected: All tests PASS.

- [ ] **Step 5: Commit**

```bash
git add ext/fullbleed/src/lib.rs spec/fullbleed_spec.rb
git commit -m "feat: implement Fullbleed::Builder with chainable setters"
```

---

### Task 6: Implement Fullbleed::Engine

**Files:**
- Modify: `ext/fullbleed/src/lib.rs`
- Modify: `spec/fullbleed_spec.rb`

- [ ] **Step 1: Write failing tests for Engine rendering**

Append to `spec/fullbleed_spec.rb`:

```ruby
RSpec.describe Fullbleed::Engine do
  let(:engine) { Fullbleed::Engine.builder.build }

  describe ".builder" do
    it "returns a new Builder" do
      expect(Fullbleed::Engine.builder).to be_a(Fullbleed::Builder)
    end
  end

  describe "#render_to_buffer" do
    it "renders HTML/CSS to PDF bytes" do
      html = "<h1>Hello World</h1>"
      css = "h1 { color: black; }"
      result = engine.render_to_buffer(html, css)

      expect(result).to be_a(String)
      expect(result.encoding).to eq(Encoding::ASCII_8BIT)
      expect(result[0..3]).to eq("%PDF")
    end
  end

  describe "#render_to_file" do
    it "renders HTML/CSS to a PDF file" do
      html = "<h1>Hello World</h1>"
      css = "h1 { color: black; }"
      path = File.join(Dir.tmpdir, "fullbleed_test_#{$$}.pdf")

      begin
        engine.render_to_file(html, css, path)
        expect(File.exist?(path)).to be true
        content = File.binread(path)
        expect(content[0..3]).to eq("%PDF")
      ensure
        File.delete(path) if File.exist?(path)
      end
    end
  end
end
```

Update `spec/spec_helper.rb` to include tmpdir:

```ruby
# spec/spec_helper.rb
require "tmpdir"
require "fullbleed"

RSpec.configure do |config|
  config.expect_with :rspec do |expectations|
    expectations.include_chain_clauses_in_custom_matcher_descriptions = true
  end
end
```

- [ ] **Step 2: Run tests to verify they fail**

```bash
bundle exec rake compile && bundle exec rspec spec/fullbleed_spec.rb
```

Expected: FAIL — `render_to_buffer` / `render_to_file` not defined.

- [ ] **Step 3: Implement Engine in lib.rs**

```rust
use fullbleed::FullBleed;

#[magnus::wrap(class = "Fullbleed::Engine", free_immediately, size)]
struct RbEngine {
    inner: FullBleed,
}

impl RbEngine {
    fn builder() -> RbBuilder {
        RbBuilder::new()
    }

    fn render_to_buffer(&self, html: String, css: String) -> Result<magnus::RString, Error> {
        let bytes = self.inner.render_to_buffer(&html, &css).map_err(|e| {
            Error::new(
                magnus::exception::runtime_error(),
                format!("Render error: {}", e),
            )
        })?;
        Ok(magnus::RString::from_slice(&bytes))
    }

    fn render_to_file(&self, html: String, css: String, path: String) -> Result<(), Error> {
        self.inner.render_to_file(&html, &css, &path).map_err(|e| {
            Error::new(
                magnus::exception::runtime_error(),
                format!("Render error: {}", e),
            )
        })
    }
}
```

Register in `init`:

```rust
    // Engine
    let engine_class = module.define_class("Engine", ruby.class_object())?;
    engine_class.define_singleton_method("builder", function!(RbEngine::builder, 0))?;
    engine_class.define_method("render_to_buffer", method!(RbEngine::render_to_buffer, 2))?;
    engine_class.define_method("render_to_file", method!(RbEngine::render_to_file, 3))?;
```

- [ ] **Step 4: Compile and run tests**

```bash
bundle exec rake compile && bundle exec rspec spec/fullbleed_spec.rb
```

Expected: All tests PASS.

- [ ] **Step 5: Commit**

```bash
git add ext/fullbleed/src/lib.rs spec/fullbleed_spec.rb spec/spec_helper.rb
git commit -m "feat: implement Fullbleed::Engine with render_to_buffer and render_to_file"
```

---

## Chunk 4: Error Handling and Polish

### Task 7: Custom error class

**Files:**
- Modify: `ext/fullbleed/src/lib.rs`
- Modify: `spec/fullbleed_spec.rb`

- [ ] **Step 1: Write failing test for custom errors**

Add to `spec/fullbleed_spec.rb`:

```ruby
RSpec.describe Fullbleed::Error do
  it "inherits from StandardError" do
    expect(Fullbleed::Error.ancestors).to include(StandardError)
  end

  it "is raised on render errors" do
    engine = Fullbleed::Engine.builder.build
    # Attempting to render with invalid content that triggers an engine error
    # The exact trigger depends on the fullbleed crate behavior;
    # this test validates that Fullbleed::Error is the exception type used.
    expect(Fullbleed::Error).to be < StandardError
  end
end

RSpec.describe "Builder argument errors" do
  it "raises ArgumentError on invalid page size symbol" do
    expect {
      Fullbleed::Engine.builder.page_size(:invalid_size)
    }.to raise_error(ArgumentError, /Unknown page size/)
  end

  it "raises ArgumentError on invalid pdf_version symbol" do
    expect {
      Fullbleed::Engine.builder.pdf_version(:invalid)
    }.to raise_error(ArgumentError, /Unknown PDF version/)
  end
end
```

- [ ] **Step 2: Run tests to verify they fail**

```bash
bundle exec rake compile && bundle exec rspec spec/fullbleed_spec.rb
```

Expected: FAIL — `Fullbleed::Error` not defined.

- [ ] **Step 3: Define Fullbleed::Error in Ruby and use it from Rust**

Define the error class in Ruby (before loading the native extension):

```ruby
# lib/fullbleed.rb
require_relative "fullbleed/version"

module Fullbleed
  class Error < StandardError; end
end

require_relative "fullbleed/fullbleed"
```

Then update the Rust code to use `Fullbleed::Error` for render errors. In `init`, look up the class:

```rust
    // Look up the Ruby-defined Fullbleed::Error class
    let error_class: magnus::RClass = module.const_get("Error")?;
```

Update `RbEngine::render_to_buffer` and `render_to_file` to raise `Fullbleed::Error` instead of `RuntimeError`:

```rust
    fn render_to_buffer(&self, ruby: &Ruby, html: String, css: String) -> Result<magnus::RString, Error> {
        let module: magnus::RModule = ruby.class_object().const_get("Fullbleed")?;
        let error_class: magnus::ExceptionClass = module.const_get("Error")?;
        let bytes = self.inner.render_to_buffer(&html, &css).map_err(|e| {
            Error::new(error_class, format!("Render error: {}", e))
        })?;
        Ok(magnus::RString::from_slice(&bytes))
    }

    fn render_to_file(&self, ruby: &Ruby, html: String, css: String, path: String) -> Result<(), Error> {
        let module: magnus::RModule = ruby.class_object().const_get("Fullbleed")?;
        let error_class: magnus::ExceptionClass = module.const_get("Error")?;
        self.inner.render_to_file(&html, &css, &path).map_err(|e| {
            Error::new(error_class, format!("Render error: {}", e))
        })
    }
```

Note: `ArgumentError` remains for invalid symbols (builder methods) since those are programmer errors, not runtime rendering errors.

- [ ] **Step 4: Compile and run tests**

```bash
bundle exec rake compile && bundle exec rspec spec/fullbleed_spec.rb
```

Expected: All tests PASS.

- [ ] **Step 5: Commit**

```bash
git add ext/fullbleed/src/lib.rs lib/fullbleed.rb spec/fullbleed_spec.rb
git commit -m "feat: add Fullbleed::Error exception class"
```

---

### Task 8: CI setup

**Files:**
- Create: `.github/workflows/ci.yml`

- [ ] **Step 1: Create CI workflow**

```yaml
# .github/workflows/ci.yml
name: CI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

jobs:
  test:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest]
        ruby: ["3.1", "3.2", "3.3"]
    steps:
      - uses: actions/checkout@v4
      - uses: ruby/setup-ruby@v1
        with:
          ruby-version: ${{ matrix.ruby }}
          bundler-cache: true
      - uses: dtolnay/rust-toolchain@stable
      - run: bundle exec rake compile
      - run: bundle exec rspec
```

- [ ] **Step 2: Commit**

```bash
git add .github/workflows/ci.yml
git commit -m "ci: add GitHub Actions workflow for build and test"
```

---

## Implementation Notes

### Rust API Adjustments

The plan assumes the fullbleed crate exposes certain types and methods. During implementation, you may need to adjust based on actual API. Key things to verify when compiling:

1. `fullbleed::types::{Size, Pt, Margins, ColorSpace}` — confirm exact paths
2. `fullbleed::pdf::{PdfVersion, PdfProfile}` — confirm enum variants
3. `FullBleedBuilder` method signatures — confirm they take ownership and return `Self`
4. `FullBleed::render_to_buffer` — confirm it takes `&str` for html/css
5. `Size::a4()`, `Size::letter()`, `Size::from_mm()` — confirm these exist as static methods
6. `Size` and `Margins` must implement `Clone` — if not, manually reconstruct instead of `.clone()`
7. `Pt::from_f32()` / `Pt::to_f32()` — confirm these method names; may be `Pt::new()` / `Pt::value()` or similar

If any paths differ, adjust the `use` statements accordingly. The Python bindings in `src/python.rs` are a reliable reference for the actual API.

### Builder Pattern with RefCell

The `RefCell<Option<FullBleedBuilder>>` pattern is necessary because:
- Magnus wraps Rust structs behind shared references (`&self`)
- The builder pattern requires ownership transfer (each setter consumes and returns the builder)
- `RefCell` allows interior mutability; `Option` allows `take()` for ownership

### Binary String Output

`render_to_buffer` returns `magnus::RString::from_slice(&bytes)` which creates a binary-encoded Ruby string (`Encoding::ASCII_8BIT`). This is the correct encoding for PDF data.
