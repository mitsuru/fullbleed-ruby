# fullbleed.gemspec
require_relative "lib/fullbleed/version"

Gem::Specification.new do |spec|
  spec.name          = "fullbleed"
  spec.version       = Fullbleed::VERSION
  spec.authors       = ["Fullbleed Authors"]
  spec.summary       = "Ruby bindings for the Fullbleed HTML/CSS-to-PDF engine"
  spec.description   = "Native Ruby extension wrapping the Fullbleed Rust engine for deterministic HTML/CSS to PDF rendering."
  spec.homepage      = "https://github.com/fullbleed-engine/fullbleed-ruby"
  spec.license       = "AGPL-3.0"
  spec.required_ruby_version = ">= 3.1.0"

  spec.files         = Dir["lib/**/*.rb", "ext/**/*.{rs,toml,rb,lock}", "Cargo.*", "LICENSE", "README.md"]
  spec.require_paths = ["lib"]
  spec.extensions    = ["ext/fullbleed/extconf.rb"]

  spec.add_dependency "rb_sys", "~> 0.9"
  spec.add_development_dependency "rake", "~> 13.0"
  spec.add_development_dependency "rake-compiler", "~> 1.2"
  spec.add_development_dependency "rspec", "~> 3.12"
end
