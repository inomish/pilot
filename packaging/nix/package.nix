{
  rustPlatform,
  lib,
  pkgconf,
  fontconfig,
  libxkbcommon,
  makeWrapper,
  wayland,
  vulkan-loader,
}:
let
  cargoToml = fromTOML (builtins.readFile ../../Cargo.toml);
in
rustPlatform.buildRustPackage {
  pname = "pilot";
  inherit (cargoToml.package) version;

  src = ../../.;
  cargoHash = "sha256-/t1xTV92hevL2sRNoYkbo/zeUthzhb1WFoMIxmdmS/0=";

  nativeBuildInputs = [
    pkgconf
    makeWrapper
  ];

  buildInputs = [
    fontconfig
    libxkbcommon
  ];

  postFixup = ''
    wrapProgram $out/bin/${cargoToml.package.name} \
      --prefix LD_LIBRARY_PATH : ${
        lib.makeLibraryPath [
          wayland
          vulkan-loader
        ]
      }
  '';
  meta = {
    description = "App launcher written in Rust";
    mainProgram = "pilot";
    homepage = "https://github.com/inomish/pilot";
    license = lib.licenses.bsd3;
  };
}
