# ext/fullbleed/extconf.rb
require "mkmf"
require "rb_sys/mkmf"

create_rust_makefile("fullbleed/fullbleed")
