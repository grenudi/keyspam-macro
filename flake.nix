{
  description = "Rust dev shell with a fully isolated, pinned VSCodium";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    bacon-ls.url = "github:crisidev/bacon-ls/0.29.0";
    bacon-ls.inputs.nixpkgs.follows = "nixpkgs";

    nix-vscode-extensions.url = "github:nix-community/nix-vscode-extensions";
    nix-vscode-extensions.inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs = { self, nixpkgs, bacon-ls, nix-vscode-extensions }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      exts = nix-vscode-extensions.extensions.${system};

      # VSCodium (OSS) with a PINNED extension set baked into the nix store.
      # open-vsx is the FOSS registry VSCodium uses; both extensions live there.
      ide = pkgs.vscode-with-extensions.override {
        vscode = pkgs.vscodium;
        vscodeExtensions = [
          exts.open-vsx.rust-lang.rust-analyzer
          exts.open-vsx.matteobigoi.bacon-ls-vscode
          exts.open-vsx.tamasfe.even-better-toml
        ];
      };

      # Seeded once into the isolated data dir; user-editable afterwards.
      settings = pkgs.writeText "settings.json" (builtins.toJSON {
        "rust-analyzer.checkOnSave" = false;        # bacon-ls owns diagnostics;
        "rust-analyzer.diagnostics.enable" = false; # rust-analyzer keeps hover/completion
        "rust-analyzer.server.path" = "${pkgs.rust-analyzer}/bin/rust-analyzer";
        "telemetry.telemetryLevel" = "off";
        "update.mode" = "none";
      });

      # `code`: launches VSCodium against a project-local user-data dir.
      ideLauncher = pkgs.writeShellScriptBin "code" ''
        user="$PWD/.ide/user-data"
        mkdir -p "$user/User"
        [ -f "$user/User/settings.json" ] || install -m600 ${settings} "$user/User/settings.json"
        exec ${ide}/bin/codium --user-data-dir="$user" "$@"
      '';
    in {
      devShells.${system}.default = pkgs.mkShell {
        nativeBuildInputs = [ pkgs.pkg-config ];
        buildInputs = [ pkgs.openssl ];

        packages = with pkgs; [
          rustc cargo rustfmt clippy rust-analyzer
          bacon
          bacon-ls.defaultPackage.${system}
          ideLauncher                    # provides an isolated `code`
        ];

        RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";

        shellHook = ''echo "🦀 rust dev shell — run 'code .' for the isolated editor"'';
      };
    };
}