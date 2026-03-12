# spec/watermark_spec.rb
require "spec_helper"

RSpec.describe Fullbleed::WatermarkSpec do
  describe ".text" do
    it "creates a text watermark spec" do
      spec = Fullbleed::WatermarkSpec.text("DRAFT")
      expect(spec).to be_a(Fullbleed::WatermarkSpec)
    end

    it "has default opacity of 0.15" do
      spec = Fullbleed::WatermarkSpec.text("DRAFT")
      expect(spec.opacity).to be_within(0.001).of(0.15)
    end

    it "has default rotation of 0.0" do
      spec = Fullbleed::WatermarkSpec.text("DRAFT")
      expect(spec.rotation).to eq(0.0)
    end

    it "has default layer of overlay" do
      spec = Fullbleed::WatermarkSpec.text("DRAFT")
      expect(spec.layer).to eq("overlay")
    end

    it "accepts optional keyword arguments" do
      spec = Fullbleed::WatermarkSpec.text("DRAFT", opacity: 0.3, rotation: 45.0, layer: :background)
      expect(spec.opacity).to be_within(0.001).of(0.3)
      expect(spec.rotation).to be_within(0.001).of(45.0)
      expect(spec.layer).to eq("background")
    end
  end

  describe ".html" do
    it "creates an html watermark spec" do
      spec = Fullbleed::WatermarkSpec.html("<div>DRAFT</div>")
      expect(spec).to be_a(Fullbleed::WatermarkSpec)
    end

    it "accepts optional keyword arguments" do
      spec = Fullbleed::WatermarkSpec.html("<div>DRAFT</div>", opacity: 0.5)
      expect(spec.opacity).to be_within(0.001).of(0.5)
    end
  end

  describe ".image" do
    it "creates an image watermark spec" do
      spec = Fullbleed::WatermarkSpec.image("/path/to/logo.png")
      expect(spec).to be_a(Fullbleed::WatermarkSpec)
    end

    it "accepts optional keyword arguments" do
      spec = Fullbleed::WatermarkSpec.image("/path/to/logo.png", opacity: 0.5, layer: :overlay)
      expect(spec.opacity).to be_within(0.001).of(0.5)
      expect(spec.layer).to eq("overlay")
    end
  end

  describe "builder integration" do
    it "applies watermark spec via builder#watermark and builds engine" do
      spec = Fullbleed::WatermarkSpec.text("CONFIDENTIAL", opacity: 0.2, rotation: -45.0)
      engine = Fullbleed::Engine.builder
        .watermark(spec)
        .build
      expect(engine).to be_a(Fullbleed::Engine)
    end

    it "applies watermark_text shortcut on builder" do
      engine = Fullbleed::Engine.builder
        .watermark_text("DRAFT")
        .build
      expect(engine).to be_a(Fullbleed::Engine)
    end

    it "applies watermark_html shortcut on builder" do
      engine = Fullbleed::Engine.builder
        .watermark_html("<div>DRAFT</div>")
        .build
      expect(engine).to be_a(Fullbleed::Engine)
    end

    it "applies watermark_image shortcut on builder" do
      engine = Fullbleed::Engine.builder
        .watermark_image("/path/to/logo.png")
        .build
      expect(engine).to be_a(Fullbleed::Engine)
    end
  end
end
