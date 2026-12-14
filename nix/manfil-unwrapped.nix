{
  rustPlatform,
  version ? "git",
  rev ? "unknown",
  date ? "19700101",
  lib,
  stdenv,

  installShellFiles,
  fetchFromGitHub,
  rust-jemalloc-sys,

  pkg-config,
  oniguruma,
  imagemagick,
}:
let
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../.cargo
      ../assets
      ../Cargo.toml
      ../Cargo.lock
      (lib.fileset.fromSource (lib.sources.sourceByRegex ../. [ "^manfil-.*" ]))
    ];
  };
in
rustPlatform.buildRustPackage (finalAttrs: {
  pname = "manfil";
  inherit version src;

  cargoLock = {
    lockFile = "${src}/Cargo.lock";
    allowBuiltinFetchGit = true;
  };

  env = {
    VERGEN_GIT_SHA = rev;
    VERGEN_BUILD_DATE = builtins.concatStringsSep "-" (builtins.match "(.{4})(.{2})(.{2}).*" date);
    CARGO_NET_OFFLINE = "true";
    RUSTONIG_SYSTEM_LIBONIG = "1";
  };

  nativeBuildInputs = [
    installShellFiles
    pkg-config
    imagemagick
  ];

  buildInputs = [
    rust-jemalloc-sys
    oniguruma
  ];

  buildPhase = ''
    runHook preBuild
    cargo xtask build --target ${stdenv.hostPlatform.rust.rustcTarget}
    runHook postBuild
  '';

  postInstall = ''
    installShellCompletion --cmd manfil \
      --bash ./assets/completions/manfil.bash \
      --fish ./assets/completions/manfil.fish \
      --zsh  ./assets/completions/_manfil

    installShellCompletion --cmd ya \
      --bash ./assets/completions/ya.bash \
      --fish ./assets/completions/ya.fish \
      --zsh  ./assets/completions/_ya

    # Resize logo
    for RES in 16 24 32 48 64 128 256; do
      mkdir -p $out/share/icons/hicolor/"$RES"x"$RES"/apps
      magick assets/logo.png -resize "$RES"x"$RES" $out/share/icons/hicolor/"$RES"x"$RES"/apps/manfil.png
    done

    installManPage ${finalAttrs.passthru.srcs.man_src}/manfil{.1,-config.5}

    mkdir -p $out/share/applications
    install -m644 assets/manfil.desktop $out/share/applications/
  '';

  passthru.srcs = {
    man_src = fetchFromGitHub {
      name = "manpages"; # needed to ensure name is unique
      owner = "takebox";
      repo = "manpages";
      rev = "8950e968f4a1ad0b83d5836ec54a070855068dbf";
      hash = "sha256-kEVXejDg4ChFoMNBvKlwdFEyUuTcY2VuK9j0PdafKus=";
    };
  };

  meta = {
    description = "Blazing fast terminal file manager written in Rust, based on async I/O";
    homepage = "https://github.com/takebox/manfil";
    license = lib.licenses.mit;
    mainProgram = "manfil";
  };
})
