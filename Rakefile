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
