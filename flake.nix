{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };
        toolchain = pkgs.rust-bin.stable.latest.default;
        rustPlatform = pkgs.makeRustPlatform {
          cargo = toolchain;
          rustc = toolchain;
        };

        rev = self.shortRev or self.dirtyShortRev or "dirty";
        date = self.lastModifiedDate or self.lastModified or "19700101";
        version =
          (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version
          + "pre${builtins.substring 0 8 date}_${rev}";
      in
      {
        packages = {
          manfil-unwrapped = pkgs.callPackage ./nix/manfil-unwrapped.nix {
            inherit
              version
              rev
              date
              rustPlatform
              ;
          };
          manfil = pkgs.callPackage ./nix/manfil.nix {
            inherit (self.packages.${system}) manfil-unwrapped;
          };
          default = self.packages.${system}.manfil;
        };

        devShells = {
          default = pkgs.callPackage ./nix/shell.nix {
            inherit toolchain;
            inherit (self.packages.${system}) manfil manfil-unwrapped;
          };
        };

        formatter = pkgs.nixfmt-tree;
      }
    )
    // {
      overlays = {
        default = self.overlays.manfil;
        manfil = _: prev: {
          inherit (self.packages.${prev.stdenv.system}) manfil manfil-unwrapped;
        };
      };
    };
}
