class Catcursor < Formula
  desc "Desktop pet that follows the pointer"
  homepage "https://github.com/zsy619/CatCursor"
  url "https://github.com/zsy619/CatCursor.git", branch: "rust"
  version "2.0.0"
  license "MIT"

  depends_on "rust" => :build
  depends_on :macos

  def install
    system "./build.sh"
    prefix.install "build/CatCursor.app"
  end

  def caveats
    <<~EOS
      CatCursor.app is installed to:
        #{prefix}/CatCursor.app
      You can copy it to /Applications if you want it in Launchpad.
    EOS
  end
end
