{
  description = "pdfs";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
  outputs = { self, nixpkgs }:
  let 
    systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
    forAll = f: nixpkgs.lib.genAttrs systems (s: f nixpkgs.legacyPackages.${s});
  in {
    devShells = forAll (pkgs: {
      default = pkgs.mkShell {
        packages = with pkgs; [
          cargo
          rustc
          rustfmt
          clippy
          pkg-config
          pdfium-binaries
          chafa
          glib
        ];
        env.PDFIUM_LIB_PATH = "${pkgs.pdfium-binaries}/lib";
        shellHook = ''
          export LD_LIBRARY_PATH=${pkgs.pdfium-binaries}/lib:${pkgs.chafa}/lib:${pkgs.glib}/lib''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
          export PKG_CONFIG_PATH=${pkgs.glib.dev}/lib/pkgconfig:${pkgs.chafa}/lib/pkgconfig''${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}
        '';
      };
    });
    packages = forAll (pkgs: {
      default = pkgs.rustPlatform.buildRustPackage {
        pname = "pdfs"; version = "0.1.0"; src = ./.;
        cargoLock.lockFile = ./Cargo.lock;
        nativeBuildInputs = with pkgs; [ pkg-config makeWrapper ];
        buildInputs = [ pkgs.chafa pkgs.glib ];
        postFixup = ''
          wrapProgram $out/bin/pdfs \
            --prefix LD_LIBRARY_PATH : "${pkgs.pdfium-binaries}/lib:${pkgs.chafa}/lib:${pkgs.glib}/lib" \
            --set PDFIUM_LIB_PATH "${pkgs.pdfium-binaries}/lib"
        '';
        meta.mainProgram = "pdfs";
      };
    });
  };
}