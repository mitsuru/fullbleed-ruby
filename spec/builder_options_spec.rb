# spec/builder_options_spec.rb
require "spec_helper"

RSpec.describe "Builder options" do
  subject(:builder) { Fullbleed::Engine.builder }

  describe "boolean flags" do
    it "accepts reuse_xobjects" do
      result = builder.reuse_xobjects(true)
      expect(result).to be_a(Fullbleed::Builder)
    end

    it "accepts svg_form_xobjects" do
      result = builder.svg_form_xobjects(true)
      expect(result).to be_a(Fullbleed::Builder)
    end

    it "accepts svg_raster_fallback" do
      result = builder.svg_raster_fallback(false)
      expect(result).to be_a(Fullbleed::Builder)
    end

    it "accepts shape_text" do
      result = builder.shape_text(true)
      expect(result).to be_a(Fullbleed::Builder)
    end
  end

  describe "#jit_mode" do
    it "accepts :off" do
      result = builder.jit_mode(:off)
      expect(result).to be_a(Fullbleed::Builder)
    end

    it "accepts :plan" do
      result = builder.jit_mode(:plan)
      expect(result).to be_a(Fullbleed::Builder)
    end

    it "accepts :replay" do
      result = builder.jit_mode(:replay)
      expect(result).to be_a(Fullbleed::Builder)
    end

    it "raises ArgumentError for invalid symbol" do
      expect {
        builder.jit_mode(:invalid)
      }.to raise_error(ArgumentError, /Unknown JIT mode/)
    end
  end

  describe "string path options" do
    it "accepts debug_log" do
      result = builder.debug_log("/tmp/debug.log")
      expect(result).to be_a(Fullbleed::Builder)
    end

    it "accepts perf_log" do
      result = builder.perf_log("/tmp/perf.log")
      expect(result).to be_a(Fullbleed::Builder)
    end
  end

  describe "#page_margin" do
    it "accepts page number and Margins object" do
      margins = Fullbleed::Margins.new(top: 10, right: 20, bottom: 30, left: 40)
      result = builder.page_margin(0, margins)
      expect(result).to be_a(Fullbleed::Builder)
    end
  end

  describe "#output_intent" do
    it "accepts keyword args and returns Builder" do
      icc_data = "\x00" * 128
      result = builder.output_intent(
        icc_profile: icc_data,
        identifier: "Custom",
        info: "sRGB",
        num_components: 3
      )
      expect(result).to be_a(Fullbleed::Builder)
    end

    it "works without optional info" do
      icc_data = "\x00" * 128
      result = builder.output_intent(
        icc_profile: icc_data,
        identifier: "Custom",
        num_components: 3
      )
      expect(result).to be_a(Fullbleed::Builder)
    end
  end

  describe "chaining all options" do
    it "chains all new options together and builds" do
      margins = Fullbleed::Margins.all(10.0)
      engine = Fullbleed::Engine.builder
        .reuse_xobjects(true)
        .svg_form_xobjects(false)
        .svg_raster_fallback(true)
        .shape_text(true)
        .jit_mode(:off)
        .debug_log("/tmp/debug.log")
        .perf_log("/tmp/perf.log")
        .page_margin(0, margins)
        .build

      expect(engine).to be_a(Fullbleed::Engine)
    end
  end
end
