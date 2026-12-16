# Contributing Guidelines

## Developer Shells

Nix with flakes enabled used are used to provide reproducible developer environments. Users which need to install nix can take the following steps:

```sh
# Install the nix package manager
sh <(curl --proto '=https' --tlsv1.2 -L https://nixos.org/nix/install) --daemon

# Enable flakes
mkdir -p "$HOME/.config/nix"
echo 'experimental-features = nix-command flakes' > "$HOME/.config/nix/nix.conf"

# Verify that all went well
nix flake
```

The project development shell can then be entered by running:

```sh
nix develop
```

This will install all the necessary project tools (toolchains, linters, git-hooks, local demo requirements etc.).

Shells can be exited by typing exit, or with the Ctrl + D  shortcut.

## Checks

Most checks are packaged into one command:

```sh
nix flake check -L
```

This run most of what CI does. (Conversely, CI is often declared as nix flake check).

## General Principles

There are some things that should be kept in mind when contributing to this project.

- Each commit is should pass CI on its own. Many steps are also performed by
  git-hooks. (Which are automatically enabled within a `nix develop`.)

- Bug fixes and feature additions should be accompanied by tests.

- Changes to what the generator produces requires manual updates to the protocol crates by invoking `./scripts/generate_protocols.sh`

## Running tests

Pretty standard procedure:

```sh
cargo test
```

## Generating and opening documentation

```sh
cargo doc --no-deps --all-features --open
```

## Release (for maintainers)

1. Make sure CI is not failing.
2. Bump version in the workspace `Cargo.toml` file.
3. Finally:

```sh
# $_release should match [0-9]+.[0-9]+.[0-9]+
_release='X.X.X'
git commit -am "chore: prepare $_release release"
git tag $_release
git push && git push --tags
```
