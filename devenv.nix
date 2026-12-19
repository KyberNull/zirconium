{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

{
  # https://devenv.sh/packages/
  packages = with pkgs; [
      pkg-config
      wayland
      libxkbcommon
      vulkan-loader
      fontconfig
      git
    ];
  
    env.LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [
      wayland
      libxkbcommon
      vulkan-loader
      fontconfig
      xorg.libX11
      xorg.libXcursor
      xorg.libXi
      xorg.libXrandr
    ]);

  # https://devenv.sh/languages/
  languages.rust = {
    enable = true;
    channel = "nightly";
    cranelift.enable = true; # jit compiler backend for rustc
    mold.enable = true; # faster linker for rustc
  };

  # https://devenv.sh/git-hooks/
  git-hooks.hooks = {
    # lint shell scripts
    shellcheck.enable = true;

    # lint rust code
    clippy.enable = true;
    clippy.settings.allFeatures = true;

    # format rust code
    rustfmt.enable = true;
  };

  # See full reference at https://devenv.sh/reference/options/
}
