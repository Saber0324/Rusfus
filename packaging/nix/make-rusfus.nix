{
  dir,
  package,
  executable,
}:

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
  pname = package;
  version = (fromTOML (builtins.readFile ../../${dir}/Cargo.toml)).package.version;

  src = ../../.;
  cargoHash = "sha256-QiemTGnu4a6ou5IKXhJdn7w8yxvMlKeV/snzvskKy0I=";

  cargoBuildFlags = [
    "-p"
    package
  ];

  cargoTestFlags = [
    "-p"
    package
  ];

  nativeBuildInputs = [
    makeWrapper
  ];

  postFixup = lib.optionalString (dir == "gui") ''
    wrapProgram $out/bin/${executable} \
      --prefix LD_LIBRARY_PATH : ${
        lib.makeLibraryPath [
          wayland
          libxkbcommon
          vulkan-loader

          libX11
          libXcursor
          libXi
        ]
      }
  '';

  meta = {
    description = "Temporary repo for the Lufus Rust rewrite";
    mainProgram = executable;
    homepage = "https://github.com/Hogjects/Rusfus";
    license = lib.licenses.mpl20;
  };
}
