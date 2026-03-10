# Fullbleed Ruby Gem Design

## Overview

Ruby binding for the Rust-based HTML/CSS-to-PDF rendering engine "Fullbleed".
Implemented as a native extension using Magnus, distributed as precompiled gems.

- Gem name: `fullbleed`
- Module: `Fullbleed`
- Ruby: 3.1+
- Fullbleed source: crate dependency via Cargo.toml

## Architecture

```
fullbleed (gem)
├── lib/fullbleed/
│   ├── version.rb
│   └── fullbleed.rb          # require entrypoint
├── ext/fullbleed/
│   ├── Cargo.toml             # magnus + fullbleed crate dependency
│   ├── src/
│   │   └── lib.rs             # Magnus bindings
│   └── extconf.rb             # rb-sys build config
└── fullbleed.gemspec
```

## Ruby API

```ruby
require "fullbleed"

engine = Fullbleed::Engine.builder
  .page_size(:a4)
  .margins(top: 36, right: 36, bottom: 36, left: 36)
  .register_font_dir("/path/to/fonts")
  .register_font_file("/path/to/font.ttf")
  .pdf_version(:pdf17)
  .pdf_profile(:none)
  .color_space(:rgb)
  .document_title("My Document")
  .document_lang("ja")
  .build

# Render to buffer (binary string)
pdf_bytes = engine.render_to_buffer(html, css)

# Render to file
engine.render_to_file(html, css, "output.pdf")
```

## Public Classes/Modules

| Ruby | Rust Source | Description |
|------|------------|-------------|
| `Fullbleed::Engine` | `FullBleed` | Rendering engine |
| `Fullbleed::Builder` | `FullBleedBuilder` | Builder for engine construction |
| `Fullbleed::Size` | `Size` | Page size (`.a4`, `.letter`, `.from_mm(w, h)`) |
| `Fullbleed::Margins` | `Margins` | Page margins |
| `Fullbleed::Error` | `FullBleedError` | Exception class (inherits StandardError) |

## Enums as Symbols

- `PdfVersion` -> `:pdf17`, `:pdf20`
- `PdfProfile` -> `:none`, `:pdf_a2b`, `:pdf_x4`, `:tagged`
- `ColorSpace` -> `:rgb`, `:cmyk`

## Builder Methods

- `page_size(symbol_or_size)` - `:a4`, `:letter`, or `Fullbleed::Size.new(w, h)`
- `margins(top:, right:, bottom:, left:)` - keyword args in points
- `margin_all(value)` - uniform margin
- `register_font_dir(path)` - register font directory
- `register_font_file(path)` - register individual font file
- `pdf_version(symbol)` - `:pdf17` / `:pdf20`
- `pdf_profile(symbol)` - `:none` / `:pdf_a2b` / `:pdf_x4` / `:tagged`
- `color_space(symbol)` - `:rgb` / `:cmyk`
- `document_title(string)` - document title
- `document_lang(string)` - BCP-47 language code
- `unicode_support(bool)` - toggle Unicode output
- `build` - returns `Fullbleed::Engine`

## Engine Methods

- `render_to_buffer(html, css)` -> `String` (binary PDF bytes)
- `render_to_file(html, css, path)` -> `nil`

## Error Handling

`FullBleedError` variants map to `Fullbleed::Error` (inherits `StandardError`).
Error message includes the variant name and details.

## Build & Distribution

- **rb-sys** + **rake-compiler** for native extension build
- **rb-sys/dock** for cross-compilation (Linux x86_64/aarch64, macOS x86_64/arm64)
- GitHub Actions for precompiled gem generation
- Ruby 3.1+ support

## Decisions

- **Magnus over FFI**: type-safe, follows PyO3 pattern already in the project
- **Crate dependency over submodule/vendoring**: cleanest dependency management
- **Symbols for enums**: idiomatic Ruby, no need for constant classes
- **Core API only for v1**: render_to_buffer/file, builder pattern, basic types
