{
  lib,
  rustPlatform,
  makeWrapper,
  wayland,
  libxkbcommon,
  vulkan-loader,
  libX11,
  libXcursor,
  libXi,
}:
rustPlatform.buildRustPackage {
  pname = "Rusfus";
  version = (fromTOML (builtins.readFile ../../Cargo.toml)).package.version;

  src = ../../.;
  cargoHash = "sha256-9dn/gEDeHUZGK3XDG7BoNx3xT51QKU0+vo3G9s3toSY=";

  nativeBuildInputs = [
    makeWrapper
  ];

  postFixup = ''
    wrapProgram $out/bin/Rusfus \
      --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath [
      wayland
      libxkbcommon
      vulkan-loader

      libX11
      libXcursor
      libXi
    ]}
  '';

  meta = {
    description = "Temporary repo for the Lufus Rust rewrite";
    mainProgram = "rusfus";
    homepage = "https://github.com/Hogjects/Rusfus";
    license = lib.licenses.mpl20;
  };
}
