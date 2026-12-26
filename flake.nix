{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{ nixpkgs, flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = nixpkgs.lib.systems.flakeExposed;

      imports = [
        inputs.git-hooks.flakeModule
      ];

      perSystem =
        {
          lib,
          config,
          pkgs,
          system,
          ...
        }:
        {
          devShells.default = pkgs.mkShell {
            name = "cosplay";

            inputsFrom = [
              config.devShells.pre-commit
            ];

            packages =
              with pkgs;
              [
                taplo
                rustup
              ]
              # For vulkan example
              ++ [
                vulkan-loader
                shader-slang
              ];

            LD_LIBRARY_PATH =
              with pkgs;
              lib.makeLibraryPath [
                vulkan-loader
              ];

            shellHook =
              let
                wayland-xml = pkgs.fetchurl {
                  url = "https://gitlab.freedesktop.org/wayland/wayland/-/raw/main/protocol/wayland.xml";
                  sha256 = "sha256-SDH9HNvKYxkDdmC+xdoPPFY2/YFXPLYeAeRwlXDawpQ=";
                };
                xdg-shell-xml = pkgs.fetchurl {
                  url = "https://gitlab.freedesktop.org/wayland/wayland-protocols/-/raw/main/stable/xdg-shell/xdg-shell.xml";
                  sha256 = "sha256-KB5191j91MDxyaMp2Kjq43CrIwZRm5UWZCXZ9acDuLk=";
                };
                linux-dmabuf-xml = pkgs.fetchurl {
                  url = "https://gitlab.freedesktop.org/wayland/wayland-protocols/-/raw/main/stable/linux-dmabuf/linux-dmabuf-v1.xml";
                  sha256 = "sha256-1P7/uMCj297P/xQfTWXYjZH/KwIss0PJiLc+PDWNmnY=";
                };
                linux-drm-syncobj-xml = pkgs.fetchurl {
                  url = "https://gitlab.freedesktop.org/wayland/wayland-protocols/-/raw/main/staging/linux-drm-syncobj/linux-drm-syncobj-v1.xml";
                  sha256 = "sha256-Xt5BpW7O1qpjXKp6splgZr/5/SEWINv59zqvq3QL7HE=";
                };
              in
              ''
                ln -fs ${wayland-xml} "./crates/protocols/wayland/input/protocol.xml"
                ln -fs ${xdg-shell-xml} "./crates/protocols/xdg-shell/input/protocol.xml"
                ln -fs ${linux-dmabuf-xml} "./crates/protocols/linux-dmabuf/input/protocol.xml"
                ln -fs ${linux-drm-syncobj-xml} "./crates/protocols/linux-drm-syncobj/input/protocol.xml"
              '';
          };

          devShells.pre-commit = pkgs.mkShell {
            inherit (config.pre-commit) shellHook;
            packages = config.pre-commit.settings.enabledPackages;
          };

          pre-commit = {
            settings.hooks = {
              nixfmt.enable = true;
              typos.enable = true;

              check-yaml.enable = true;
              check-json.enable = true;
              check-xml.enable = true;
              check-toml.enable = true;

              convco.enable = true;
              check-merge-conflicts.enable = true;
              forbid-new-submodules.enable = true;

              check-executables-have-shebangs.enable = true;
              end-of-file-fixer.enable = true;
              trim-trailing-whitespace.enable = true;

              taplo.enable = true;
              # rustfmt.enable = true;
              # clippy.enable = true;
            };
          };
        };
    };
}
