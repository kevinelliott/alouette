class Alouette < Formula
  desc "Modern internet suite for the terminal, in the spirit of Minuet"
  homepage "https://github.com/kevinelliott/alouette"
  version "@VERSION@"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/kevinelliott/alouette/releases/download/v@VERSION@/alouette-v@VERSION@-aarch64-apple-darwin.tar.gz"
      sha256 "@SHA_aarch64-apple-darwin@"
    end
    on_intel do
      url "https://github.com/kevinelliott/alouette/releases/download/v@VERSION@/alouette-v@VERSION@-x86_64-apple-darwin.tar.gz"
      sha256 "@SHA_x86_64-apple-darwin@"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/kevinelliott/alouette/releases/download/v@VERSION@/alouette-v@VERSION@-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "@SHA_aarch64-unknown-linux-gnu@"
    end
    on_intel do
      url "https://github.com/kevinelliott/alouette/releases/download/v@VERSION@/alouette-v@VERSION@-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "@SHA_x86_64-unknown-linux-gnu@"
    end
  end

  def install
    bin.install "alouette"
    doc.install "README.md"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/alouette --version")
    assert_match "Alouette", shell_output("#{bin}/alouette --dump-screen 80x25 about:welcome")
  end
end
