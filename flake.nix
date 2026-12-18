{
  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.xz";
  };

  outputs =
    inputs:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems =
        f: inputs.nixpkgs.lib.genAttrs systems (system: f inputs.nixpkgs.legacyPackages.${system});
    in
    {
      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            rustfmt
            clippy

            uv
          ];
          env = {
            RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (
              with pkgs;
              [
                wayland
                libxkbcommon
                vulkan-loader

                libX11
                libXcursor
                libXi
              ]
            );
          };
          shellHook = "${pkgs.lib.getExe pkgs.prek} install";
        };
      });
      packages = forAllSystems (pkgs: rec {
        cli = pkgs.callPackage ./packaging/nix/cli.nix { };
        gui = pkgs.callPackage ./packaging/nix/gui.nix { };
        default = cli;
      });
    };
}
