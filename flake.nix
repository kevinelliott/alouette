{
  description = "Alouette: a modern internet suite for the terminal, in the spirit of Minuet";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        manifest = (pkgs.lib.importTOML ./Cargo.toml).workspace.package;
        alouette = pkgs.rustPlatform.buildRustPackage {
          pname = "alouette";
          version = manifest.version;
          src = pkgs.lib.cleanSource ./.;
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "-p" "alouette" ];
          buildType = "dist";
          # aws-lc-rs and the bundled SQLite build C code.
          nativeBuildInputs = with pkgs; [ cmake perl pkg-config rustPlatform.bindgenHook ];
          # The workspace tests start local servers and need a terminal; CI runs them.
          doCheck = false;
          doInstallCheck = true;
          installCheckPhase = ''
            $out/bin/alouette --version
            $out/bin/alouette --dump-screen 80x25 about:welcome > /dev/null
          '';
          meta = with pkgs.lib; {
            description = "Modern internet suite for the terminal, in the spirit of Minuet";
            homepage = "https://github.com/kevinelliott/alouette";
            license = licenses.mit;
            mainProgram = "alouette";
            platforms = platforms.unix;
          };
        };
      in
      {
        packages.default = alouette;
        packages.alouette = alouette;
        apps.default = flake-utils.lib.mkApp { drv = alouette; };
        devShells.default = pkgs.mkShell {
          inputsFrom = [ alouette ];
          packages = with pkgs; [ cargo-deny cargo-insta clippy rustfmt rust-analyzer ];
        };
      });
}
