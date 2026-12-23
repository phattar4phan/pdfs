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
        ];
        env.PDFIUM_LIB_PATH = "${pkgs.pdfium-binaries}/lib";
        shellHook = ''
          export LD_LIBRARY_PATH=${pkgs.pdfium-binaries}/lib''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
        '';
      };
    });
    packages = forAll (pkgs: {
      default = pkgs.rustPlatform.buildRustPackage {
        pname = "pdfs"; version = "0.1.0"; src = ./.;
        cargoLock.lockFile = ./Cargo.lock;
        nativeBuildInputs = with pkgs; [ makeWrapper ];
        postFixup = ''
          wrapProgram $out/bin/pdfs \
            --prefix LD_LIBRARY_PATH : "${pkgs.pdfium-binaries}/lib" \
            --set PDFIUM_LIB_PATH "${pkgs.pdfium-binaries}/lib"
        '';
        meta.mainProgram = "pdfs";
      };
    });
  };
}