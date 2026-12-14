{
  mkShell,
  manfil,
  toolchain,
  cspell,
  manfil-unwrapped,
}:

mkShell {
  packages = manfil.passthru.runtimePaths ++ [
    (toolchain.override {
      extensions = [
        "rust-src"
        "rustfmt"
        "rust-analyzer"
        "clippy"
      ];
    })
    cspell
  ];

  inputsFrom = [ manfil-unwrapped ];

  env.RUST_BACKTRACE = "1";
}
