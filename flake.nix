{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };
  outputs = {self, ...}@inputs: 
    let
      pkgs = inputs.nixpkgs.legacyPackages.x86_64-linux;
      system = "x86_64-linux";
      root= "~/Projects/discordfs";
    in {
      devShell.${system} = pkgs.mkShell {
        buildInputs = with pkgs; [rustc cargo rustfmt clippy rust-analyzer];
        shellHook = ''
          alias root='cd ${root}'
          alias src='cd ${root}/discordfs/src'
        '';

      };
  };
  
  
}
