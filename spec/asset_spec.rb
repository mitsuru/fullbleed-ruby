# frozen_string_literal: true

require "spec_helper"
require "tmpdir"
require "tempfile"

RSpec.describe Fullbleed::AssetKind do
  it "defines CSS constant" do
    expect(Fullbleed::AssetKind::CSS).to eq("css")
  end

  it "defines FONT constant" do
    expect(Fullbleed::AssetKind::FONT).to eq("font")
  end

  it "defines IMAGE constant" do
    expect(Fullbleed::AssetKind::IMAGE).to eq("image")
  end

  it "defines PDF constant" do
    expect(Fullbleed::AssetKind::PDF).to eq("pdf")
  end

  it "defines SVG constant" do
    expect(Fullbleed::AssetKind::SVG).to eq("svg")
  end

  it "defines OTHER constant" do
    expect(Fullbleed::AssetKind::OTHER).to eq("other")
  end
end

RSpec.describe Fullbleed::AssetBundle do
  it "can be created with .new" do
    bundle = Fullbleed::AssetBundle.new
    expect(bundle).to be_a(Fullbleed::AssetBundle)
  end

  describe "#add_file" do
    it "adds a CSS file and returns an Asset" do
      Tempfile.create(["style", ".css"]) do |f|
        f.write("body { color: red; }")
        f.flush

        bundle = Fullbleed::AssetBundle.new
        asset = bundle.add_file(f.path, Fullbleed::AssetKind::CSS)

        expect(asset).to be_a(Fullbleed::Asset)
      end
    end

    it "returns asset with correct info" do
      Tempfile.create(["style", ".css"]) do |f|
        f.write("h1 { font-size: 24px; }")
        f.flush

        bundle = Fullbleed::AssetBundle.new
        asset = bundle.add_file(f.path, "css", name: "my_style.css")

        info = asset.info
        expect(info[:name]).to eq("my_style.css")
        expect(info[:kind]).to eq("css")
        expect(info[:bytes]).to eq(23)
        expect(info[:trusted]).to eq(false)
        expect(info[:source]).to eq(f.path)
      end
    end

    it "supports trusted keyword" do
      Tempfile.create(["style", ".css"]) do |f|
        f.write("p { margin: 0; }")
        f.flush

        bundle = Fullbleed::AssetBundle.new
        asset = bundle.add_file(f.path, "css", trusted: true)

        expect(asset.info[:trusted]).to eq(true)
      end
    end
  end

  describe "#css" do
    it "returns concatenated CSS from all CSS assets" do
      Dir.mktmpdir do |dir|
        path1 = File.join(dir, "a.css")
        path2 = File.join(dir, "b.css")
        File.write(path1, "body { color: red; }")
        File.write(path2, "h1 { font-size: 20px; }")

        bundle = Fullbleed::AssetBundle.new
        bundle.add_file(path1, "css")
        bundle.add_file(path2, "css")

        css = bundle.css
        expect(css).to include("body { color: red; }")
        expect(css).to include("h1 { font-size: 20px; }")
      end
    end

    it "returns empty string when no CSS assets" do
      bundle = Fullbleed::AssetBundle.new
      expect(bundle.css).to eq("")
    end
  end

  describe "builder integration" do
    it "registers a bundle with the builder" do
      Tempfile.create(["style", ".css"]) do |f|
        f.write("body { margin: 0; }")
        f.flush

        bundle = Fullbleed::AssetBundle.new
        bundle.add_file(f.path, "css")

        builder = Fullbleed::Builder.new
        result = builder.register_bundle(bundle)
        expect(result).to eq(builder)

        engine = builder.build
        expect(engine).to be_a(Fullbleed::Engine)
      end
    end
  end
end
