{ pkgs ? import <nixpkgs> { } }:
pkgs.mkShell {
    nativeBuildInputs = with pkgs; [ glibc libz ];

    LD_LIBRARY_PATH = ''
        ${pkgs.libz.outPath}/lib:${pkgs.glibc.outPath}/lib
    '';
}
