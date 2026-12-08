{
  inputs = {
    nixpkgs.url = "github:cachix/devenv-nixpkgs/rolling";
    systems.url = "github:nix-systems/default";
    devenv.url = "github:cachix/devenv";
    devenv.inputs.nixpkgs.follows = "nixpkgs";

    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs = {
      nixpkgs.follows = "nixpkgs";
    };

  };
  nixConfig = {
    # The iced-aw cache also serves paths that keep the signature of the cache
    # they came from, so trust the keys it lists: its own, devenv's and
    # nix-community's.
    extra-trusted-public-keys = "iced-aw.cachix.org-1:fQP3/gBialDFi/hSqadx5ZalTWyYTJ3LWgU7b/elZ0A= devenv.cachix.org-1:w1cLUi8dv3hnoSPGAuibQv+f9TZLr6cv/Hm9XgU50cw= nix-community.cachix.org-1:mB9FSh9qf2dCimDSUo8Zy7bkq5CX+/rkCWyvRCYg3Fs=";
    extra-substituters = "https://iced-aw.cachix.org";
  };
  outputs =
    {
      self,
      nixpkgs,
      devenv,
      systems,
      ...
    }@inputs:
    let
      forEachSystem = nixpkgs.lib.genAttrs (import systems);
    in
    {
      devShells = forEachSystem (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
          };
          lib = pkgs.lib;

          # The libraries iced apps load at runtime.
          runtimeLibs = with pkgs; [
            libGL
            libxkbcommon
            vulkan-loader
            wayland
            libXcursor
            libXrandr
            libXi
            libX11
          ];

          # The iced debugger. Run `comet`, then an example: the examples are
          # built with iced's `debug` feature and connect to it on their own.
          comet = pkgs.rustPlatform.buildRustPackage {
            pname = "iced_comet";
            version = "0.15.0-dev";

            # The revision iced master asks for (`COMPATIBLE_REVISION` in
            # iced's `devtools/src/comet.rs`).
            src = pkgs.fetchFromGitHub {
              owner = "iced-rs";
              repo = "comet";
              rev = "6f5ba89410d407f5c7b5f5d915804594ba24a92d";
              hash = "sha256-2kO0YSXgklwdV0f/ca8VKxlCEaiLmVtxmOnvGCSd6eU=";
            };

            # That revision pins an iced commit GitHub no longer serves. Use
            # the iced master commit that declared it compatible instead: its
            # debugging protocol is the same as the one of the iced iced_aw
            # uses. This runs before the dependencies are vendored too.
            postUnpack = ''
              substituteInPlace $sourceRoot/Cargo.toml $sourceRoot/Cargo.lock \
                --replace-fail 3451f0681e6585b13ed0a337736da51522274a69 406b5408bd94855e4630df1fa0c44df283bdc50b
            '';

            cargoHash = "sha256-G0qURS4NTEO02YX9WiHBWiBktOkYJxWyGKucYppp8KY=";

            nativeBuildInputs = with pkgs; [
              pkg-config
              makeWrapper
            ];

            # For the `aws-lc-sys`, `zstd-sys` and `wayland-sys` crates.
            buildInputs = with pkgs; [
              aws-lc
              zstd
              wayland
            ];

            postInstall = ''
              wrapProgram $out/bin/iced_comet \
                --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath runtimeLibs}
              # expose the conventional `comet` name too
              ln -s iced_comet $out/bin/comet
            '';

            doCheck = false;
          };

        in
        {
          default = devenv.lib.mkShell {
            inherit inputs pkgs;
            modules = [
              {
                # https://devenv.sh/reference/options/
                languages.rust.enable = true;
                languages.rust.wild.enable = true;
                languages.rust.channel = "stable";
                packages = [
                  pkgs.act
                  pkgs.just

                  comet
                ];
                enterShell = "echo Welcome to Iced AW";
                env = {
                  LD_LIBRARY_PATH = lib.makeLibraryPath runtimeLibs;
                  ICED_BACKEND = "wgpu";
                  RUST_LOG = "info";
                };
              }
            ];
          };
        }
      );
    };
}
